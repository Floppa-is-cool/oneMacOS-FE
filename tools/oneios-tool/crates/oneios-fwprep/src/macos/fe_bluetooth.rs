// SPDX-License-Identifier: GPL-3.0-or-later
//! FE-only, reversible restoration of the guest's own Bluetooth Mach services.

use std::{io, path::Path};

use super::{mac_agent_on_demand, mac_job_program};
use crate::plistx::{b, int, marshal_binary, marshal_xml, unmarshal};
use crate::util::{errorf, path_err, read_file, remove, write_file_atomic_mode, Result};
use plist::Value;

const LABEL: &str = "com.apple.bluetoothd";
const KEY: &str = "/System/Library/LaunchDaemons/com.apple.bluetoothd.plist";
const PROGRAM: &str = "/usr/sbin/bluetoothd";

// A Mac daemon can delegate the transport to a framework. FE 12 skipped
// startup unless four iOS transport strings all lived in the executable.
// Check the ARM64 code instead. iKernel's proc::guest_env supplies H4:POSIX
// only with a live bridge, so the launch job must not hardcode a transport.
pub(super) fn has_arm64_executable(data: &[u8]) -> bool {
    use oneios_a64::dsc::{macho_slices, u32_at, Macho};

    macho_slices(data).into_iter().any(|(offset, len)| {
        let image = &data[offset..offset + len];
        // Check the inner header too. A fat directory can mislabel a slice.
        if !oneios_a64::table::is_macho_header_page(image) {
            return false;
        }
        let Ok(cmds) = u32_at(image, 20) else { return false };
        let Some(header) = image.get(..32usize.saturating_add(cmds as usize)) else { return false };
        let Ok(macho) = Macho::parse(header) else { return false };
        let Some(text) = macho.segment("__TEXT") else { return false };
        if macho.filetype != 2 /* MH_EXECUTE */ || text.fileoff != 0 || text.filesize > len as u64 {
            return false;
        }
        let mut code = macho.instruction_sections();
        code.any(|section| {
            section.segment == "__TEXT"
                && section.size >= 4
                && section.fileoff as usize >= header.len()
                && (section.fileoff as u64).checked_add(section.size).is_some_and(|end| end <= text.filesize)
        })
    })
}

fn original_job(raw: &[u8]) -> Option<Value> {
    let doc = unmarshal(raw).ok()?;
    let mut job = doc.as_dictionary()?.get("LaunchDaemons")?.as_dictionary()?.get(KEY)?.as_dictionary()?.clone();
    if job.get("Label")?.as_string()? != LABEL
        || mac_job_program(&job) != PROGRAM
        || job.get("MachServices")?.as_dictionary()?.is_empty()
        || job.get("Disabled").is_some_and(|v| v != &b(false))
        || job
            .get("EnvironmentVariables")
            .and_then(Value::as_dictionary)
            .is_some_and(|vars| vars.contains_key("BT_HCI_TRANSPORT"))
    {
        return None;
    }
    // Reconstruct FE 11's on-demand job exactly so it can be migrated
    // without replacing a local job. Keep the original Mach services.
    mac_agent_on_demand(&mut job);
    for key in ["WatchPaths", "QueueDirectories", "StartOnMount", "Sockets"] {
        job.remove(key);
    }
    // launchd.plist's one-shot policy avoids a daemon crash loop. Keep a
    // conservative throttle too, in case this guest ignores LaunchOnlyOnce.
    job.insert("LaunchOnlyOnce".into(), b(true));
    job.insert("ThrottleInterval".into(), int(60));
    Some(Value::Dictionary(job))
}

// Change neither generic Mac pruning nor the disabled Bluetooth audio plugin.
// A retry after interruption can finish either half of the two-file update.
// Only the exact generated job can be removed on rollback.
pub(crate) fn update(root: &Path, rollback: bool) -> Result<()> {
    configure(root, rollback, false)
}

pub(crate) fn status(root: &Path) -> Result<()> {
    configure(root, false, true)
}

