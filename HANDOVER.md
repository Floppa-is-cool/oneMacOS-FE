# OneMacOS-FE handover

## FE19 trial

The [FE19 guide](fe/FE19.md) covers the signed SM-X520 update from FE18. Check the per-process shared batch milestone, both sides of the scanout receiver and managed Wi-Fi recovery after an outage. Preserve the FE18 display and input rotation. The build remains unbooted. The same 11 wider guest networking tests failed on this host with both FE18 and FE19.

## FE16 trial

The [FE15 physical result and FE16 procedure](fe/FE16.md) cover the SM-X520 running Android 17 X520XXUBDZJA. The user confirmed finger touch. Preserve the retained touchscreen queue. FE16 targets smaller GPU and scheduling costs and more selective reclamation. Compare active drag and scroll separately and verify controller initialization, BLE, Classic, sustained internet access, public catalog pages and safe return. FE16 has not booted on this tablet. Earlier entries describe their status at handoff.

## FE15 trial

The [FE14 result and FE15 procedure](fe/FE15.md) cover Android 17 X520XXUBDZJA. The first open and both reopens were silent after an active Android sample. Compare the retained panel queue with live slots and IRQ activity. The Mac Bluetooth daemon started without a recorded transport open. Confirm H4 discovery and HCI on the tablet. Test public App Store pages independently of Safari. FE15 updates FE14 in place and retains FE7 rollback. It is unbooted.

## FE14 trial

The last report described a Wi-Fi drop, no Bluetooth and no finger input. FE13 is the assumed version. Use the [FE14 tablet checklist](fe/FE14.md) to compare a transient carrier reading with a real loss, follow Bluetooth from the Mac daemon to HCI events and locate missing touches between evdev and the Mac queue. Keep prior reports until the comparison is complete.

The [source and build instructions](fe/FE14-build.md) recover FE13 from the ordered patches on FE10. FE14 retains the earlier guest, stock Samsung Vulkan, Reims and recovery scripts. No SM-X520 boot, radio test or frame-rate measurement has taken place on FE14. The older reports below describe earlier builds.

## FE 11 development

Start with the [changes, build inputs and test plan](fe/FE11.md). The candidate is based on the FE 10 tag. The observations below describe the last tablet run. No SM-X520 boot has verified the changes yet.

## FE 10 tablet result

[Read the FE 10 investigation](fe/FE10-RESEARCH.md) for the shared Wi-Fi and touch helper, Samsung touchscreen power, WPA3 selection, Xclipse performance and Bluetooth startup.

**On the SM-X520, macOS had no internet, Bluetooth pairing was unavailable, finger touch failed and the desktop lagged.** The S Pen worked. One UI returned in place with SELinux enforcing. Physical finger input in Android after this run remains unconfirmed.

