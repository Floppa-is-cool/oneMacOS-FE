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
    pub(super) startup: u64,
    waiting_lift: bool,
    movement: super::super::fe_motion::Movement,
}

impl Evidence {
    // Keep consuming the live evdev stream while the splash is on screen.
    // A held splash contact must never turn into a button-down on the desktop.
    pub(super) fn before_display(
        &mut self,
        ready: bool,
        t: &mut Touch,
        e: &InputEvent,
        resync: &mut dyn FnMut() -> Option<MtSnapshot>,
    ) -> bool {
        if ready && !self.waiting_lift {
            return false;
        }
        self.startup += 1;
        t.event(e, resync);
        self.waiting_lift = t.slots.iter().any(|slot| slot.id >= 0);
        t.pointer_slot = None;
        for slot in &mut t.slots {
            slot.sent_id = -1;
        }
        if let Some(scroll) = &mut t.scroll {
            *scroll = Scroll::default();
        }
        true
    }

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
        self.movement.record(frame, sent);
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
    let input = Path::new("/sys/class/input").join(format!("event{node}/device"));
    let status = std::fs::read_to_string(input.join("device/power/runtime_status")).unwrap_or_default();
    let pm = match status.trim() {
        s @ ("active" | "suspended" | "suspending" | "resuming" | "unsupported") => s,
        _ => "unknown",
    };
    let tsp = tsp_state(Path::new("/sys/class/sec"));
    let live = device.and_then(|(_, fd)| resync(fd)).map_or(-1, |s| s.slots.iter().filter(|s| s.0 >= 0).count() as i32);
    let input_flags = input_state(&input, Path::new("/sys/kernel/irq"));
    format!("node={node} tsp={} pm={pm} live={live} {input_flags}", tsp.as_deref().unwrap_or("?"))
}

