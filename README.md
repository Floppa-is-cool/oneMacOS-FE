# OneMacOS FE 11 Test

For the rooted Galaxy Tab S10 FE Wi-Fi SM-X520 only. This is an experimental test build. It has not been booted on a tablet. Wi-Fi internet access, Bluetooth pairing, finger input and GPU performance still need device tests.

## Installing beside FE 10

1. Save your work, back up important guest files and keep the last session report private. Keep an S Pen or USB mouse available. Check finger input and both volume keys in One UI.
2. Install **OneMacOS-FE-11-Test.apk**. This build uses its own local test certificate and the package `dev.onemacos.fe.trial11`. You can leave FE 10 and FE 7 installed. Close the other controllers before using FE 11. Never run two at once.
3. You can try the interface without starting setup. **Set up and check GPU** requests temporary root and changes the shared runtime used by all FE versions. It should reuse a prepared guest. If a previously prepared tablet asks you to download macOS again, stop and save the report. **Remove runtime and guest** deletes data.
4. Run full preflight and review the report. Stop if any check fails. For the first switch, try **Start offline**, check finger input before pen use, then return to Android. For a later Wi-Fi test, choose **Join and start** and load a fresh HTTPS page. Keep credentials out of reports.

## Returning and rolling back

Hold **both volume keys for 3 seconds** to return to One UI. If frozen, hold **Side and Volume Down for at least 7 seconds** to restart. Unsaved work may be lost. If finger input fails in One UI, restart using the pen or keyboard and stop testing. A short Side press only toggles the backlight and leaves macOS unlocked.

After FE 11 setup, use **System Settings → Return and recovery → Restore FE 7 runtime** in FE 11 before using an older controller. Wait for confirmation, then close FE 11. To use FE 10 again, run its setup from the restored FE 7 runtime. Uninstalling the FE 11 app alone cannot undo a runtime change.

## Build record

- Source revision `49ffa5146a4ce097e47caea1ab2bb8e0fa26a689`, with the package ID changed in a build-only manifest for side-by-side installation. The corresponding [source patches](FE11-Golden-Gate.zip) apply to [the FE 10 research revision](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/9294c753a992096be65f0b3ad871fb525fea95b1). For this build, use `dev.onemacos.fe.trial11` in the manifest and follow the installation steps above.
- FE 10 base APK SHA-256 `8610348302de78321bed972d8dd9ecd93d379db07c80423120dd19fce3099a50`.
- Android ARM64, minimum API 33, target 37. Rust 1.101.0, NDK r28c, Android build tools 37.0.0, Java 21 targeting 17.
- The APK carries the runtime and launcher. A fresh macOS installation needs a separate download and 60 GB free.
- APK SHA-256 `3aab006de1ad65ebebbcf5180df72164f05d2b49dabddea70465d01cf19cc92f`.
- Signing certificate SHA-256 `afb69fc16fb2bc06397db9f6c6e8b3c2bc7e1ca95248d7ff96ebaecfb9fe7399`.
- APK v3 signature, alignment, ZIP integrity, Android API 33 library checks, 13 launcher assets, 49 runtime entries per version and four setup files verified. The signed package was checked using the controller's own asset selection logic.
