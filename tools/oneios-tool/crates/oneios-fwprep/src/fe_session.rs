// SPDX-License-Identifier: GPL-3.0-or-later
//! One explicit Wi-Fi join, held in memory during the Android framework shutdown.
use crate::util::{errorf, Result};
use std::io::{self, Read, Write};
use std::os::fd::{AsFd, AsRawFd};
use std::os::unix::fs::OpenOptionsExt;
use std::os::unix::net::UnixListener;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

pub(crate) fn serve(worker: bool) -> Result<()> {
    let result = if worker { relay() } else { launch() };
    result.map_err(|_| errorf!("FE Wi-Fi setup expired or unavailable"))
}

// FE 11 left a bound pathname with no listener (ECONNREFUSED) after the
// Android app disappeared. Move the listener and touch hold into a new
// session. Never keep the app's output pipes or require a live su client.
fn launch() -> io::Result<()> {
    let mut cmd = Command::new(std::env::current_exe()?);
    cmd.args(["fwprep", "fe-wifi-once", "--worker"])
        .stdin(Stdio::inherit())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    // SAFETY: setsid is async-signal-safe and acts on the new child only.
    unsafe {
        cmd.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let mut child = cmd.spawn()?;
    let mut output = child.stdout.take().unwrap();
    let mut ack = [0];
    if let Err(e) = wait_readable(&output, Duration::from_secs(10)).and_then(|_| output.read_exact(&mut ack)) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(e);
    }
    let touch = match ack[0] {
        0 => "touch unavailable",
        1 => "touch held",
        _ => return Err(io::ErrorKind::InvalidData.into()),
    };
    writeln!(io::stdout(), "@@JOIN-READY {touch}")
}

fn wait_readable(file: &impl AsRawFd, limit: Duration) -> io::Result<()> {
    let mut poll = libc::pollfd { fd: file.as_raw_fd(), events: libc::POLLIN, revents: 0 };
    let deadline = Instant::now() + limit;
    loop {
        let left = deadline.saturating_duration_since(Instant::now()).as_millis();
        if left == 0 {
            return Err(io::ErrorKind::TimedOut.into());
        }
        // SAFETY: the borrowed descriptor outlives this call.
        match unsafe { libc::poll(&mut poll, 1, left.min(i32::MAX as u128) as i32) } {
            1 if poll.revents & libc::POLLIN != 0 => return Ok(()),
            1 => return Err(io::ErrorKind::BrokenPipe.into()),
            0 => return Err(io::ErrorKind::TimedOut.into()),
            _ => {
                let e = io::Error::last_os_error();
                if e.kind() != io::ErrorKind::Interrupted {
                    return Err(e);
                }
            }
        }
    }
}

// Open before the finger sample. The host can keep this same open file
// description if it proves active and matches its own Samsung touchscreen.
fn hold_touch() -> Option<std::fs::File> {
    for index in 0..64 {
        let path = format!("/sys/class/input/event{index}/device/name");
        if std::fs::read_to_string(path).is_ok_and(|s| s.trim() == "sec_touchscreen") {
            return std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NONBLOCK | libc::O_NOFOLLOW)
                .open(format!("/dev/input/event{index}"))
                .ok();
        }
    }
    None
}

// Attach the read-only queue to the length byte already on the wire. A
// platform that rejects descriptor passing still gets the original packet.
fn deliver(
    mut client: &std::os::unix::net::UnixStream,
    packet: &[u8; 106],
    panel: Option<&std::fs::File>,
) -> io::Result<()> {
    let sent = panel.is_some_and(|fd| crate::localfd::send_fd(client, packet[0], &[fd.as_raw_fd()]).is_ok());
    client.write_all(&packet[usize::from(sent)..])
}

fn relay() -> io::Result<()> {
    // The launcher has verified the root-owned 0700 stage and set umask 077.
    let listener = UnixListener::bind(".fe-wifi-once")?;
    let digitizer = hold_touch();
    let mut packet = [0u8; 106];
    let result: io::Result<_> = (|| {
        // Avoid copying the secret into Rust's buffered stdin. Release the
        // last inherited app pipe before reporting readiness to the parent.
        let mut input = std::fs::File::from(io::stdin().as_fd().try_clone_to_owned()?);
        let null = std::fs::File::open("/dev/null")?;
        // SAFETY: this dedicated worker owns stdin and never reads it again.
        if unsafe { libc::dup2(null.as_raw_fd(), libc::STDIN_FILENO) } < 0 {
            return Err(io::Error::last_os_error());
        }
        input.read_exact(&mut packet)?;
        drop(input);
        io::stdout().lock().write_all(&[u8::from(digitizer.is_some())])?;
        io::stdout().flush()?;
        // The switch repeats the GPU and integrity gates before it stops Android.
        // Leave headroom for those checks while still bounding an abandoned request.
        wait_readable(&listener, Duration::from_secs(120))?;
        listener.set_nonblocking(true)?;
        let (client, _) = listener.accept()?;
        let mut peer = libc::ucred { pid: 0, uid: !0, gid: !0 };
        let mut len = std::mem::size_of_val(&peer) as libc::socklen_t;
        // SAFETY: SO_PEERCRED fills a bounded ucred on a connected Unix stream.
        let rc = unsafe {
            libc::getsockopt(
                client.as_raw_fd(),
                libc::SOL_SOCKET,
                libc::SO_PEERCRED,
                std::ptr::from_mut(&mut peer).cast(),
                &mut len,
            )
        };
        if rc != 0 || len as usize != std::mem::size_of_val(&peer) || peer.uid != 0 {
            return Err(io::ErrorKind::PermissionDenied.into());
        }
        client.set_write_timeout(Some(Duration::from_secs(2)))?;
        deliver(&client, &packet, digitizer.as_ref())?;
        Ok(client)
    })();
    for b in &mut packet {
        // SAFETY: the entire packet is still exclusively held by this helper.
        unsafe { std::ptr::write_volatile(b, 0) };
    }
    let mut client = result?;
    // The host connects before HAL setup, then closes after the native reader
    // opens. Keep only the passive device handle, never the key, during setup.
    client.set_read_timeout(Some(Duration::from_secs(60)))?;
    client.read(&mut [0]).map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixStream;

    #[test]
    fn fe_session_reader_without_rights_support_gets_exactly_the_legacy_packet() {
        let file = std::fs::File::open("/dev/null").unwrap();
        for panel in [None, Some(&file)] {
            for packet in [[0; 106], std::array::from_fn(|i| i as u8 + 1)] {
                let (sender, mut reader) = UnixStream::pair().unwrap();
                deliver(&sender, &packet, panel).unwrap();
                drop(sender);
                let mut got = Vec::new();
                reader.read_to_end(&mut got).unwrap();
                assert_eq!(got, packet);
            }
        }
    }
}
