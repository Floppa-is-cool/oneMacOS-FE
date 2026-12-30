# OneMacOS-FE 7 | Tablet-only test and rollback
> **FE 8 Test** installs alongside FE 7 and shares its runtime directory. Follow [the separate install and rollback steps](FE8.md) for the trial.

**The owner booted FE 7 and reported missing app windows and a missing menu bar.** On FE 5 a return to One UI left finger touch unavailable until a restart. Avoid FE 5 takeover. If affected, use the S Pen or keyboard to save work and restart normally. Confirm finger touch in One UI before continuing. An earlier build displayed a scrambled desktop after a normal startup screen. No PC or ADB is required. Stop at any refusal, GPU fault, unexpected heat, artifact or failed return. Have a backup. Keep the hardware buttons accessible. Save all open work before switching.

## 1. Install

Use only the Wi-Fi SM-X520 (gts10fewifi), stock One UI and Samsung GPU driver, existing temporary root with su, and a root manager providing BusyBox and resetprop at the upstream locations. The APK does not grant root. Leave other OneOS or OneiOS sessions closed. The app requires a fresh /data/local/tmp/oneios directory or a verified FE 2, FE 3, FE 4, FE 5, FE 6 or FE 7 stage it owns. It refuses to overwrite an older CLI or unrelated installation.

**Updating FE 2 through FE 6** — Return to Android and let any preparation finish. Install the new APK over the current app, then tap **Set up and check GPU** again. The app verifies the old runtime and stages the new one without deleting the macOS root or scratch downloads. Do not select **Remove FE runtime and guest** to update. If setup finds your prepared guest, skip downloading and run full preflight. Before another switch, tap **Read session logs** and save **Copy report** to keep display details from the previous session.

Download OneMacOS-FE-7.apk from the GitHub prerelease. Verify its SHA-256 against SHA256SUMS with a trusted Android file hashing tool. Install the APK and open OneMacOS-FE. The ARM64 runtime is inside. No separate runtime import or image download is needed. Check both volume keys, the Side key, Wi-Fi, sound and touch in Android. Record the Android build. Connect USB input devices if available.

## Inspect an existing FE 5 crash without another boot

After updating and running **Set up and check GPU**, stay in One UI. Tap **Read session logs** and **Copy report**. Save the sections from **Application starts** through **First input events**. The app reads the first and last 16 MiB of the existing host log, separates launches from desktop restarts, and uses the installed guest cache to look up up to 64 fault and caller addresses locally. Include **Storage and desktop services**, **Selected fault frames** and **Shared cache symbols**. A new switch can replace this evidence. No guest download is needed for an intact installation. A missing log or cache can leave the result empty. Stripped symbols may show only the nearest export. Review and redact personal details before sharing.

## 2. Graphics test with Android active

Tap **Set up and check GPU** and grant temporary root for this app. Keep the app open. The signed assets are streamed to the pinned OneiOS helper. Each runtime file is checked before installation. If interrupted before staging finishes, reopen and repeat setup. Use **Copy report** to keep evidence. Redact personal data from logs before sharing.

Require all of the following evidence.

- Hardware Metal preflight reports Vulkan on Xclipse 540. The script requires the upstream `gpu-host: hardware Metal ready` marker internally.
- The Vulkan line identifies the integrated GPU, proprietary driver ID, API 1.3 or better, and a plausible hardware-buffer stride. Require `RGBA quadrants 36/36 and SYNC_FD OK`.
- Check SGPU or amdgpu and Exynos DRM nodes, DSI at 2304×1440 or 1440×2304 at 90 Hz, `Exynos PRIME import OK`, `FE Vulkan probe OK` and final `FE PREFLIGHT OK`.
- Android must remain interactive with no reset, artifact, unexpected thermal rise or new GPU fault. Check recent kernel and system logs. Repeat once from a cool state.

This checks Vulkan pixel output and buffer import. It cannot certify a Metal application, modifier support for the actual guest buffer, KMS scanout or touch orientation. No override is appropriate for a failed probe. Investigate the exact failure on the stock driver first.

## 3. Prepare the guest on the tablet

Only after a clean graphics check, tap **Download and prepare macOS**. Keep the tablet cool, awake and connected to reliable Wi-Fi, with at least **60 GB** available on /data when preparation starts. This means 60,000,000,000 bytes (58,593,750 KiB) after staging the runtime. Extra space is recommended because peak usage on the tablet remains unmeasured. The app keeps the screen awake while visible. Preparation may stop if Android kills the app. Retry setup after interruption. A prepared root skips the download step on reopening.

The OneiOS root helper runs prepare-macos. It selects four members totaling about 13.7 GB from Apple's UniversalMac 27.2.1 (26B131) restore IPSW, installs MacBookAir10,1 via fwprep, copies the macOS guest bundle, audio HAL and helpers, and validates the root. Do not share the downloaded system files. If preparation fails, save the report. Leave the stock driver and config intact.

Tap **Run full preflight**. Require the exact FE profile, takeover=untested, successful DRM and hardware Metal checks, iKernel macOS root ready and PREFLIGHT OK. The check verifies the volume keys, root tools, CPU policies and battery. The session gate requires a battery below 42 °C and at least 30% charge unless charging or full. Never force a failed check.

## 4. Manually request takeover

Review the report, back up your work and verify the recovery keys again. Tap **Switch to macOS**, read the warning, tap the finger test with a bare finger, check the acknowledgment and tap **Start takeover**. Canceling leaves One UI active. If the test fails, cancel. An S Pen or mouse cannot satisfy this check. OneiOS repeats the checks, starts the detached switch and stops Android services. The Android controller will close. A switch request alone proves no boot.

