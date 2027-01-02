// SPDX-License-Identifier: MIT
//! FE only: compare cadence during sustained finger movement, independently
//! from the raw session tail (which often covers logout or an idle desktop).
use std::sync::atomic::{AtomicU64, Ordering};
use xh_core::logi;

// One writer: FE's touch reader. The low 16 bits identify a burst and kind,
// the high 48 contain the latest monotonic sample time in microseconds.
// No coordinates or tracking IDs cross to the scanout thread.
static ACTIVE: AtomicU64 = AtomicU64::new(0);
const GAP_US: u64 = 120_000;
const LIMIT: usize = 4096;

fn recent(active: u64, now_us: u64) -> bool {
    let stamp = active >> 16;
    stamp != 0 && now_us.checked_sub(stamp).is_some_and(|age| age <= GAP_US)
}

pub(super) fn activity(now_us: u64) -> &'static str {
    let sample = ACTIVE.load(Ordering::Relaxed);
    if !recent(sample, now_us) {
        "other"
    } else if sample & 1 == 0 {
        "drag"
    } else {
        "scroll"
    }
}

#[derive(Default)]
pub(super) struct Movement {
    last_us: u64,
    burst: u16,
}

impl Movement {
    pub fn record(&mut self, frame: &[u8], sent: bool) {
        ACTIVE.store(self.update(frame, sent), Ordering::Relaxed);
    }

    fn update(&mut self, frame: &[u8], sent: bool) -> u64 {
        // Release/replacement, disconnect, an incomplete timestamp or any
        // other wire record ends the sample. Ignore the first down or wheel.
        let kind = if sent && frame.len() == 40 && &frame[..4] == b"IDTM" {
            match &frame[20..24] {
                b"IDPT" if frame[24] == 1 => Some(0),
                b"IDCR" => Some(1),
                _ => None,
            }
        } else {
            None
        };
        let Some(kind) = kind else {
            self.last_us = 0;
            return 0;
        };
        let us = u64::from_le_bytes(frame[4..12].try_into().unwrap()) / 1000;
        let old = std::mem::replace(&mut self.last_us, us);
        if old == 0 || us <= old || us - old > GAP_US || self.burst & 1 != kind {
            self.burst = (self.burst.wrapping_add(2) & !1) | kind;
            return 0;
        }
        (us << 16) | self.burst as u64
    }
}

#[derive(Default)]
struct Times {
    values: Vec<u32>,
    count: u64,
}

impl Times {
    fn push(&mut self, ns: u64) {
        let us = (ns / 1000).min(u32::MAX as u64) as u32;
        if self.values.is_empty() {
            self.values.reserve_exact(LIMIT);
        }
        if self.values.len() == LIMIT {
            self.values[self.count as usize % LIMIT] = us;
        } else {
            self.values.push(us);
        }
        self.count += 1;
    }

    // Sort only after all display buffers have been released.
    fn summary(&mut self, kms: bool) -> Option<String> {
        let n = self.values.len();
        if n == 0 {
            return None;
        }
        let sum: u64 = self.values.iter().map(|&v| u64::from(v)).sum();
        let rate = if kms && sum > 0 {
            format!(" fps_x100={}", (n as u64 * 100_000_000 + sum / 2) / sum)
        } else {
            String::new()
        };
        self.values.sort_unstable();
        let rank = |p: usize| self.values[(n * p).div_ceil(100) - 1];
        Some(format!(
            "n={n} total={} sum_us={sum} us p50={} p95={} p99={} max={}{rate}",
            self.count,
            rank(50),
            rank(95),
            rank(99),
            rank(100)
        ))
    }
}

#[derive(Default)]
pub(super) struct Cadence {
    previous: Option<(u16, u64, u64)>,
    times: [[Times; 5]; 2],
}

impl Cadence {
    pub fn boundary(&mut self) {
        self.previous = None;
    }

    pub fn committed(&mut self, swap: u64, received: u64, kms: u64) {
        self.sample(ACTIVE.load(Ordering::Relaxed), swap, received, kms);
    }