// Unlike the Samsung tsp switch, these belong to the Linux input device.
// Only report an IRQ count when that exact input's parent names the IRQ.
fn input_state(input: &Path, irqs: &Path) -> String {
    let flag = |name| match std::fs::read_to_string(input.join(name)).unwrap_or_default().trim() {
        "0" => '0',
        "1" => '1',
        _ => '?',
    };
    let irq_count = || {
        let irq = std::fs::read_to_string(input.join("device/irq")).ok()?.trim().parse::<u32>().ok()?;
        if irq == 0 {
            return None;
        }
        std::fs::read_to_string(irqs.join(format!("{irq}/per_cpu_count")))
            .ok()?
            .trim()
            .split(',')
            .try_fold(0i64, |sum, s| sum.checked_add(i64::from(s.trim().parse::<u32>().ok()?)))
    };
    // Device-tree compatible values are NUL-delimited. Do not copy arbitrary
    // hardware strings or assume all SM-X520 revisions use the same controller.
    let compatible = std::fs::read(input.join("device/of_node/compatible")).unwrap_or_default();
    let matches = |name| compatible.split(|b| *b == 0).any(|s| s == name);
    let chip = match (matches(&b"himax,hxcommon"[..]), matches(&b"nvt_ts_spi"[..])) {
        (true, false) => "himax",
        (false, true) => "novatek",
        _ => "unknown",
    };
    format!("inhibited={} enabled={} irq={} chip={chip}", flag("inhibited"), flag("enabled"), irq_count().unwrap_or(-1))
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

// An event-driven resync cannot recover from a completely silent queue. Only
// the FE direct pointer may follow the kernel's live protocol-B slots. Require
// an initial empty state and let real contact events take over permanently.
#[derive(Default)]
pub(super) struct Fallback {
    next: Option<Instant>,
    slots: Option<usize>,
    armed: bool,
    active: bool,
    native: bool,
    failed: bool,
    checks: u64,
    held: u64,
    frames: u64,
    errors: u64,
}

enum Sample {
    Idle,
    Live(MtSnapshot),
    Busy,
}

fn sample(
    t: &Touch,
    count: usize,
    mut query: impl FnMut(u16) -> Option<[i32; SLOTS]>,
    selected: impl FnOnce() -> Option<usize>,
) -> Option<Sample> {
    let ids = query(ABS_MT_TRACKING_ID)?;
    // EVIOCGMTSLOTS leaves the unused tail untouched. Zero is a live ID.
    if ids[..count].iter().all(|id| *id < 0) {
        return Some(Sample::Idle);
    }
    let xs = query(ABS_MT_POSITION_X)?;
    let ys = query(ABS_MT_POSITION_Y)?;
    let cur = selected()?;
    if cur >= count || query(ABS_MT_TRACKING_ID)?[..count] != ids[..count] {
        return Some(Sample::Busy); // lift, replacement or second contact during the query
    }
    let mut slots = [(-1, 0, 0); SLOTS];
    for i in 0..count {
        if ids[i] >= 0 {
            if !(t.ax.min..=t.ax.max).contains(&xs[i]) || !(t.ay.min..=t.ay.max).contains(&ys[i]) {
                return None;
            }
            slots[i] = (ids[i], xs[i], ys[i]);
        }
    }
    Some(Sample::Live(MtSnapshot { selected: cur, slots }))
}

impl Fallback {
    pub(super) fn reset_reader(&mut self) {
        *self =
            Self { checks: self.checks, held: self.held, frames: self.frames, errors: self.errors, ..Self::default() };
    }

    pub(super) fn observe(&mut self, e: &InputEvent) {
        if matches!(
            (e.kind, e.code),
            (EV_KEY, BTN_TOUCH)
                | (EV_ABS, ABS_MT_TRACKING_ID | ABS_MT_POSITION_X | ABS_MT_POSITION_Y)
                | (EV_SYN, SYN_DROPPED)
        ) {
            self.native = true;
        }
    }

    pub(super) fn timeout(&self, now: Instant) -> i32 {
        if self.native || self.failed {
            return -1;
        }
        let Some(next) = self.next else { return 0 };
        next.saturating_duration_since(now).as_nanos().div_ceil(1_000_000).min(i32::MAX as u128) as i32
    }

    // Start at 32 ms (one tracking-ID query while idle), speed up only for
    // live touches. Avoid sampling while the screen is off or before ready.
    pub(super) fn tick(&mut self, devices: &mut [Device], panel: &Panel, mut send: impl FnMut(&[u8], u64) -> bool) {
        let now = Instant::now();
        if self.timeout(now) != 0 {
            return;
        }
        self.next = Some(now + Duration::from_millis(250));
        let Some(d) = devices.iter_mut().find(|d| d.touch.is_some()) else { return };
        let Some(t) = d.touch.as_mut() else { return };
        if t.protocol != MtProtocol::B || t.ax.max <= t.ax.min || t.ay.max <= t.ay.min {
            self.failed = true;
            return;
        }
        let fd = d.fd.as_raw_fd();
        let enabled = crate::session::is_guest_ready() && power(panel) == DisplayPower::On && panel.connected();
        if !enabled && !self.active {
            self.armed = false;
            return;
        }
        let result = if enabled {
            self.checks += 1;
            let count = self.slots.or_else(|| {
                let info = evdev::abs(fd, ABS_MT_SLOT)?;
                (info.minimum == 0 && (0..SLOTS as i32).contains(&info.maximum)).then(|| info.maximum as usize + 1)
            });
            self.slots = count;
            let result = count.and_then(|count| {
                sample(
                    t,
                    count,
                    |code| evdev::mt_slots(fd, code),
                    || usize::try_from(evdev::abs(fd, ABS_MT_SLOT)?.value).ok(),
                )
            });
            // If a real packet arrived while reading axes, drain it first.
            if !matches!(result, Some(Sample::Idle)) || self.active {
                let mut p = libc::pollfd { fd, events: libc::POLLIN, revents: 0 };
                // SAFETY: d holds the descriptor across the nonblocking call.
                if unsafe { libc::poll(&mut p, 1, 0) } != 0 {
                    return;
                }
            }
            result
        } else {
            Some(Sample::Idle) // release any existing drag on screen-off
        };
        let ns = xh_core::time::monotonic_ns();
        self.apply(t, result, ns, |frame| send(frame, ns));
        if enabled {
            self.next = Some(now + Duration::from_millis(if self.active { 12 } else { 32 }));
        } else {
            self.armed = false;
        }
    }

    fn apply(&mut self, t: &mut Touch, result: Option<Sample>, ns: u64, send: impl FnOnce(&[u8]) -> bool) {
        let frame = match result {
            Some(Sample::Idle) => {
                self.armed = true;
                if !std::mem::take(&mut self.active) {
                    return;
                }
                t.disconnect(ns)
            }
            Some(Sample::Live(snapshot)) => {
                self.held += 1;
                if !self.armed {
                    return;
                }
                self.active = true;
                t.restore(snapshot);
                t.frame(ns)
            }
            Some(Sample::Busy) => return,
            None => {
                self.errors += 1;
                self.failed = self.errors >= 3;
                self.armed = false;
                if !std::mem::take(&mut self.active) {
                    return;
                }
                t.disconnect(ns)
            }
        };
        if !frame.is_empty() {
            if send(frame) {
                self.frames += 1;
            } else {
                // Lost the panel link. Wait for a new idle-to-contact edge.
                t.disconnect(ns);
                self.active = false;
                self.armed = false;
            }
        }
    }

    pub(super) fn report(&self) {
        logi!(
            "ikernel: FE touch fallback checks={} held={} frames={} errors={} native={}",
            self.checks,
            self.held,
            self.frames,
            self.errors,
            u8::from(self.native)
        );
    }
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

    fn mouse() -> Touch {
        let axis = Axis { min: 0, max: 1000 };
        let mut t = Touch::with_mode(axis, axis, None, TouchWireMode::TouchMouse { rotate_deg: 90 });
        t.scroll = Some(Scroll::default());
        t
    }

    #[test]
    fn x520_splash_contact_cannot_become_a_desktop_drag() {
        let mut t = mouse();
        let mut counts = Evidence::default();
        let syn = InputEvent { kind: EV_SYN, code: SYN_REPORT, ..InputEvent::default() };
        let id = |t: &mut Touch, value| {
            t.event(
                &InputEvent { kind: EV_ABS, code: ABS_MT_TRACKING_ID, value, ..InputEvent::default() },
                &mut || None,
            );
        };
        id(&mut t, 0);
        assert!(counts.before_display(false, &mut t, &syn, &mut || None));
        assert!(counts.before_display(true, &mut t, &syn, &mut || None));
        id(&mut t, -1);
        assert!(counts.before_display(true, &mut t, &syn, &mut || None));
        assert_eq!((counts.startup, counts.sent, counts.rejected), (3, 0, 0));
        id(&mut t, 1);
        assert!(!counts.before_display(true, &mut t, &syn, &mut || None));
        assert_eq!(&t.event(&syn, &mut || None)[20..24], b"IDPT");
        assert_eq!(t.pointer_slot, Some(0));
    }

    fn live(x: i32) -> Option<Sample> {
        let mut slots = [(-1, 0, 0); SLOTS];
        slots[3] = (0, x, 500);
        Some(Sample::Live(MtSnapshot { selected: 3, slots }))
    }

    #[test]
    fn x520_idle_slot_probe_ignores_zero_tail_and_rejects_torn_snapshots() {
        let t = mouse();
        let mut ids = [0; SLOTS];
        ids[..4].fill(-1);
        let mut calls = 0;
        let idle = sample(
            &t,
            4,
            |code| {
                calls += 1;
                assert_eq!(code, ABS_MT_TRACKING_ID);
                Some(ids)
            },
            || panic!("idle probe must not read other axes"),
        );
        assert!(matches!(idle, Some(Sample::Idle)));
        assert_eq!(calls, 1);
        ids[3] = 0;
        let read = |last_id, x| {
            let mut ids = ids;
            sample(
                &t,
                4,
                |code| match code {
                    ABS_MT_TRACKING_ID => {
                        let result = ids;
                        ids[3] = last_id;
                        Some(result)
                    }
                    ABS_MT_POSITION_X => Some([x; SLOTS]),
                    ABS_MT_POSITION_Y => Some([500; SLOTS]),
                    _ => panic!(),
                },
                || Some(3),
            )
        };
        let Some(Sample::Live(snapshot)) = read(0, 250) else { panic!() };
        assert_eq!(snapshot.slots[3], (0, 250, 500));
        assert_eq!(snapshot.slots[4].0, -1);
        assert!(matches!(read(-1, 250), Some(Sample::Busy)));
        assert!(matches!(read(1, 250), Some(Sample::Busy)));
        assert!(read(0, 1001).is_none());
    }

    #[test]
    fn x520_fallback_requires_idle_edge_and_shares_native_rotation_drag_and_lift() {
        let mut t = mouse();
        let mut f = Fallback::default();
        let mut frames = Vec::new();
        let mut emit = |frame: &[u8]| {
            let (time, n) = wire::ClientMsg::decode(frame).unwrap().unwrap();
            assert!(matches!(time, wire::ClientMsg::Time(_)));
            frames.push(wire::ClientMsg::decode(&frame[n..]).unwrap().unwrap().0);
            true
        };
        f.apply(&mut t, live(250), 1, &mut emit);
        f.apply(&mut t, Some(Sample::Idle), 2, &mut emit);
        f.apply(&mut t, live(250), 3, &mut emit);
        f.apply(&mut t, live(250), 4, &mut emit);
        f.apply(&mut t, live(750), 5, &mut emit);
        f.apply(&mut t, Some(Sample::Idle), 6, &mut emit);
        f.apply(&mut t, Some(Sample::Idle), 7, &mut emit);
        let pointer = |buttons, y| wire::ClientMsg::Pointer { buttons, absolute: true, x: 0.5, y };
        assert_eq!(frames, [pointer(1, 0.25), pointer(1, 0.75), pointer(0, 0.75)]);
        assert_eq!(f.frames, 3);
    }

    #[test]
    fn x520_real_stream_preempts_fallback_and_failed_reads_release_a_drag() {
        let mut f = Fallback::default();
        let mut t = mouse();
        f.apply(&mut t, Some(Sample::Idle), 1, |_| panic!());
        f.apply(&mut t, live(200), 2, |_| true);
        assert_eq!(t.pointer_slot, Some(3));
        f.apply(&mut t, None, 3, |_| true);
        assert!(t.pointer_slot.is_none());
        assert_eq!(f.frames, 2);
        f.apply(&mut t, live(200), 4, |_| panic!("no idle state after error"));
        f.apply(&mut t, None, 5, |_| panic!());
        f.apply(&mut t, None, 6, |_| panic!());
        let now = Instant::now();
        assert_eq!(f.timeout(now), -1);
        f.reset_reader();
        f.next = Some(now + Duration::from_micros(1001));
        assert_eq!(f.timeout(now), 2);
        assert_eq!(f.timeout(now + Duration::from_millis(2)), 0);
        f.observe(&InputEvent { kind: EV_KEY, code: BTN_TOUCH, value: 1, ..InputEvent::default() });
        assert_eq!(f.timeout(now), -1);
    }

    #[test]
    fn x520_reports_only_exact_input_flags_and_parent_irq_count() {
        let input = std::env::temp_dir().join(format!("fe-flags-{}", std::process::id()));
        std::fs::create_dir_all(input.join("device")).unwrap();
        std::fs::create_dir_all(input.join("15")).unwrap();
        std::fs::write(input.join("enabled"), "private").unwrap();
        std::fs::write(input.join("15/per_cpu_count"), "4, 3, 10\n").unwrap();
        assert_eq!(input_state(&input, &input), "inhibited=? enabled=? irq=-1 chip=unknown");
        std::fs::write(input.join("device/irq"), "15\n").unwrap();
        std::fs::write(input.join("inhibited"), "0\n").unwrap();
        std::fs::write(input.join("enabled"), "1\n").unwrap();
        std::fs::create_dir_all(input.join("device/of_node")).unwrap();
        let compatible = input.join("device/of_node/compatible");
        std::fs::write(&compatible, b"private\0nvt_ts_spi\0").unwrap();
        assert_eq!(input_state(&input, &input), "inhibited=0 enabled=1 irq=17 chip=novatek");
        std::fs::write(&compatible, b"himax,hxcommon\0").unwrap();
        assert!(input_state(&input, &input).ends_with("chip=himax"));
        std::fs::write(&compatible, b"fake_himax,hxcommon\0").unwrap();
        assert!(input_state(&input, &input).ends_with("chip=unknown"));
        std::fs::write(&compatible, b"himax,hxcommon\0nvt_ts_spi\0").unwrap();
        assert!(input_state(&input, &input).ends_with("chip=unknown"));
        std::fs::remove_dir_all(&input).unwrap();
    }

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
    fn x520_manual_reopen_requires_idle_slots_no_activity_and_empty_queue() {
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
