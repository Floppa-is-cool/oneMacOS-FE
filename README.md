# OneMacOS FE 13 Test for Galaxy Tab S10 FE Wi-Fi (SM-X520)

[Download FE 13 APK](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/refs/heads/downloads/fe13/OneMacOS-FE-13-Test.apk) · [SHA-256](SHA256SUMS-FE13) · [Source changes](FE13-source-changes.zip)

**Experimental. FE 13 has not been booted on a tablet.** FE 12 restored finger input and returned to One UI. It received a Wi-Fi address and two DNS servers before losing its primary network. The report did not identify who ended the connection. FE 12 skipped Bluetooth daemon startup because the Mac binary lacked the complete set of iOS transport markers.

## Install over FE 12

1. Save your work and back up guest files. Keep the previous report private. Check both volume keys in Android.
2. Install the FE 13 APK over FE 12. Both use the same test key and package. Keep the original FE 7 app for rollback. Open only one controller at a time.
3. Choose **Set up macOS**, then **Set up and check GPU** to update the shared runtime. Reuse the prepared guest and run full preflight. Stop on any refusal or unexpected request to download macOS again. Do not remove the guest.
4. Choose **Join and start** with a personal network. Leave **Keep this connection** checked for this test. FE waits up to 12 seconds for an address and DNS before starting macOS. The password stays in memory for the join. Starting offline skips the wait.
5. Open a fresh HTTPS page in Safari, then a different page after three minutes. Try Bluetooth discovery with a known BLE accessory in pairing mode. Check pairing and reconnection separately.
6. Hold **both volume keys for three seconds** to return to One UI. If frozen, hold **Side and Volume Down for at least seven seconds** to restart. Verify Android wireless and touch after return.
7. For rollback use **System Settings → Return and recovery → Restore FE 7 runtime** in the new controller before opening the original FE 7 app. Uninstalling the controller leaves the runtime in place.

## Wireless changes

- **Wi-Fi** — The new checkbox keeps the launcher's association active when macOS asks the host to leave it. Automatic and manual disconnect requests use the same command, so both can return busy. To disconnect immediately, turn Wi-Fi off. A replacement join, real link loss or session exit also ends protection. Uncheck the box before launch for normal macOS disconnect behavior. The option does not replay a password or reconnect a lost radio.
- **Bluetooth** — Preflight checks for valid ARM64 executable code and the original launchd service. A framework may supply transport support outside the daemon. The guest gets one launch attempt with the existing throttle. Custom jobs and the audio plugin safeguard remain in place. The host opens the hardware only when a client connects.
- **Input and recovery** — The FE 12 digitizer, pen, thermal policy and return scripts are unchanged.

## What to check

In the private report, look for `guest start with lease` and `primary=wifi`. A later `session retained on guest leave` means a guest disconnect request was refused. A later `primary=none` means the network was withdrawn. For Bluetooth check `FE Bluetooth job one boot attempt`, a `bluetoothd` start, `controller ready` and `init ok`. Only actual web access and BLE discovery confirm the user-facing result. Share only reviewed, redacted excerpts.

## Build

Apply the source archive as described in its README. Use the FE 12 packaging procedure with the signed FE 12 APK (SHA-256 `2af564271d5d1d3d8ae38d52b0c538b060a834d250dacfd786c0fb4018e2a19e`) as the asset base. Verify its runtime list against FE12_LIST and verify all files. Preserve the FE 7 overrides and setup assets. Rebuild ARM64 xnuhost and oneios-tool with Rust 1.101.0 and NDK r28c. Update NOTICE, regenerate runtime.json for 0.1.125-fe13, runtime.sha256 and Pins.java. Link the launcher assets and package with the checked-in manifest, version code 13. Only the original signing identity permits in-place upgrades.

Host checks cover the native radio worker, Bluetooth preparation and rollback, launcher, preflight and handoff. The FE 13 test build uses the same Reims GPU path as FE 12.

Run `sh fe/tests/upgrade.sh FE12.apk FE13.apk /path/to/Pins.java` with the signed builds and the generated FE 13 pins. The fixture checks the FE 12 manifest, migration of an intact runtime, refusal of a changed configuration and the rollback script. It runs in a temporary directory on Linux.