For a first trial, return as soon as the desktop appears. On a black screen, hang or corruption, initiate return immediately. **Hold Volume Up and Volume Down together for 3 seconds.** If the tablet remains frozen, hold the Samsung Side key and Volume Down together for at least 7 seconds until it restarts. Unsaved data may be lost. Upstream monitoring also handles process exit and missing readiness (default 600 s). Do not rely solely on the watchdog.

After One UI recovers, check finger touch before relying on the return log. If it fails, stop testing and restart normally with the pen or keyboard. Once touch is working, restore temporary root if needed. Reopen the app and tap **Read session logs**. Inspect the tail of the switch, xnuhost and return logs. Look for desktop 2304x1440@249, turn 0 for landscape or 270 for portrait scanout, hardware Metal and first flip committed. The @249 value is estimated pixels per inch. At the end, look for **Guest display at startup**. Save **Copy report** privately.

Check for `framebuffers as wide as their pitch` and the first `imported buffer` line. For example, a linear AB24 frame with a 5888-byte stride should register a width of 1472 with `src 1440x2304` on a portrait panel. An unpadded frame needs no separate source width. These are examples. If the lines persist, return immediately and save these entries, including the modifier and first flip, before testing again. The app reads startup details from the first 4 MiB and input, app starts and faults from bounded sections of the log. Missing entries leave the diagnosis open.

### FE 7 input and desktop test

Keep your existing RAM Plus setting and have a working mouse or keyboard available. Check the lock screen first. With the keyboard below the tablet, compare pen hover to the tip near all four corners. Move the pen well away before testing finger input to avoid palm rejection. Verify the input log says "passive digitizers", touch rotation 90 for scanout 270, and both a first contact and a sent touch frame. After login check the wallpaper, menu bar and Dock separately. If the desktop is usable, hover over a Dock icon with the S Pen, tap once with a finger and compare the position with the mouse. Try Calculator or TextEdit and check whether an actual window appears. Avoid repeated clicks if an icon only bounces. Return promptly on failures.

If Terminal opens, run `diskutil info /` and `diskutil info /System/Volumes/Data`. Check for disk1s1 and disk1s2 respectively. Record errors verbatim. Return to One UI and check whether filecoordinationd still faults at 0x18482c260 or ControlCenter traps at 0x197ccdf4c. Treat each outcome separately. A short log without a fault cannot prove recovery.

Use **Read session logs** once. Check **Guest display at startup** for `RB_DISABLE_GPU=0` on the full stock path or `1` on the conservative path. Review **Input and memory policy**, **Desktop starts**, **Application starts**, **App exits and faults**, **Shared cache symbols**, **Guest faults and memory pressure** and **First input events**. Include those sections and your observations when reporting an issue. Redact personal details. A launch record confirms process creation only. A window that accepts input is the app test.

## 5. Subsequent sessions only after a clean return

Record pass, fail or blocked for each row with firmware, time, logs and symptoms. Use the same APK and runtime hashes. Repeat the two preflights before every trial.

| Area | Evidence required on the SM-X520 |
| --- | --- |
| Display and Metal | Inspect a known color chart, gradients, text and overlapping moving windows. Check channels, edges, stride, orientation, HiDPI, cursor and stale frames. Verify SGPU work, Exynos DSI active mode and actual page-flip cadence. Record fourcc, modifier, pitch, import and fences for guest buffers. Inspect read-only DRM state where available. Investigate skipped or dropped frames, EBUSY, sync errors and resets. |
| Touch and HID | Check direct taps and drags at the center and corners. Test pen hover, tip click, drag, release and barrel plus tip for secondary click. Test USB and paired Bluetooth keyboard modifiers, text, mouse buttons, wheel, disconnect and reconnect. Verify the return chord is never forwarded. |
| Wi-Fi, Bluetooth and BLE | Confirm Android's existing association, guest DNS and HTTPS, recovery after network loss, known paired HID, BLE discovery and a benign read from an owned peripheral. Record each separately. Android connectivity alone proves no guest Bluetooth service. |
| Audio | At low volume, use a test signal to check left/right speakers, volume, mute, sustained playback, synchronization and restoration of Android routing. |
| Battery and thermal | Compare level, charging, temperatures and thermal logs against Android baselines. Stop early if rising abnormally. Do not heat the tablet to exercise safeguards. Upstream battery caps start at 50 and 52 °C. At 55 °C the 60% cap latches and requests return. |
| Playback | After correctness passes, repeat the same 1080p 30 fps Safari video in a cool session. Record codec, duration, decoded and dropped frames, presentation cadence and temperatures. The FE+ result is a comparison point only. |
| Recovery | Verify the return chord and watchdog logs. Verify display, touch, audio, network, CPU limits, thermal readings and ordinary sleep/wake back in One UI. Preserve logs on any failure. |

## Rollback

Return to One UI first. If uncertain about lingering mounts or an incomplete return, restart normally. Restore temporary root, check Android services and back up any guest data you need. **Remove FE runtime and guest** requires confirmation and permanently deletes this app's verified stage, guest files and logs. It refuses an open session or mounted stage. Cancel if you want to keep those files.

Revoke the app's temporary root grant and uninstall OneMacOS-FE in Android Settings. Uninstalling alone leaves root-owned files in place. If setup is incomplete, retry it first. If integrity checks fail or the directory belongs to another installation, do not delete it blindly. No stock partition, GPU driver or boot image needs restoration.
