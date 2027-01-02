# FE19 direct scanout pacing

**Host checked, unbooted on the SM-X520.** The FE15 report ended at 9,172 successful GPU
presents with zero failed presents and zero software publications. Its 2.30 s gap overlapped
desktop shutdown. That excerpt cannot establish the active frame rate or how often KMS was busy.

## Busy flips

After a nonblocking KMS commit returned `EBUSY`, FE18 checked the previous commit's fence
before entering `poll`. A fence that completed just before that check incurred an 8 ms timer.
One completing just after it allowed an immediate retry. A 90 Hz interval is about 11.11 ms.

The [receiver](../runtime/xnuhost/src/ikernel_host/scanout_link.rs) now takes either wake
through the same poll. It checks the current fence's successful `sync_file` status once
on readiness and retries the newest pending frame once. Unrelated socket wakes skip the
status query. A failed poll event or unsuccessful status ends the scanout link through
its existing teardown path. If KMS stays busy after consuming that wake, or has no
out-fence, the existing 8 ms deadline applies across replacement frames.

The retry retains the pending acquire fence. A superseded frame returns with its own
acquire fence. The replacing commit's fence protects the prior Exynos buffer. The protocol,
Samsung Vulkan driver, Reims, native 2304 × 1440 desktop, 90° scanout turn, 270° digitizer
mapping, clock policy and thermal controls are unchanged.

## Reading the next tablet run

Use the [same movement windows](FE16-display.md) on FE18 and FE19 at 90 Hz and comparable
temperature. Repeat continuous scrolling and Finder window dragging separately. Compare
`FE motion` drag and scroll commit rates, sample counts, p50, p95 and p99 for `swap`, `kms`
and `swap-to-kms`. Keep GPU run time, CPU, RAM and temperatures alongside the active windows.
Exercise lock, wake and Android return separately. Check touch and pen corners after wake.

FE19 also records a monotonic timestamp when each accepted `FRAME` enters the receiver's
mailbox. That timestamp follows the frame through retries. Only committed frames during
sustained finger movement contribute. A valid guest timestamp is required for `swap-to-rx`.

| FE motion field | Elapsed time in microseconds |
| --- | --- |
| `swap-to-rx` | Guest SwapEnd through GPU host submission, queueing and delivery to the scanout receiver |
| `rx-to-kms` | Receipt through the successful KMS commit call, including any busy retries for that frame |

These intervals end before physical scanout and can overlap GPU execution. Use
`WindowServer` completion measurements separately. Percentiles from separate distributions
cannot be added. If the private log contains `scanout out-fence failed during busy flip`,
record the failure and check whether scanout reconnected.

## Host checks

The following selection passed 73 tests with local Unix test sockets enabled. It covers
one-shot pre-signaled retries, repeated busy backoff, error and stale events, mailbox
replacement, release fences, blank and wake, timing samples, native geometry and input.
These fixtures simulate the backend. No physical performance improvement has been measured.

```sh
cargo fmt --all --check --manifest-path runtime/Cargo.toml
cargo test --locked --manifest-path runtime/Cargo.toml -p xnuhost --lib -- \
  ikernel_host::scanout_link display::scanout_kms_tests fence_completed sync_file \
  ikernel_host::fe_motion ikernel_host::run::tests::guest_display_plan x520 pitch --test-threads=1
```
