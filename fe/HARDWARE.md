# OneMacOS-FE | SM-X520 test and rollback

**Not booted. Begin with Android running. Stop after any refusal, missing evidence, unexpected heat, GPU reset, display corruption or failed return.** The APK only runs the off-screen test. No stage script starts macOS. A takeover stops Android services, can lose unsaved work and may require a forced restart. Have a current backup. Do not test with important apps open.

## 1. Identify and stage the tablet

Use a Linux x86-64 workstation with GNU tar, zstd, coreutils, recent platform-tools and a trusted USB cable. Start in the release directory. Use one authorized tablet with existing temporary root, working `su` for adb shell, the root manager's BusyBox and resetprop, stock Samsung graphics and One UI fully started. No rooting instructions, flash, driver change or persistent service are needed. Check both volume keys, Side key and USB debugging before proceeding. Keep a second terminal connected.

```sh
sha256sum -c SHA256SUMS
adb devices -l
adb shell getprop ro.product.model
adb shell getprop ro.product.device
adb shell getprop ro.soc.model
adb shell getprop ro.build.fingerprint
adb shell dumpsys display > android-display.txt
adb shell dumpsys battery
adb shell dumpsys thermalservice > android-thermal.txt
adb shell "su -c 'getevent -pl'" > android-inputs.txt
adb shell df -k /data
```

Require SM-X520, gts10fewifi and s5e8855 or Exynos 1580. Record the Android build, native 90 Hz mode, battery temperature (tenths of a degree C), actual input devices and thermal status. Allow the tablet to cool. Connect a USB keyboard and mouse for the first desktop test. Pair Bluetooth devices in Android before testing them separately.

```sh
mkdir runtime
tar xpf OneMacOS-FE-runtime-arm64.tar.zst -C runtime
tar xpf OneMacOS-FE-tools-linux-x86_64.tar.zst
sh kit/stage.sh runtime
adb install OneMacOS-FE-preflight.apk
```

Require a new stage. The installer checks the hashes and hardware properties and refuses an existing `/data/local/tmp/oneios` or `oneios-stage-tmp`. Leave prior projects intact. If interrupted, inspect the partial stage before retrying. Do not use the normal OneOS updater or a different runtime with this APK.

## 2. First device test, without takeover

Open OneMacOS-FE in One UI. Review the reported Vulkan version, display modes and input list. Tap **Run hardware checks** and allow temporary root for this check. Use **Copy local report** to save the result privately. Redact device identifiers and personal data before sharing logs. A command-line repeat after staging is available below. The APK additionally pins the switch and file list.

```sh
adb shell "su -c 'sh /data/local/tmp/oneios/oneios_switch.sh --fe-preflight'" > fe-preflight.txt
cat fe-preflight.txt
```

Require a zero exit and **all** of the following evidence.

- Hardware Metal preflight reports Vulkan on Xclipse 540. The script requires the upstream `gpu-host: hardware Metal ready` marker internally.
- The Vulkan line identifies the integrated GPU, proprietary driver ID, API 1.3 or better, and a plausible hardware-buffer stride. Require `RGBA quadrants 36/36 and SYNC_FD OK`.
- Check SGPU or amdgpu and Exynos DRM nodes, DSI at 2304×1440 or 1440×2304 at 90 Hz, `Exynos PRIME import OK`, `FE Vulkan probe OK` and final `FE PREFLIGHT OK`.
- Android must remain interactive with no reset, artifact, unexpected thermal rise or new GPU fault. Check recent kernel and system logs. Repeat once from a cool state.

This checks Vulkan pixel output and buffer import. It cannot certify a Metal application, modifier support for the actual guest buffer, KMS scanout or touch orientation. No override is appropriate for a failed probe. Investigate the exact failure on the stock driver first.

## 3. Prepare the guest while Android is active

Proceed only after step 2 passes. Keep at least 65,000,000 KiB free on /data plus headroom. Connect to Wi-Fi. The staged OneiOS tool reads four members of Apple's UniversalMac 27.2.1 (26B131) restore IPSW, installs MacBookAir10,1 via fwprep, overlays the bundled guest components and runs the native root check. Keep Apple's files private. A clean preparation can take a long time.

```sh
adb shell "su -c 'sh /data/local/tmp/oneios/bin/oneios_root.sh prepare-macos'"
```

Require `@@OK prepare-macos`. The host directory is `/data/local/tmp/oneios/ikernel-macos-root`. Inside the session the stage is mounted at /data, so the config uses `/data/ikernel-macos-root`. Do not edit the paired config. A private copy of the four original files can optionally seed `ikernel-macos-scratch/fw` under the stage using the original basenames and root ownership. Verify their hashes first. The tool still needs access to Apple's ZIP directory and checks available space after seeding. It can remove cached downloads after installation.

