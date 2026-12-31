// SPDX-License-Identifier: MIT
//! SM-X520 only. Compare the same native digitizer across Android and macOS.
//! Never report positions, tracking identifiers, keystrokes or arbitrary sysfs text.

use super::*;
use std::path::Path;
use std::time::{Duration, Instant};

// Reuse the FE hotplug fd to wake the input thread when session/ready closes.
// The session atomic decides readiness, never a path or untrusted file content.
pub(super) fn watch_ready(watch: &OwnedFd, dir: &str) -> Option<i32> {
    let path = std::ffi::CString::new(dir).ok()?;
    // SAFETY: watch is live and path is NUL terminated.
    let wd =
        unsafe { libc::inotify_add_watch(watch.as_raw_fd(), path.as_ptr(), libc::IN_CLOSE_WRITE | libc::IN_MASK_ADD) };
    (wd >= 0).then_some(wd)
}

pub(super) fn take_ready(watch: Option<&OwnedFd>, pending: &mut Option<i32>, ready: bool) -> bool {
    if !ready {
        return false;
    }
    let Some(wd) = pending.take() else { return false };
    if let Some(fd) = watch {
        // SAFETY: this is the watch added for the session folder only.
        // Android declares the watch ID unsigned. Only nonnegative IDs get here.
        unsafe { libc::inotify_rm_watch(fd.as_raw_fd(), wd as _) };
    }
    true
}

#[derive(Default)]
pub(super) struct Evidence {
    syn: u64,
    button: u64,
    down: u64,
    pos: u64,
    drops: u64,
    pub(super) recovered: u64,
    pub(super) misses: u64,
    sent: u64,
    rejected: u64,
    wheel: u64,
}

impl Evidence {
    // No activity, a successful idle slot query and an empty event queue.
    // Do not discard a held contact, partial frame or failed slot query.
    pub(super) fn silent(&self, fd: RawFd, snapshot: Option<MtSnapshot>) -> bool {
        if self.button != 0
            || self.down != 0
            || self.pos != 0
            || self.drops != 0
            || !snapshot.is_some_and(|s| s.slots.iter().all(|slot| slot.0 < 0))
        {
            return false;
        }
        let mut p = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        // SAFETY: the owner holds fd through this nonblocking check.
        unsafe { libc::poll(&mut p, 1, 0) == 0 }
    }

    pub(super) fn observe(&mut self, e: &InputEvent) {
        match (e.kind, e.code) {
            (EV_SYN, SYN_REPORT) => self.syn += 1,
            (EV_SYN, SYN_DROPPED) => self.drops += 1,
            (EV_KEY, BTN_TOUCH) if e.value == 1 => self.button += 1,
            (EV_ABS, ABS_MT_TRACKING_ID) if e.value >= 0 => self.down += 1,
            (EV_ABS, ABS_MT_POSITION_X | ABS_MT_POSITION_Y) => self.pos += 1,
            _ => {}
        }
    }

    pub(super) fn delivery(&mut self, frame: &[u8], sent: bool) {
        if sent {
            self.sent += 1;
            if frame.get(20..24) == Some(b"IDCR") {
                self.wheel += 1;
            }
        } else {
            self.rejected += 1;
        }
    }
}

impl std::fmt::Display for Evidence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "syn={} button={} down={} pos={} drops={} recovered={} misses={} sent={} rejected={} wheel={}",
            self.syn,
            self.button,
            self.down,
            self.pos,
            self.drops,
            self.recovered,
            self.misses,
            self.sent,
            self.rejected,
            self.wheel
        )
    }
}

fn tsp_state(sec: &Path) -> Option<String> {
    let mut matched = std::fs::read_dir(sec).ok()?.flatten().filter(|entry| {
        entry.file_name().as_encoded_bytes().starts_with(b"tsp")
            && std::fs::read_to_string(entry.path().join("input/name")).is_ok_and(|s| s.trim() == "sec_touchscreen")
    });
    let path = matched.next()?.path();
    if matched.next().is_some() {
        return None;
    }
    let raw = std::fs::read_to_string(path.join("enabled")).ok()?;
    let value = raw.trim();
    (!value.is_empty()
        && value.len() <= 12
        && value.split(',').all(|field| field.parse::<i32>().is_ok() && !field.starts_with('+')))
    .then(|| value.to_owned())
}

fn state(device: Option<(&str, RawFd)>) -> String {
    let node = device.and_then(|(path, _)| path.strip_prefix("/dev/input/event")?.parse::<i32>().ok()).unwrap_or(-1);
    let status = std::fs::read_to_string(format!("/sys/class/input/event{node}/device/device/power/runtime_status"))
        .unwrap_or_default();
    let pm = match status.trim() {
        s @ ("active" | "suspended" | "suspending" | "resuming" | "unsupported") => s,
        _ => "unknown",
    };
    let tsp = tsp_state(Path::new("/sys/class/sec"));
    let live = device.and_then(|(_, fd)| resync(fd)).map_or(-1, |s| s.slots.iter().filter(|s| s.0 >= 0).count() as i32);
    format!("node={node} tsp={} pm={pm} live={live}", tsp.as_deref().unwrap_or("?"))
}

