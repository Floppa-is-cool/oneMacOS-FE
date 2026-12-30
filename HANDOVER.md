# OneMacOS-FE handover for the next Codex session

**Fix macOS app crashes and launches that never produce a usable window.** The owner confirms that **finger touch and S Pen work** on the Galaxy Tab S10 FE Wi-Fi (SM-X520, gts10fewifi). Preserve that behavior. The latest report identifies runtime FE 7 and confirms both input paths delivered frames. The owner also confirmed the missing menu bar.

## Start here

Use [FE 7](https://github.com/Floppa-is-cool/oneMacOS-FE/releases/tag/v0.1.125-fe7) as the comparison build for macOS 27.2.1 (26B131). The tagged source is `91f3d07` and the runtime manifest points to `e7d0391`. Read [the crash report](fe/REPORT.md), [disk discovery tests](fe/DISK-DISCOVERY.md), [build instructions](fe/BUILD.md) and [tablet recovery guide](fe/HARDWARE.md). Earlier release reports describe what was known at release time.

| Evidence | What remains open |
| --- | --- |
| FE 7 entered Calculator three times. PIDs 250, 253 and 255 exited with code 1 after 134, 106 and 107 ms. System Settings and Terminal entered without a matching exit in the excerpt. | Test the macOS persona correction in the next signed build. Check Calculator first. If it still exits, inspect **Nonzero exit callers** and the matching symbols. Check window creation separately for surviving apps. |
| FE 7 shows filecoordinationd starting. The filtered log shows no recurrence of the FE 5 null disk description fault. | A truncated report cannot rule out a later fault. |
| ControlCenter and chronod trap at `0x197ccdf4c`. WallpaperAgent repeatedly exits with code 1. Its restarts filled the desktop start sample. | Check **Menu bar services** for MenuBarAgent and SystemUIServer. No causal link between the ChronoServices trap and Calculator has been established. |
| The host test reproduced an unwanted mobile persona for the desktop user. The source now preserves the actual macOS spawn identity. | The [FE 8 test APK](fe/FE8.md) is built and signed but unbooted. See [the report](fe/REPORT.md) for test coverage. Keep the existing guest. |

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
