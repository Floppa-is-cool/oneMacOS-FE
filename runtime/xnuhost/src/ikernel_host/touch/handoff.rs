// SPDX-License-Identifier: MIT
//! Adopt the read-only FE touchscreen queue opened before the Android sample.
use super::*;
use std::os::unix::fs::{FileTypeExt, MetadataExt};

fn same_panel(fresh: RawFd, held: RawFd) -> bool {
    let node = |fd| std::fs::metadata(format!("/proc/self/fd/{fd}"));
    let (Ok(a), Ok(b)) = (node(fresh), node(held)) else { return false };
    // SAFETY: the two owners keep the descriptors alive through this check.
    let flags = unsafe { libc::fcntl(held, libc::F_GETFL) };
    flags >= 0
        && flags & (libc::O_NONBLOCK | libc::O_ACCMODE) == libc::O_NONBLOCK
        && a.file_type().is_char_device()
        && (a.dev(), a.ino(), a.rdev()) == (b.dev(), b.ino(), b.rdev())
        && evdev::name(held, 63).as_deref() == Some("sec_touchscreen")
}

// Discard the Android gesture and any events collected before the switch.
// Only track evidence of a finger. A continuously busy or revoked reader
// cannot be substituted for a known, newly opened native descriptor.
fn discard(fd: RawFd) -> Option<bool> {
    let mut events = [InputEvent::default(); 64];
    let mut contact = false;
    for _ in 0..64 {
        let mut p = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
        // SAFETY: one live nonblocking descriptor and initialized poll record.
        match unsafe { libc::poll(&mut p, 1, 0) } {
            0 => return Some(contact),
            1 if p.revents == libc::POLLIN => {}
            _ => return None,
        }
        let n = evdev::read(fd, &mut events)?;
        contact |= events[..n].iter().any(|e| match (e.kind, e.code) {
            (EV_ABS, ABS_MT_POSITION_X | ABS_MT_POSITION_Y) => true,
            (EV_ABS, ABS_MT_TRACKING_ID) => e.value >= 0,
            (EV_KEY, BTN_TOUCH) => e.value == 1,
            _ => false,
        });
    }
    None
}

fn verified_idle(fd: RawFd, fresh: RawFd) -> Result<MtSnapshot, &'static str> {
    if !same_panel(fresh, fd) {
        return Err("mismatch");
    }
    if discard(fd) != Some(true) {
        return Err("unconfirmed");
    }
    // EVIOCSCLOCKID may discard events and insert a synchronization marker.
    // Refuse the switch if a new finger has landed or the native queue is busy.
    if !evdev::clock_monotonic(fd) || discard(fd) != Some(false) {
        return Err("busy");
    }
    let mut check = libc::pollfd { fd: fresh, events: libc::POLLIN, revents: 0 };
    // SAFETY: fresh is the live native panel descriptor.
    if unsafe { libc::poll(&mut check, 1, 0) } != 0 {
        return Err("busy");
    }
    resync(fd).filter(|mt| mt.slots.iter().all(|slot| slot.0 < 0)).ok_or("busy")
}

impl InputDevices {
    pub(in crate::ikernel_host) fn adopt_panel(&mut self, fd: Option<OwnedFd>) {
        if !self.fe {
            return;
        }
        let state = match (fd, self.devices.iter_mut().find(|d| d.touch.is_some())) {
            (Some(held), Some(device)) => {
                let touch = device.touch.as_mut().unwrap();
                if touch.protocol != MtProtocol::B {
                    "mismatch"
                } else {
                    match verified_idle(held.as_raw_fd(), device.fd.as_raw_fd()) {
                        Err(reason) => reason,
                        Ok(idle) => {
                            touch.restore(idle);
                            device.fd = held;
                            "adopted"
                        }
                    }
                }
            }
            _ => "unavailable",
        };
        logi!("ikernel: FE touch handoff {}", state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixDatagram;

    #[test]
    fn x520_handoff_discards_android_motion_and_never_adopts_an_unrelated_fd() {
        let (writer, queue) = UnixDatagram::pair().unwrap();
        queue.set_nonblocking(true).unwrap();
        let fd = queue.as_raw_fd();
        assert_eq!(discard(fd), Some(false));
        let send = |kind, code, value| {
            let e = InputEvent { kind, code, value, ..Default::default() };
            // SAFETY: repr(C) InputEvent is initialized and has no padding.
            let bytes = unsafe { std::slice::from_raw_parts(std::ptr::from_ref(&e).cast(), std::mem::size_of_val(&e)) };
            writer.send(bytes).unwrap();
        };
        send(EV_SYN, SYN_DROPPED, 0);
        send(EV_KEY, KEY_POWER, 1);
        send(EV_ABS, ABS_MT_TRACKING_ID, -1);
        assert_eq!(discard(fd), Some(false));
        send(EV_ABS, ABS_MT_POSITION_X, 17);
        send(EV_SYN, SYN_REPORT, 0);
        assert_eq!(discard(fd), Some(true));
        assert_eq!(discard(fd), Some(false));
        assert_eq!(verified_idle(fd, fd).err(), Some("mismatch"));
    }
}