pub(super) fn snapshot(phase: &str, devices: &[Device]) {
    let device = devices.iter().find(|d| d.touch.is_some()).map(|d| (d.path.as_str(), d.fd.as_raw_fd()));
    logi!("ikernel: FE touch {} {}", phase, state(device));
}

// A separate evdev file description gets its own event queue, leaving Android's
// events intact. Open no keyboard or pen, even when event numbers change.
pub(crate) fn android(sample: bool) {
    let device = (0..MAX_EVENT_DEVS).find_map(|index| {
        let path = format!("/sys/class/input/event{index}/device/name");
        if std::fs::read_to_string(path).ok()?.trim() != "sec_touchscreen" {
            return None;
        }
        let (path, fd) = evdev::open(index)?;
        (evdev::name(fd.as_raw_fd(), 63)?.trim() == "sec_touchscreen").then_some((path, fd))
    });
    let info = state(device.as_ref().map(|(path, fd)| (path.as_str(), fd.as_raw_fd())));
    println!("FE touch {} {info}", if sample { "before" } else { "after" });
    if sample {
        if let Some((_, fd)) = device {
            println!("FE touch android {}", capture(fd.as_raw_fd(), Duration::from_secs(4)));
        }
    }
}

fn capture(fd: RawFd, limit: Duration) -> Evidence {
    let mut counts = Evidence::default();
    let mut events = [InputEvent::default(); 64];
    let mut p = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
    let end = Instant::now() + limit;
    while let Some(left) = end.checked_duration_since(Instant::now()) {
        // SAFETY: the owner holds this nonblocking descriptor throughout the call.
        if unsafe { libc::poll(&mut p, 1, left.as_millis() as i32) } <= 0 || p.revents & libc::POLLIN == 0 {
            break;
        }
        let Some(n) = evdev::read(fd, &mut events) else { break };
        for event in &events[..n] {
            counts.observe(event);
        }
    }
    counts
}

// IDPT is an absolute mouse. A second contact must release the drag before
// IDCR scrolls. Never turn the remaining finger into a fresh press.
#[derive(Default)]
pub(super) struct Scroll {
    active: bool,
    pair: Option<([i32; 2], f32, f32)>,
}

