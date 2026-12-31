// SPDX-License-Identifier: GPL-3.0-or-later
//! One explicit Wi-Fi join, held in memory during the Android framework shutdown.
use crate::util::{errorf, Result};
use std::io::{self, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixListener;
use std::time::Duration;

pub(crate) fn serve() -> Result<()> {
    let result = relay();
    result.map_err(|_| errorf!("FE Wi-Fi setup expired or unavailable"))
}

// Keep the native digitizer open across the gap between Android's last
// reader and xnuhost's first. Never read events, grab it or write controls.
fn hold_touch() -> Option<std::fs::File> {
    for index in 0..64 {
        let path = format!("/sys/class/input/event{index}/device/name");
        if std::fs::read_to_string(path).is_ok_and(|s| s.trim() == "sec_touchscreen") {
            return std::fs::File::open(format!("/dev/input/event{index}")).ok();
        }
    }
    None
}

fn relay() -> io::Result<()> {
    // The launcher has verified the root-owned 0700 stage and set umask 077.
    let listener = UnixListener::bind(".fe-wifi-once")?;
    let _digitizer = hold_touch();
    let mut packet = [0u8; 106];
    let result: io::Result<_> = (|| {
        io::stdin().read_exact(&mut packet)?;
        println!("@@JOIN-READY {}", if _digitizer.is_some() { "touch held" } else { "touch unavailable" });
        io::stdout().flush()?;
        let mut poll = libc::pollfd { fd: listener.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // The switch repeats the GPU and integrity gates before it stops Android.
        // Leave headroom for those checks while still bounding an abandoned request.
        // SAFETY: one valid descriptor, owned here for the entire call.
        if unsafe { libc::poll(&mut poll, 1, 120_000) } != 1 {
            return Err(io::ErrorKind::TimedOut.into());
        }
        listener.set_nonblocking(true)?;
        let (mut client, _) = listener.accept()?;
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
        client.write_all(&packet)?;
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
