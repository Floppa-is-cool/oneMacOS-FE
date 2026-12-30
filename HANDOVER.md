# OneMacOS-FE handover for the next Codex session

**Fix macOS app crashes and launches that never produce a usable window.** The owner now confirms that **finger touch and S Pen work** on the Galaxy Tab S10 FE Wi-Fi (SM-X520, gts10fewifi). Preserve the current input behavior. Recheck it after changes. The owner did not identify the exact build in this latest update.

## Start here

Use [FE 7](https://github.com/Floppa-is-cool/oneMacOS-FE/releases/tag/v0.1.125-fe7) as the comparison build for macOS 27.2.1 (26B131). The tagged source is `91f3d07` and the runtime manifest points to `e7d0391`. Read [the crash report](fe/REPORT.md), [disk discovery tests](fe/DISK-DISCOVERY.md), [build instructions](fe/BUILD.md) and [tablet recovery guide](fe/HARDWARE.md). Earlier release reports describe what was known at release time.

| Evidence | What remains open |
| --- | --- |
| The owner previously saw a working lock screen, pointer, Dock and smooth icon bounces. Apps failed to show windows. The wallpaper and menu bar were black. Mouse and keyboard worked. | Identify the first failed app launch. Check the wallpaper and menu bar separately on the current build. |
| FE 5 recorded repeated `filecoordinationd` signal 11 faults at `0x18482c260`. The stack points to a null disk description in `NSFileAccessArbiter`. | FE 7 restored the missing block storage parent and corrected APFS volume identity. Check whether the same fault recurs. |
| FE 5 recorded repeated `ControlCenter` signal 5 traps at `0x197ccdf4c` in ChronoServices. WallpaperAgent started repeatedly. | The trap's precise cause and WallpaperAgent's exit reason are unknown. Neither establishes why a clicked app failed. |
| FE 7 passed 17 focused iKernel, 22 firmware preparation and 12 symbol lookup tests. | Four broader tests were blocked by host memory-copy syscalls returning ENOSYS. No current app-specific crash stack has been supplied. |

## Investigation order

1. **Save the existing session report before another switch.** In One UI use **Read session logs → Copy report**. Confirm the runtime and app version. Review application starts, exits, fault locations, selected frames, shared cache symbols, storage services and memory pressure. Redact personal details. See [Stage.java](fe/android/Stage.java) for the filtered sections. A missing line in a truncated report is inconclusive.
2. **Follow one app by PID and timestamp.** Use Calculator or TextEdit. Trace the Dock request through LaunchServices, RunningBoard, xpcproxy and the target executable. If the target never starts, investigate launch and dependency errors. If it exits, decode its status, signal and first stack using the matching cache. If it stays alive, check for blocked service calls and WindowServer window creation and presentation. Distinguish process exits during return to One UI from failures during use.
3. **Test each lead against the same evidence.** If Terminal opens, check `diskutil info /` and `diskutil info /System/Volumes/Data` for disk1s1 and disk1s2. Look for recurring disk faults, chronod failures, desktop service restarts and actual memory kills. The owner reported iDroid opened apps on this tablet with lag. Compare the failing path with pinned iDroid `1a7bdada` in `external/ikernel-oneios`.
4. **Reproduce the earliest demonstrated failure in a focused test, then fix it.** Start in [proc.rs](runtime/ikernel/src/proc.rs) for launch and exit handling, [iokit.rs](runtime/ikernel/src/iokit.rs) and [bsd_fs.rs](runtime/ikernel/src/bsd_fs.rs) for disk discovery, or [macos.rs](tools/oneios-tool/crates/oneios-fwprep/src/macos.rs) for launchd job preparation. Run the existing [regression commands](fe/DISK-DISCOVERY.md#host-runs) and packaging checks. Record failing and passing cases separately from tablet results.

## Verification and safety

- A successful launch means a visible, responsive app window. Try a calculation in Calculator and typing in TextEdit, then quit and reopen both. Record the menu bar, wallpaper, finger and S Pen results separately. Confirm Android touch still works after return. Host exit code zero alone cannot prove these results.
- Keep the app-only workflow, the prepared guest and the 60 GB fresh setup threshold. Use the existing off-screen GPU check and full preflight before any user-confirmed switch. No ADB, automatic takeover, flashing or stock driver replacement. Keep native ARM64 iKernel, Samsung Vulkan, Metal2Vulkan/Reims and the existing PR #3006 optimization.
- Preserve passive digitizer handling, pointer rotation, thermal limits, watchdog and safe return. FE 5 once left Android touch unavailable until a restart. Hold both volume keys for three seconds to return. If frozen, hold Side and Volume Down for at least seven seconds to restart.
- For a new test build, retain verified in-place upgrades and publish matching source, signed APK, runtime, SHA-256 checksums and test notes to this fork. Keep Apple images, private keys and raw session logs out of GitHub. Leave the FE 7 release intact.