    fn sample(&mut self, active: u64, swap: u64, received: u64, kms: u64) {
        if !recent(active, kms / 1000) {
            self.boundary();
            return;
        }
        // A FRAME retains its receipt time across retries. A mailbox replacement
        // carries its own clock. Never substitute receipt for a missing SwapEnd.
        let valid_rx = received != 0 && received <= kms;
        let swap = if valid_rx && swap <= received { swap } else { 0 };
        let token = active as u16;
        if let Some((old, before, commit)) = self.previous.replace((token, swap, kms)) {
            if old == token && kms > commit {
                let [guest, panel, latency, to_rx, from_rx] = &mut self.times[(token & 1) as usize];
                panel.push(kms - commit);
                if valid_rx {
                    from_rx.push(kms - received);
                }
                if swap != 0 {
                    to_rx.push(received - swap);
                    latency.push(kms - swap);
                    if before != 0 && swap > before {
                        guest.push(swap - before);
                    }
                }
            }
        }
    }

    pub fn report(&mut self) {
        for (kind, group) in ["drag", "scroll"].into_iter().zip(&mut self.times) {
            for (stage, times) in ["swap", "kms", "swap-to-kms", "swap-to-rx", "rx-to-kms"].into_iter().zip(group) {
                if let Some(line) = times.summary(stage == "kms") {
                    logi!("ikernel: FE motion {} {} {}", kind, stage, line);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::wire;
    use super::*;
    #[test]
    fn x520_motion_separates_taps_scroll_breaks_and_missing_swap_clocks() {
        let mut m = Movement::default();
        let mut c = Cadence::default();
        let mut feed = |ms, rec: [u8; 20], swap| {
            let frame = [wire::time(ms * 1_000_000u64), rec].concat();
            c.sample(m.update(&frame, true), swap * 1_000_000u64, ms * 1_000_000u64 - 500_000, ms * 1_000_000u64);
        };
        let drag = wire::pointer(1, true, 0.2, 0.3);
        let wheel = wire::wheel(0.5);
        feed(10, drag, 8);
        feed(20, wire::pointer(0, true, 0.2, 0.3), 18);
        feed(27, drag, 26);
        feed(38, drag, 36);
        feed(50, drag, 46);
        feed(56, wheel, 53);
        feed(68, wheel, 61);
        feed(90, wheel, 0);
        feed(110, wheel, 109);
        feed(800, wheel, 790);
        feed(811, wheel, 810);
        assert_eq!(c.times[0][0].values, [10000]);
        assert_eq!(c.times[0][1].values, [12000]);
        assert_eq!(c.times[0][2].values, [4000]);
        assert_eq!(c.times[0][3].values, [3500]);
        assert_eq!(c.times[0][4].values, [500]);
        assert!(c.times[1][0].values.is_empty());
        assert_eq!(c.times[1][1].values, [22000, 20000]);
        assert_eq!(c.times[1][2].values, [1000]);
        assert_eq!(c.times[1][3].values, [500]);
        assert_eq!(c.times[1][4].values, [500, 500]);
        c.sample((811000 << 16) | 3, 0, 0, 1_000_000_000);
        assert!(c.previous.is_none());
    }

    #[test]
    fn x520_motion_counts_receiver_wait_only_for_ordered_stamps_and_one_burst() {
        let mut c = Cadence::default();
        let active = (1000 << 16) | 2;
        c.sample(active, 1_000_000, 1_500_000, 2_000_000);
        c.sample(active, 3_000_000, 4_000_000, 12_000_000);
        c.sample(active, 15_000_000, 14_000_000, 16_000_000);
        c.sample(active, 18_000_000, 21_000_000, 20_000_000);
        c.boundary();
        c.sample(active, 22_000_000, 23_000_000, 24_000_000);
        assert_eq!(c.times[0][0].values, [2000]);
        assert_eq!(c.times[0][1].values, [10000, 4000, 4000]);
        assert_eq!(c.times[0][2].values, [9000]);
        assert_eq!(c.times[0][3].values, [1000]);
        assert_eq!(c.times[0][4].values, [8000, 2000]);
    }
    #[test]
    fn x520_motion_nearest_rank_on_bounded_tail() {
        let mut times = Times::default();
        assert_eq!(times.summary(true), None);
        times.push(999_999_000);
        for n in 1..=LIMIT {
            times.push(n as u64 * 1000);
        }
        assert_eq!(
            times.summary(false).unwrap(),
            "n=4096 total=4097 sum_us=8390656 us p50=2048 p95=3892 p99=4056 max=4096"
        );
        let mut panel = Times::default();
        panel.push(11_111_111);
        panel.push(22_222_222);
        assert!(panel.summary(true).unwrap().ends_with(" fps_x100=6000"));
        let mut missing = Times::default();
        missing.push(0);
        assert!(!missing.summary(true).unwrap().contains("fps"));
    }
}
