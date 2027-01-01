# FE16 native display and interaction timing

## What the counters measure

The session still requests the SM-X520 native 2304 × 1440 landscape desktop at 90 Hz, uses the Samsung Vulkan driver through Reims and Metal2Vulkan, and sends dma-bufs to direct DRM/KMS. At 90 Hz the interval budget is about 11.11 ms. Count actual KMS commits separately. Even a successful commit precedes physical scanout.

FE15 reported 220 rejected touch frames before the first recorded delivery and 220 at shutdown. It also recorded 4,347 sends and the user confirmed touch worked. The FE16 reader keeps the same open queue and consumes the splash contacts through lift. This avoids sending a stale press to the desktop and counts these reports separately as `FE touch startup reports`. The active reader and the existing silent-reader fallback keep their FE15 behavior. No gesture or controller power writes were added.

The direct scanout receiver could wait indefinitely after a busy commit with no pending fence. A replacement packet arriving before the 8 ms timeout restarted it. The timeout now counts down from the first wait. Mailbox replacement still returns the skipped buffer with its own acquire fence. An outstanding release fence still controls the retry. This fixes a scheduling edge case. The FE15 excerpt did not establish how often it happened.

## Reading the report

At connection close, after releasing display buffers, `FE motion` lines summarize committed frames for each kind of sustained finger movement. The recorder needs consecutive accepted absolute pointer or wheel reports within 120 ms. It starts another burst at a release, a rejected report, a change between drag and scroll, or a gap. Both commits of each interval must belong to one burst. Long frame intervals can still count during continuous movement. A simultaneous input update after a commit can conservatively exclude a sample. A short tap, inertial scrolling after lift, pen, keyboard, mouse, idle periods and shutdown are outside this metric. Missing lines mean insufficient evidence, including if the connection did not shut down cleanly.

| Record | Interpretation |
| --- | --- |
| `drag kms`, `scroll kms` | KMS commit intervals. Divide `fps_x100` by 100 for mean active commit rate. It equals the retained interval count times one million divided by `sum_us` before rounding. |
| `swap` | Guest SwapEnd spacing for those frames that reached KMS with both timestamps present. A superseded swap is excluded. |
| `swap-to-kms` | Elapsed time from the supplied guest SwapEnd to successful KMS commit. This includes scheduling and queue delays. It cannot isolate GPU execution. |
| `WindowServer` | Completion count and GPU run time in a separate window. The placement percentiles measure time after GPU completion. Keep the end timestamp and window duration when comparing with the load samples. |
| `GPU presents`, `IDFB` | Cumulative attempts, successes, failures and software publications. Distinguish failures from a long interval between requests. |
| `FE load` | Existing control snapshots on SM-X520, at most once per five seconds. `us` uses the host monotonic clock. CPU busy is system-wide in thousandths across sampled cores. Used MiB comes from MemTotal minus MemAvailable. Temperatures are tenths of a degree Celsius. Missing readings use -1. Input is a label at sample time. CPU covers the previous sampled interval. |
| `FE launch` | See [scheduling](FE16-performance.md) for executable setup and thread CPU times. |

For the first three rows `n` counts retained observations, `total` counts all observations and p50, p95, p99 and max are microseconds. The recorder keeps the last 4,096 observations per stream and calculates nearest ranks only on close. It never writes finger positions or identifiers to the timing log. The ordinary timing tail can include logout. Do not mix it with the movement sample.

## Comparing with FE15

Use the [matched tablet procedure](FE16.md). FE15 did not tag motion. An external high-speed recording of both runs under identical conditions is useful for elapsed launch time and visible updates. With a full private host log and independently recorded monotonic start and stop times, `the scanout: KMS us T +a,b,c` gives successive commits at T, T+a, T+a+b and T+a+b+c microseconds. Keep intervals only if both endpoints are inside a known continuous interaction. Never join separate traces across missing data. Compare like measurements. Without a marked FE15 window its mixed tail cannot provide a reliable active FPS baseline.