fn configure(root: &Path, rollback: bool, inspect: bool) -> Result<()> {
    for name in ["System", "System/Library", "System/Library/xpc", "System/Library/LaunchDaemons"] {
        if !root.join(name).symlink_metadata().is_ok_and(|m| m.is_dir()) {
            println!("FE Bluetooth job unchanged (missing launch directory)");
            return Ok(());
        }
    }
    let cache = root.join("System/Library/xpc/launchd.plist");
    let orig = cache.with_extension("plist.orig");
    let path = root.join(&KEY[1..]);
    if !orig.symlink_metadata().is_ok_and(|m| m.is_file()) || !cache.symlink_metadata().is_ok_and(|m| m.is_file()) {
        println!("FE Bluetooth job unchanged (missing original or active cache)");
        return Ok(());
    }
    let Some(legacy) = original_job(&read_file(&orig)?) else {
        println!("FE Bluetooth job unchanged (no compatible original service)");
        return Ok(());
    };
    // A listener on the host does not produce a Mach service request.
    // Allow one boot attempt even when no guest client starts first.
    let mut job = legacy.clone();
    job.as_dictionary_mut().unwrap().insert("RunAtLoad".into(), b(true));
    let xml = marshal_xml(&job)?;
    let mut doc = unmarshal(&read_file(&cache)?)?;
    let jobs = doc
        .as_dictionary_mut()
        .and_then(|d| d.get_mut("LaunchDaemons"))
        .and_then(Value::as_dictionary_mut)
        .ok_or_else(|| errorf!("missing macOS LaunchDaemons dictionary"))?;
    let present = match path.symlink_metadata() {
        Ok(meta) if meta.is_file() => true,
        Ok(_) => {
            println!("FE Bluetooth job unchanged (unexpected file type)");
            return Ok(());
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => false,
        Err(e) => return Err(path_err("lstat", &path)(e)),
    };
    let current = if present { Some(read_file(&path)?) } else { None };
    let legacy_xml = marshal_xml(&legacy)?;
    if current.as_ref().is_some_and(|v| v != &xml && v != &legacy_xml)
        || jobs.get(KEY).is_some_and(|v| v != &job && v != &legacy)
        || jobs.iter().any(|(key, v)| {
            key != KEY && v.as_dictionary().and_then(|d| d.get("Label")).and_then(Value::as_string) == Some(LABEL)
        })
    {
        println!("FE Bluetooth job unchanged (custom configuration)");
        return Ok(());
    }

    let exe = root.join(&PROGRAM[1..]);
    // Older or customized roots may still have the client that repeatedly
    // requests bluetoothd. Do not start a job for that configuration.
    let plugin = root.join("System/Library/Audio/Plug-Ins/HAL/BTAudioHALPlugin.driver");
    let blocked = if rollback {
        Some("rollback")
    } else if !plugin.symlink_metadata().is_err_and(|e| e.kind() == io::ErrorKind::NotFound) {
        Some("audio plugin present or inaccessible")
    } else if !["usr", "usr/sbin"].iter().all(|d| root.join(d).symlink_metadata().is_ok_and(|m| m.is_dir()))
        || !exe.symlink_metadata().is_ok_and(|m| m.is_file() && m.len() <= 64 * 1024 * 1024)
    {
        Some("guest daemon missing or unsupported")
    } else if !has_arm64_executable(&read_file(&exe)?) {
        Some("missing or invalid ARM64 executable")
    } else {
        None
    };
    if inspect {
        let state = match (current.as_ref(), jobs.get(KEY)) {
            (Some(bytes), Some(active)) if bytes == &xml && active == &job => "one boot attempt",
            (Some(bytes), Some(active)) if bytes == &legacy_xml && active == &legacy => "on demand",
            (None, None) => "absent",
            _ => "incomplete",
        };
        println!("FE Bluetooth job {state} ({})", blocked.unwrap_or("ARM64 executable, transport unverified"));
    } else if let Some(reason) = blocked {
        if jobs.remove(KEY).is_some() {
            write_file_atomic_mode(&cache, &marshal_binary(&doc)?, 0o444)?;
        }
        if present {
            remove(&path)?;
        }
        println!("FE Bluetooth job off ({reason})");
    } else {
        if current.as_ref() != Some(&xml) {
            write_file_atomic_mode(&path, &xml, 0o444)?;
        }
        if jobs.get(KEY) != Some(&job) {
            jobs.insert(KEY.into(), job);
            write_file_atomic_mode(&cache, &marshal_binary(&doc)?, 0o444)?;
        }
        println!("FE Bluetooth job configured for one boot attempt (controller untested)");
    }
    Ok(())
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::plistx::{dict, s, strs};
    use crate::util::testutil::TempDir;
    use std::fs;

    pub(in crate::macos) fn image() -> Vec<u8> {
        // ARM64 MH_EXECUTE, one __TEXT segment and a single ret instruction.
        // No transport identifiers in this executable.
        let mut bytes = vec![0; 188];
        bytes[..8].copy_from_slice(b"\xcf\xfa\xed\xfe\x0c\0\0\x01");
        bytes[12] = 2;
        bytes[16] = 1;
        bytes[20] = 152;
        bytes[32] = 0x19;
        bytes[36] = 152;
        bytes[40..46].copy_from_slice(b"__TEXT");
        bytes[64] = 188;
        bytes[80] = 188;
        bytes[88] = 5;
        bytes[92] = 5;
        bytes[96] = 1;
        bytes[104..110].copy_from_slice(b"__text");
        bytes[120..126].copy_from_slice(b"__TEXT");
        bytes[136] = 184;
        bytes[144] = 4;
        bytes[152] = 184;
        bytes[168..172].copy_from_slice(&oneios_a64::dsc::SECTION_INSTRUCTIONS.to_le_bytes());
        bytes[184..].copy_from_slice(&0xd65f03c0u32.to_le_bytes());
        bytes
    }

    fn fixture() -> TempDir {
        let root = TempDir::new();
        let lib = root.join("System/Library");
        fs::create_dir_all(lib.join("LaunchDaemons")).unwrap();
        fs::create_dir_all(lib.join("xpc")).unwrap();
        fs::create_dir_all(root.join("usr/sbin")).unwrap();
        fs::write(root.join(&PROGRAM[1..]), image()).unwrap();
        let job = dict([
            ("Label", s(LABEL)),
            ("ProgramArguments", strs(&[PROGRAM])),
            ("MachServices", dict([("com.apple.bluetooth.xpc", b(true))])),
            ("RunAtLoad", b(true)),
            ("KeepAlive", b(true)),
            ("WatchPaths", strs(&["/dev/btwake"])),
        ]);
        let original = dict([("LaunchDaemons", dict([(KEY, job)]))]);
        let active = dict([("LaunchDaemons", dict([("preserved", b(true))]))]);
        fs::write(lib.join("xpc/launchd.plist.orig"), marshal_binary(&original).unwrap()).unwrap();
        fs::write(lib.join("xpc/launchd.plist"), marshal_binary(&active).unwrap()).unwrap();
        root
    }

    #[test]
    fn fe_bluetooth_reversible_one_shot_job_preserves_other_jobs() {
        let root = fixture();
        let cache = root.join("System/Library/xpc/launchd.plist");
        let orig = cache.with_extension("plist.orig");
        let path = root.join(&KEY[1..]);
        let before = fs::read(&cache).unwrap();
        let backup = fs::read(&orig).unwrap();
        update(root.path(), false).unwrap();
        let active = fs::read(&cache).unwrap();
        let doc = unmarshal(&active).unwrap();
        let jobs = doc.as_dictionary().unwrap()["LaunchDaemons"].as_dictionary().unwrap();
        assert_eq!(jobs["preserved"], b(true));
        assert_eq!(jobs[KEY], unmarshal(&fs::read(&path).unwrap()).unwrap());
        let job = jobs[KEY].as_dictionary().unwrap();
        assert_eq!(job["RunAtLoad"], b(true));
        assert!(!job.contains_key("EnvironmentVariables"));
        for key in ["KeepAlive", "WatchPaths"] {
            assert!(!job.contains_key(key));
        }
        assert_eq!(job["MachServices"], dict([("com.apple.bluetooth.xpc", b(true))]));
        assert_eq!(job["LaunchOnlyOnce"], b(true));
        assert_eq!(job["ThrottleInterval"], int(60));
        fs::remove_file(&path).unwrap();
        update(root.path(), false).unwrap();
        assert_eq!(fs::read(&cache).unwrap(), active);
        assert!(path.exists());
        update(root.path(), true).unwrap();
        update(root.path(), true).unwrap();
        assert!(!path.exists());
        assert_eq!(unmarshal(&fs::read(cache).unwrap()).unwrap(), unmarshal(&before).unwrap());
        assert_eq!(fs::read(orig).unwrap(), backup);
    }

    #[test]
    fn fe_bluetooth_restores_uart_only_daemon_after_stock_mac_pruning() {
        let _umask = crate::util::testutil::lock_umask();
        let root = fixture();
        let mut executable = image();
        executable.extend_from_slice(b"BT_HCI_TRANSPORT\0H4:POSIX\0com.apple.uart.bluetooth\0");
        fs::write(root.join(&PROGRAM[1..]), executable).unwrap();
        let path = root.join(&KEY[1..]);
        let cache = root.join("System/Library/xpc/launchd.plist");
        let hal = root.join("System/Library/Audio/Plug-Ins/HAL/BTAudioHALPlugin.driver");
        fs::create_dir_all(&hal).unwrap();
        let has_job = || {
            let doc = unmarshal(&fs::read(&cache).unwrap()).unwrap();
            doc.as_dictionary().unwrap()["LaunchDaemons"].as_dictionary().unwrap().contains_key(KEY)
        };
        // A stock prepare removes the daemon and the retrying audio client.
        crate::macos::refresh_mac_launchd(root.path()).unwrap();
        assert!(!has_job() && !path.exists() && !hal.exists());
        update(root.path(), false).unwrap();
        crate::macos::refresh_mac_launchd(root.path()).unwrap();
        assert!(has_job() && path.exists());
        assert!(!hal.exists());
        update(root.path(), true).unwrap();
        assert!(!has_job() && !path.exists());
    }

    #[test]
    fn fe_bluetooth_status_is_read_only_and_fe11_upgrades_in_place() {
        let root = fixture();
        let path = root.join(&KEY[1..]);
        let cache = root.join("System/Library/xpc/launchd.plist");
        let legacy = original_job(&fs::read(cache.with_extension("plist.orig")).unwrap()).unwrap();
        let mut doc = unmarshal(&fs::read(&cache).unwrap()).unwrap();
        doc.as_dictionary_mut()
            .unwrap()
            .get_mut("LaunchDaemons")
            .unwrap()
            .as_dictionary_mut()
            .unwrap()
            .insert(KEY.into(), legacy.clone());
        let old = marshal_binary(&doc).unwrap();
        fs::write(&cache, &old).unwrap();
        let xml = marshal_xml(&legacy).unwrap();
        fs::write(&path, &xml).unwrap();
        status(root.path()).unwrap();
        assert_eq!(fs::read(&path).unwrap(), xml);
        assert_eq!(fs::read(&cache).unwrap(), old);
        update(root.path(), false).unwrap();
        let upgraded = unmarshal(&fs::read(&path).unwrap()).unwrap();
        assert_eq!(upgraded.as_dictionary().unwrap()["RunAtLoad"], b(true));
        let doc = unmarshal(&fs::read(&cache).unwrap()).unwrap();
        assert_eq!(doc.as_dictionary().unwrap()["LaunchDaemons"].as_dictionary().unwrap()[KEY], upgraded);
        update(root.path(), true).unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn fe_bluetooth_rejects_an_active_audio_plugin() {
        let root = fixture();
        let path = root.join(&KEY[1..]);
        update(root.path(), false).unwrap();
        assert!(path.exists());
        let plugin = root.join("System/Library/Audio/Plug-Ins/HAL/BTAudioHALPlugin.driver");
        fs::create_dir_all(&plugin).unwrap();
        update(root.path(), false).unwrap();
        assert!(!path.exists());
        assert!(plugin.exists());
    }

    #[test]
    fn fe_bluetooth_does_not_replace_local_jobs_or_follow_links() {
        let root = fixture();
        let cache = root.join("System/Library/xpc/launchd.plist");
        let path = root.join(&KEY[1..]);
        let before = fs::read(&cache).unwrap();
        std::os::unix::fs::symlink(&cache, &path).unwrap();
        update(root.path(), false).unwrap();
        assert!(path.is_symlink());
        fs::remove_file(&path).unwrap();
        fs::write(&path, "custom").unwrap();
        update(root.path(), false).unwrap();
        update(root.path(), true).unwrap();
        assert_eq!(fs::read(path).unwrap(), b"custom");
        assert_eq!(fs::read(cache).unwrap(), before);
    }

    #[test]
    fn fe_bluetooth_skips_disabled_custom_or_unreachable_original_services() {
        let root = fixture();
        let original = root.join("System/Library/xpc/launchd.plist.orig");
        let doc = unmarshal(&fs::read(&original).unwrap()).unwrap();
        for (key, value) in [
            ("Disabled", b(true)),
            ("Label", s("other")),
            ("MachServices", dict([])),
            ("Program", s("/usr/sbin/other")),
            ("EnvironmentVariables", dict([("BT_HCI_TRANSPORT", s("USB"))])),
        ] {
            let mut changed = doc.clone();
            let jobs =
                changed.as_dictionary_mut().unwrap().get_mut("LaunchDaemons").unwrap().as_dictionary_mut().unwrap();
            jobs.get_mut(KEY).unwrap().as_dictionary_mut().unwrap().insert(key.into(), value);
            fs::write(&original, marshal_binary(&changed).unwrap()).unwrap();
            update(root.path(), false).unwrap();
            assert!(!root.join(&KEY[1..]).exists(), "{key}");
        }
    }

    #[test]
    fn fe_bluetooth_starts_universal_mac_daemon_without_ios_strings() {
        let root = fixture();
        let path = root.join(&KEY[1..]);
        let exe = root.join(&PROGRAM[1..]);
        let mut fat = vec![0; 4096];
        fat[..4].copy_from_slice(&0xcafebabeu32.to_be_bytes());
        fat[7] = 1;
        fat[8..12].copy_from_slice(&0x0100000cu32.to_be_bytes());
        fat[16..20].copy_from_slice(&4096u32.to_be_bytes());
        fat[20..24].copy_from_slice(&(image().len() as u32).to_be_bytes());
        fat.extend_from_slice(&image());
        fs::write(&exe, &fat).unwrap();
        update(root.path(), false).unwrap();
        assert!(path.exists());
        fat[4096 + 4] = 7; // x86_64 inside a mislabeled ARM64 slice
        fs::write(&exe, &fat).unwrap();
        update(root.path(), false).unwrap();
        assert!(!path.exists());
    }

    #[test]
    fn fe_bluetooth_requires_arm64_executable_and_original_job() {
        let root = fixture();
        let path = root.join(&KEY[1..]);
        let exe = root.join(&PROGRAM[1..]);
        let mut x86 = image();
        x86[4] = 7;
        let mut dylib = image();
        dylib[12] = 6;
        let mut missing_code = image();
        missing_code[144] = 0;
        for data in [x86, dylib, missing_code, image()[..55].to_vec(), image()[..187].to_vec(), Vec::new()] {
            fs::write(&exe, data).unwrap();
            update(root.path(), false).unwrap();
            assert!(!path.exists());
        }
        fs::write(&exe, image()).unwrap();
        fs::remove_file(root.join("System/Library/xpc/launchd.plist.orig")).unwrap();
        update(root.path(), false).unwrap();
        assert!(!path.exists());
    }
}
