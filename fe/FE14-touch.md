# FE 14 finger input on SM-X520

**Experimental, unbooted on SM-X520.** FE 11 recorded no first finger contact or first frame after reopening `sec_touchscreen`. The S Pen worked. FE 13's handoff says FE 12 restored finger input, but the latest tablet report says touch fails again. We need the firmware build, the exact FE version and the new counter lines to tell whether this is controller sleep, missing events or a delivery fault.

## What changed

- On the FE profile, a temporary virtual multitouch device can no longer occupy the native reader while Android exits. The reader waits for `sec_touchscreen` with both MT position axes. The existing watcher handles a late node. The separate S Pen, keyboard, mouse and recovery key paths remain in place.
- `fe_session.rs` holds the digitizer across Android shutdown. In `bridge.rs`, the early input reader opens before the relay releases that hold. If the driver needs a fresh open to resume, overlapping descriptors can mask that transition. FE 14 waits for the guest ready signal, then tries one close followed by an open of the original silent reader. It skips that cycle on evidence of finger activity, dropped frames, live or unreadable slots, a queued event, an earlier reconnect or an unavailable session watch. A later manual Side wake still supports FE 13's fallback. Neither path writes display or digitizer settings to recover input. A successful reopen alone cannot confirm touch.
- A protocol B contact uses the rotated absolute pointer. Two contacts release a drag and scroll using the change in their midpoint, with the same rotation and guest trackpad gain. Both fingers must lift before the next click. A new pair starts with a new midpoint. The first finger can still press before the second lands, so test over a blank part of a document.
- A full HID queue previously consumed the button transition even when it dropped a press. The next motion with that button held can now carry the missing transition. A dropped tap without another matching report can still be lost.
- The two read-only `xnuhost` commands exit before normal session setup. `--fe-touch-sample` reads a separate evdev queue for up to four seconds. `--fe-touch-state` takes one snapshot. Neither grabs devices, changes power controls or stores raw events.

## How to test

1. Save work, verify finger input and both volume keys in Android, and keep a pen or USB mouse available. Record the firmware build. During a manually confirmed switch, slide a bare finger across the background when prompted. Lift before Android stops. A missed sampling window makes the baseline inconclusive.
2. Before using the pen, tap a safe target in each quadrant. Drag a Finder window and lift. Verify the window stops. Place two fingers on a scrollable document, move together, then lift. Check direction, amount and unintended clicks. Test the pen and external mouse separately. Return promptly if touch is silent or unreliable.
3. Hold both volume keys together for three seconds. If frozen, hold Side and Volume Down for at least seven seconds to restart. Verify Android finger taps, dragging and scrolling again. Stop further testing if Android touch fails. Save the private report before any new switch.

## How to read the report

| Evidence | Interpretation |
| --- | --- |
| `FE touch before`, `open`, `ready`, `resume`, `summary`, `after` | Compare the node number, a unique Samsung `tsp*/input/name` match's numeric `enabled` value, the input parent runtime PM state and the live slot count. `?`, `unknown` or `-1` indicate missing or ambiguous evidence. A transition to suspended or a changed `tsp` value with silent evdev supports a sleep hypothesis. The values alone cannot confirm it. The `after` snapshot is taken when generating the report. |
| `FE touch android` and the counts at `ready`, `resume` and `summary` | Compare raw SYN reports, BTN_TOUCH presses, nonnegative tracking IDs, position changes and dropped frames. The host counts are cumulative across reopens. A positive Android baseline followed by zero native contacts during deliberate gestures places the failure before pointer rotation. A missing summary indicates incomplete evidence. |
| `recovered`, `misses` | Slot queries with active contacts versus empty or unavailable snapshots after drops or motion without a tracking edge. Idle state never synthesizes a click. |
| `sent`, `rejected`, `wheel` | Panel socket writes accepted, writes refused and accepted wheel frames. These counts establish host delivery only. |
| `FE touch HID` | The first pressed absolute pointer for each outcome reports a missing service, a rejected enqueue or a ready queue that accepted the report. Compare `us` with the first host frame. The pen shares this transport. Only a matching time attributes this record to that frame. Visible response still needs a tablet test. |

## Host regressions

These filters passed on Linux with Rust 1.101.0 and local Unix socket access. They cover evdev fixtures, a one-shot ready notification, the hotplug and Side paths, rotation, drag, scroll, pen and the macOS HID queue. They do not measure display performance or exercise Samsung hardware.

```sh
cargo test --locked --manifest-path runtime/Cargo.toml -p xnuhost --lib -- \
    ikernel_host::touch ikernel_host::pen_link ikernel_host::hid pen::tests x520 --test-threads=1
cargo test --locked --manifest-path runtime/ikernel/Cargo.toml --bin ikernel -- \
    macos_scroll macos_trackpad pointer::tests hid_ --test-threads=1
```

## Upstream review

[OneOS Android](https://github.com/fahadalijaved/OneOS/blob/9c8fb943bc66fb1c1ef8a6d5259b36e3eb9dec09/switcher/assets/guest_start.sh#L3862-L3896) checks the lifetime of its input reader. [OneOS Linux](https://github.com/crisazas/OneOS/blob/b7d466449c9e3e6f40124d1541b2a5a5888d6b57/linux/common/guest_start.sh#L350-L362) writes a Samsung power setting after display shutdown. The [S25 observation](https://github.com/crisazas/OneOS/blob/b7d466449c9e3e6f40124d1541b2a5a5888d6b57/devices/s25/HARDWARE.md) requires independent confirmation on this tablet. FE 14 retains passive input throughout.

The [x400 reader](https://github.com/crisazas/OneOS/blob/b7d466449c9e3e6f40124d1541b2a5a5888d6b57/linux/display/inputd.c) uses tablet rotation and separate pen handling. Its [Wayland pointer path](https://github.com/crisazas/OneOS/blob/b7d466449c9e3e6f40124d1541b2a5a5888d6b57/linux/display/wlhost.c#L1284-L1339) releases the button before midpoint scrolling. [OneiOS](https://github.com/akshaynexus/OneiOS/blob/417dc6c2b027c3000e401b538b75a22753a587f5/runtime/xnuhost/src/ikernel_host/touch.rs#L491-L507) sends IDTP for relative trackpad gestures or IDPT for a direct pointer. FE keeps IDPT and uses iKernel's existing IDCR wheel input. The [A56](https://github.com/akshaynexus/OneiOS/blob/417dc6c2b027c3000e401b538b75a22753a587f5/docs/a56.md#touch-on-the-a56-audit-of-2026-11-21-ported-2026-11-24) hosted iOS event-layout issue and device numbering do not identify the SM-X520's controller or Mac HID problem.