```sh
adb shell "su -c 'sh /data/local/tmp/oneios/oneios_switch.sh --check'"
```

Require the FE host profile with `takeover=untested`, macOS root ready, hardware Metal success, DRM backend and `PREFLIGHT OK`. The profile expressly remains untested. Stop here for review. Avoid pressing on through a warning about anything other than the expected untested status.

## 4. Optional manual session and first return

**Only after reviewing both checks and preparing the recovery terminal.** This is the single command that requests takeover. Do not include it in installation, a boot script or automation. It repeats the checks. The ordinary switch is blocked.

```sh
adb shell "su -c 'sh /data/local/tmp/oneios/oneios_switch.sh --fe-session'"
```

Keep the first session brief. Watch `/data/local/tmp/oneios/session/xnuhost.log` using adb with root. Look for the macOS guest, desktop 2304x1440@249, turn 0 for landscape or 270 for portrait scanout, hardware Metal, and `first flip committed`. The @249 value is estimated pixels per inch. Record the true KMS refresh separately. At the first stable display, deliberately test return. On a black screen or frozen UI initiate return immediately.

**Hold Volume Up and Volume Down together for 3 seconds.** If this fails, use the connected workstation.

```sh
kit/oneios-tool phone return
```

The upstream watcher also handles process exit and missing readiness (default 600 s). Do not rely on it as the sole recovery path. If Android cannot be recovered, hold the Samsung Side key and Volume Down together for at least 7 seconds until restart. This can lose unsaved data. Allow One UI to finish booting and recheck temporary root before any further work. Never start a second session to recover the first.

## 5. Subsequent sessions only after a clean return

Record pass, fail or blocked for each row with firmware, time, logs and symptoms. Use the same APK and runtime hashes. Repeat the two preflights before every trial.

| Area | Evidence required on the SM-X520 |
| --- | --- |
| Display and Metal | Inspect a known color chart, gradients, text and overlapping moving windows. Check channels, edges, stride, orientation, HiDPI, cursor and stale frames. Verify SGPU work, Exynos DSI active mode and actual page-flip cadence. Record fourcc, modifier, pitch, import and fences for guest buffers. Inspect read-only DRM state where available. Investigate skipped or dropped frames, EBUSY, sync errors and resets. |
| Touch and HID | Trackpad mode is relative. Check pointer direction on both axes, corners, tap, drag, two-finger scroll and secondary click. Test USB and paired Bluetooth keyboard modifiers, text, mouse buttons, wheel, disconnect and reconnect. Verify the return chord is never forwarded. |
| Wi-Fi, Bluetooth and BLE | Confirm Android's existing association, guest DNS and HTTPS, recovery after network loss, known paired HID, BLE discovery and a benign read from an owned peripheral. Record each separately. Android connectivity alone proves no guest Bluetooth service. |
| Audio | At low volume, use a test signal to check left/right speakers, volume, mute, sustained playback, synchronization and restoration of Android routing. |
| Battery and thermal | Compare level, charging, temperatures and thermal logs against Android baselines. Stop early if rising abnormally. Do not heat the tablet to exercise safeguards. Upstream battery caps start at 50 and 52 °C. At 55 °C the 60% cap latches and requests return. |
| Playback | After correctness passes, repeat the same 1080p 30 fps Safari video in a cool session. Record codec, duration, decoded and dropped frames, presentation cadence and temperatures. The FE+ result is a comparison point only. |
| Recovery | Test the chord, then the CLI return in a separate session. Verify display, touch, audio, network, CPU limits, thermal readings and ordinary sleep/wake back in One UI. Preserve logs on any failure. |

## Rollback

Return first. Check that Android is responsive, `sys.boot_completed` is 1, the control state has no active session and no `xnuhost` or `ikernel` process or stage mount remains. If uncertain, restart normally and recheck. Keep needed guest data and logs private. Revoke the controller's root grant and run `adb uninstall dev.onemacos.fe`. Uninstalling the app alone leaves the root-owned files in place.

Only for the fresh stage created above, after verifying the return and confirming no mounts or active jobs, quarantine the directory with the following command. Skip it if the source is missing, belongs to another installation or the destination already exists.

```sh
adb shell "su -c 'cd /data/local/tmp && test -d oneios && test ! -L oneios && test ! -e oneios-fe-disabled && test ! -L oneios-fe-disabled && mv oneios oneios-fe-disabled'"
```

This preserves the guest and does not free space. After any backups and checks, delete only that verified inactive directory using your trusted root file manager. Inspect any interrupted staging temp directory separately. No stock partition, GPU driver or boot image needs restoration.