impl Scroll {
    pub(super) fn frame(&mut self, touch: &mut Touch, rotate: u32, ns: u64) -> bool {
        let mut contacts = touch.slots.iter().filter(|s| s.id >= 0);
        let Some(a) = contacts.next() else {
            *self = Self::default();
            return false;
        };
        let Some(b) = contacts.next() else {
            self.pair = None;
            return self.active;
        };
        self.active = true;
        let mut pair = None;
        if contacts.next().is_none() {
            let x = (touch.ax.unit(a.x) + touch.ax.unit(b.x)) * 0.5;
            let y = (touch.ay.unit(a.y) + touch.ay.unit(b.y)) * 0.5;
            let (x, y) = rotate_unit_xy(x, y, rotate);
            let ids = [a.id, b.id];
            if let Some((previous, px, py)) = self.pair.filter(|p| p.0 == ids) {
                // Use iKernel's trackpad gain in guest pixels on FE's fixed panel.
                let dx = (x - px) * 2304.0 * 0.12;
                let dy = (y - py) * 1440.0 * 0.12;
                if dx.abs() > 0.06 || dy.abs() > 0.06 {
                    touch.records.extend_from_slice(&wire::time(ns));
                    touch.records.extend_from_slice(&wire::wheel_xy(dy, dx));
                } else {
                    pair = Some((previous, px, py));
                }
            }
            pair.get_or_insert((ids, x, y));
        }
        self.pair = pair;
        if let Some(owner) = touch.pointer_slot.take() {
            let s = &mut touch.slots[owner];
            let (x, y) = rotate_unit_xy(s.sent_xy.0, s.sent_xy.1, rotate);
            s.sent_id = -1;
            touch.records.extend_from_slice(&wire::time(ns));
            touch.records.extend_from_slice(&wire::pointer(0, true, x, y));
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn x520_ready_watch_consumed_only_once_preserves_device_watch() {
        let tmp = std::env::temp_dir().join(format!("fe-ready-{}", std::process::id()));
        std::fs::create_dir_all(tmp.join("session")).unwrap();
        let devices = std::ffi::CString::new(tmp.as_os_str().as_encoded_bytes()).unwrap();
        let watch = input_watch(&devices).unwrap();
        let mut pending = watch_ready(&watch, tmp.join("session").to_str().unwrap());
        assert!(pending.is_some());
        assert!(!take_ready(Some(&watch), &mut pending, false));
        std::fs::write(tmp.join("session/ready"), "ready\n").unwrap();
        let read = || {
            let mut buf = [0u8; 1024];
            // SAFETY: writable buffer on the live, nonblocking watch.
            unsafe { libc::read(watch.as_raw_fd(), buf.as_mut_ptr().cast(), buf.len()) }
        };
        assert!(read() > 0);
        assert!(take_ready(Some(&watch), &mut pending, true));
        assert!(!take_ready(Some(&watch), &mut pending, true));
        let _ = read(); // IN_IGNORED from removing the session watch.
        std::fs::write(tmp.join("event1"), "").unwrap();
        assert!(read() > 0);
        std::fs::remove_dir_all(tmp).unwrap();
    }

    #[test]
    fn x520_initial_reopen_requires_idle_slots_no_activity_and_empty_queue() {
        use std::io::Write;
        let (reader, mut writer) = std::os::unix::net::UnixStream::pair().unwrap();
        let fd = reader.as_raw_fd();
        let idle = || Some(MtSnapshot { selected: 0, slots: [(-1, 0, 0); SLOTS] });
        let quiet = Evidence::default();
        assert!(quiet.silent(fd, idle()));
        assert!(!quiet.silent(fd, None));
        let mut live = idle().unwrap();
        live.slots[3].0 = 0;
        assert!(!quiet.silent(fd, Some(live)));
        for (kind, code) in
            [(EV_KEY, BTN_TOUCH), (EV_ABS, ABS_MT_TRACKING_ID), (EV_ABS, ABS_MT_POSITION_X), (EV_SYN, SYN_DROPPED)]
        {
            let mut counts = Evidence::default();
            counts.observe(&InputEvent { kind, code, value: 1, ..InputEvent::default() });
            assert!(!counts.silent(fd, idle()));
        }
        writer.write_all(&[1]).unwrap();
        assert!(!quiet.silent(fd, idle()));
    }

    #[test]
    fn x520_tsp_state_requires_one_exact_native_input_and_only_numbers() {
        let sec = std::env::temp_dir().join(format!("fe-tsp-{}", std::process::id()));
        for (dir, name) in [("tsp1", "sec_touchscreen"), ("tsp2", "sec_touchscreen2"), ("tsp_pen", "sec_e-pen")] {
            let p = sec.join(dir);
            std::fs::create_dir_all(p.join("input")).unwrap();
            std::fs::write(p.join("input/name"), name).unwrap();
            std::fs::write(p.join("enabled"), "private detail").unwrap();
        }
        assert_eq!(tsp_state(&sec), None);
        std::fs::write(sec.join("tsp1/enabled"), "2,1\n").unwrap();
        assert_eq!(tsp_state(&sec).as_deref(), Some("2,1"));
        assert_eq!(std::fs::read_to_string(sec.join("tsp1/enabled")).unwrap(), "2,1\n");
        std::fs::write(sec.join("tsp2/input/name"), "sec_touchscreen").unwrap();
        assert_eq!(tsp_state(&sec), None);
        std::fs::remove_dir_all(&sec).unwrap();
    }

    #[test]
    fn x520_android_sample_counts_edges_without_coordinates_or_key_values() {
        use std::io::Write;
        use std::os::unix::net::UnixStream;
        let (reader, mut writer) = UnixStream::pair().unwrap();
        reader.set_nonblocking(true).unwrap();
        for (kind, code, value) in [
            (EV_KEY, KEY_POWER, 1),
            (EV_KEY, BTN_TOUCH, 1),
            (EV_ABS, ABS_MT_TRACKING_ID, 17493),
            (EV_ABS, ABS_MT_POSITION_X, 1319),
            (EV_ABS, ABS_MT_POSITION_Y, 245),
            (EV_SYN, SYN_REPORT, 0),
            (EV_SYN, SYN_DROPPED, 0),
            (EV_ABS, ABS_MT_TRACKING_ID, -1),
            (EV_KEY, BTN_TOUCH, 0),
            (EV_SYN, SYN_REPORT, 0),
        ] {
            let event = InputEvent { kind, code, value, ..InputEvent::default() };
            // SAFETY: InputEvent is repr(C), 24 initialized bytes without padding.
            let bytes = unsafe { std::slice::from_raw_parts(std::ptr::from_ref(&event).cast::<u8>(), 24) };
            writer.write_all(bytes).unwrap();
        }
        drop(writer);
        let stats = capture(reader.as_raw_fd(), Duration::from_secs(1));
        assert_eq!(
            stats.to_string(),
            "syn=2 button=1 down=1 pos=2 drops=1 recovered=0 misses=0 sent=0 rejected=0 wheel=0"
        );
    }
}