Use the [FE 10 source](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/v0.1.125-fe10) to reproduce this run. The [prerelease](https://github.com/Floppa-is-cool/oneMacOS-FE/releases/tag/v0.1.125-fe10) points to `f34abe3`. The app reported version code 10 and runtime `0.1.125-fe10` built from `01af3901c7ce`. The FE 10 source has been merged into `main`. Use the release tag for an exact comparison. The evidence below summarizes a filtered session report. Missing lines can reflect filtering.

### What changed and where to look next

**1. Wi-Fi — find where the connection stops.** FE 10 added a one-session join request and backported OneiOS routing, DNS readiness and scan changes. The tablet found three to five networks. The only reported network publication was `primary=none nameservers=0`. That state is expected at startup after One UI disconnects. The report shows no join result, association, DHCP lease or usable primary route. The choice between **Join and start** and **Start offline** is unknown.

- Trace the request from [Stage.java](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/v0.1.125-fe10/fe/android/Stage.java#L221) through the [one-time helper](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/v0.1.125-fe10/tools/oneios-tool/crates/oneios-fwprep/src/fe_session.rs) to [take_fe_join](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/v0.1.125-fe10/runtime/xnuhost/src/ikernel_host/net_uplink.rs#L309). Check that the helper survives framework shutdown and that the socket is reachable in the runtime mount namespace. Connect and peer-check failures can return silently. The [report filter](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/v0.1.125-fe10/fe/android/Stage.java#L286) samples only the first 18 and last 12 matching lines and sorts them.
- Exercise both startup choices with synthetic data. Preserve root peer checks and keep credentials and network identifiers out of reports. Verify association, lease, default route, DNS and HTTPS, then repeat HTTPS after three minutes. The upstream 127-second DHCP workaround in `lease.inc` targets iOS. The bundled Mac DNS helper uses a different source.

**2. Finger touch — check event delivery before rotation.** FE 10 held the digitizer open read-only across takeover and added slot resynchronization. The runtime opened `sec_touchscreen` in passive protocol B mode with 90° pointer rotation. Only the pen reported its first frame. FE 7 recorded both finger contact and a frame sent to the guest. The FE 9 user report put the failure at startup.

Compare the lifetime of the helper and the native reader against FE 7. Check for a nonnegative tracking ID at [first contact](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/v0.1.125-fe10/runtime/xnuhost/src/ikernel_host/touch.rs#L1413), then follow the frame through delivery. Verify a tap and drag before pen use, pen input, and Android finger input after return. Keep both digitizers passive. Avoid exclusive grabs and power writes.

**3. Bluetooth — native pairing remains unavailable.** The report shows the Android AIDL HAL and a listening bridge. It gives no evidence that a guest client connected or the controller became ready. [Mac preparation](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/v0.1.125-fe10/tools/oneios-tool/crates/oneios-fwprep/src/macos.rs#L941) explicitly disables `com.apple.bluetoothd`. The related plugin was disabled because it repeatedly retried the daemon. FE 10 gives control and ACL traffic priority over BLE advertisements. That change only helps an active connection.

Check the Mac guest transport and daemon dependencies before enabling any jobs. Require a guest connection, HCI initialization, discovery, pairing and reconnection without a retry loop.

**4. Performance — measure the gaps between frames.** At 2304×1440 the final three panel samples recorded 9 frames in 1.11 s, 10 in 1.13 s and 9 in 1.06 s. That is **28 frames in 3.30 s, about 8.5 FPS near shutdown**. The session average and sustained scrolling rate are unknown. Those samples reported zero drops and zero release waits. The final cumulative GPU count was 9,618 successful presents out of 9,618 attempts.

[SwapEnd timing](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/v0.1.125-fe10/runtime/ikernel/src/iokit.rs#L5043) measures the interval between incoming swaps. Peak gaps in the three samples were 421.7, 246.4 and 304.1 ms. The largest reported queue and present times across those samples were 0.536 and 14.337 ms. Compare WindowServer submissions, GPU completions and panel commits during the same scrolling gesture. These figures alone cannot isolate a GPU driver fault.

FE 10 reused CPU copy workers and reduced allocations. Direct GPU presentation can skip that path. The Spotlight change disables `mdwrite`. The C++ release queue from iDroid #5574 is absent from this Rust host. The Metal2Vulkan change in #4571 was not applied to Reims. Preserve the stock Samsung Vulkan driver.

### Other results and verification limits

- FE 8 changed the Mac persona and added exit tracing. FE 9 exposed battery and wireless services, reduced repeated audio updates and added direct file lookup. FE 10 reported direct lookup enabled and a battery link at 54%. The menu bar percentage was unverified.
- A short Side press toggled the backlight off and on. **The guest stays unlocked.** Optional One UI biometrics confirm takeover only. Guest Touch ID remains unavailable.
- The report lists MenuBarAgent, SystemUIServer, Finder, Dock, WallpaperAgent and several app launches. No named guest fault appeared in the excerpt. Visible windows, the menu bar and app responsiveness still need separate checks.
- The watcher requested shutdown, xnuhost exited with status 0 and One UI passed all three return checks. Keep the recovery procedure below.
- [FE 10 build and host checks](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/v0.1.125-fe10/fe/FE10.md#build-and-verification) cover 108 host tests, four row worker tests, 52 selected iKernel tests, seven preparation tests and preflight checks. Three additional network tests failed at the host guest-memory copy step with `ENOSYS`. Rerun those on a compatible host.

## Historical FE 7 app launch investigation

Use [FE 7](https://github.com/Floppa-is-cool/oneMacOS-FE/releases/tag/v0.1.125-fe7) as the comparison build for macOS 27.2.1 (26B131). The tagged source is `91f3d07` and the runtime manifest points to `e7d0391`. Read [the crash report](fe/REPORT.md), [disk discovery tests](fe/DISK-DISCOVERY.md), [build instructions](fe/BUILD.md) and [tablet recovery guide](fe/HARDWARE.md). Earlier release reports describe what was known at release time.

| Evidence | What remains open |
| --- | --- |
| The owner previously saw a working lock screen, pointer, Dock and smooth icon bounces. Apps failed to show windows. The wallpaper and menu bar were black. Mouse and keyboard worked. | Identify the first failed app launch. Check the wallpaper and menu bar separately on the current build. |
| FE 5 recorded repeated `filecoordinationd` signal 11 faults at `0x18482c260`. The stack points to a null disk description in `NSFileAccessArbiter`. | FE 7 restored the missing block storage parent and corrected APFS volume identity. Check whether the same fault recurs. |
| FE 5 recorded repeated `ControlCenter` signal 5 traps at `0x197ccdf4c` in ChronoServices. WallpaperAgent started repeatedly. | The trap's precise cause and WallpaperAgent's exit reason are unknown. Neither establishes why a clicked app failed. |
| FE 7 passed 17 focused iKernel, 22 firmware preparation and 12 symbol lookup tests. | Four broader tests were blocked by host memory-copy syscalls returning ENOSYS. No current app-specific crash stack has been supplied. |

### FE 7 investigation order

1. **Save the existing session report before another switch.** In One UI use **Read session logs → Copy report**. Confirm the runtime and app version. Review application starts, exits, fault locations, selected frames, shared cache symbols, storage services and memory pressure. Redact personal details. See [Stage.java](fe/android/Stage.java) for the filtered sections. A missing line in a truncated report is inconclusive.
2. **Follow one app by PID and timestamp.** Use Calculator or TextEdit. Trace the Dock request through LaunchServices, RunningBoard, xpcproxy and the target executable. If the target never starts, investigate launch and dependency errors. If it exits, decode its status, signal and first stack using the matching cache. If it stays alive, check for blocked service calls and WindowServer window creation and presentation. Distinguish process exits during return to One UI from failures during use.
3. **Test each lead against the same evidence.** If Terminal opens, check `diskutil info /` and `diskutil info /System/Volumes/Data` for disk1s1 and disk1s2. Look for recurring disk faults, chronod failures, desktop service restarts and actual memory kills. The owner reported iDroid opened apps on this tablet with lag. Compare the failing path with pinned iDroid `1a7bdada` in `external/ikernel-oneios`.
4. **Reproduce the earliest demonstrated failure in a focused test, then fix it.** Start in [proc.rs](runtime/ikernel/src/proc.rs) for launch and exit handling, [iokit.rs](runtime/ikernel/src/iokit.rs) and [bsd_fs.rs](runtime/ikernel/src/bsd_fs.rs) for disk discovery, or [macos.rs](tools/oneios-tool/crates/oneios-fwprep/src/macos.rs) for launchd job preparation. Run the existing [regression commands](fe/DISK-DISCOVERY.md#host-runs) and packaging checks. Record failing and passing cases separately from tablet results.

## Verification and safety

- A successful launch means a visible, responsive app window. Try a calculation in Calculator and typing in TextEdit, then quit and reopen both. Record the menu bar, wallpaper, finger and S Pen results separately. Confirm Android touch still works after return. Host exit code zero alone cannot prove these results.
- Keep the app-only workflow, the prepared guest and the 60 GB fresh setup threshold. Use the existing off-screen GPU check and full preflight before any user-confirmed switch. No ADB, automatic takeover, flashing or stock driver replacement. Keep native ARM64 iKernel, Samsung Vulkan, Metal2Vulkan/Reims and the existing PR #3006 optimization.
- Preserve passive digitizer handling, pointer rotation, thermal limits, watchdog and safe return. FE 5 once left Android touch unavailable until a restart. Hold both volume keys for three seconds to return. If frozen, hold Side and Volume Down for at least seven seconds to restart.
- For a new test build, retain verified in-place upgrades and publish matching source, signed APK, runtime, SHA-256 checksums and test notes to this fork. Keep Apple images, private keys and raw session logs out of GitHub. Leave the FE 7 release intact.
