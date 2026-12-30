# OneMacOS FE 8 Test

This local test build targets the Galaxy Tab S10 FE Wi-Fi SM-X520. It changes how iKernel reports the macOS desktop user's identity at launch. Whether this resolves the app exits and missing menu bar still needs a tablet test.

## Install alongside FE 7

1. Save your work and existing session report. Verify finger input in One UI and keep both volume buttons accessible. Use only one controller at a time.
2. Keep FE 7 installed. Verify OneMacOS-FE-8-Test.apk against SHA256SUMS. The new app uses package `dev.onemacos.fe.trial8` and its own test certificate with SHA-256 `706c6525a8755b1b29228902375a22087b825e43cc32f7aa4472fbab1cdfcffa`. No PC, ADB or separate runtime download is required.
3. Open **OneMacOS FE 8 Test**. Allow temporary root for this app when requested. Tap **Set up and check GPU**. The controllers share one runtime and one prepared guest. Setup verifies the existing stage before replacing the runtime. Never select **Remove FE runtime and guest** to update or roll back.
4. With an existing guest, expect **Run full preflight** next. If prompted to download macOS again, stop and save the report. Fresh setup still requires 60 GB. Stop on any failed check or abnormal heat.
5. Switch only after preflight passes and you confirm the input and recovery checks. If the screen is black or corrupted, return immediately. Otherwise check the menu bar, wallpaper, finger and S Pen. Open Calculator once, try a calculation, then quit and reopen if responsive. Test typing in TextEdit if the session remains usable.
6. Hold **both volume buttons for three seconds** to return. If frozen, hold **Side and Volume Down for at least seven seconds** to restart. Verify Android finger touch. Read the report with FE 8 before another switch. Review and redact personal details before sharing. Look for `0.1.125-fe8`, **Menu bar services**, **Nonzero exit callers**, **App exits and faults** and **Shared cache symbols**.

## Return to FE 7

After One UI is back and the session has ended, tap **Restore FE 7 runtime** in FE 8 and confirm. Wait for the restoration message before reopening the original FE 7 app. Uninstalling the trial app alone leaves the shared runtime unchanged. Rollback restores runtime files only. It cannot undo changes made inside macOS. If staging is interrupted, retry the same operation before switching.

## Build record

The runtime manifest identifies source `5083dc8cd2c420a2980f096ca9b4c91a9ba8d894`. Later documentation changes describe this build. The source archive includes the two pinned submodules. The FE 7 build guide documents the original app and general packaging steps. FE 8 used Rust 1.101.0, NDK r28c, Kotlin 2.4.21, Android 37.0 revision 2, build tools 37.0.0 and Java 21 targeting 17.

To reproduce the trial from source, use these differences from BUILD.md.

- Use the published [FE 7 APK](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/10fdeec95ebe465fd813c0fdaebe7589e1188e6c/OneMacOS-FE-7.apk) with SHA-256 `830f08d4f764944427d563b0ef02615ff9b2e0afa4260302111bf33563aa0178` as the base. Extract its assets directory, including licenses. Verify all 49 entries against assets/fe/runtime.sha256. The SHA-256 of that list must equal FE7_LIST in Stage.java.
- Copy runtime.sha256, runtime/NOTICE, runtime/runtime.json and runtime/bin/ikernel from assets/fe into assets/fe7, keeping relative paths. These are the only rollback overrides. Keep the original root helper, switch scripts, boot assets, setup hashes and executable list.
- Build the changed kernel from runtime/ikernel with `cargo build --locked --release --target aarch64-linux-android --bin ikernel` and NDK set as in BUILD.md. Replace assets/fe/runtime/bin/ikernel and change the first line of the runtime NOTICE to fe8. Update runtime.json with version 0.1.125-fe8, actual Git revision, dirty state, and the new sizes and SHA-256 values. Regenerate runtime.sha256 and Pins.java as in BUILD.md. Verify the shared executable list against all 0755 entries.
- Apply the FE model patch to the pinned OneOS source. Rebuild model.jar, model.zip and the controller following BUILD.md. The new manifest uses a distinct package and a fully qualified activity. Include both assets/fe and assets/fe7 when assembling the APK. Align and sign with a private test identity. Keep keys outside the source and output. Verify the APK with apksigner, zipalign and unzip.
