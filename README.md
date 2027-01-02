# OneMacOS-FE

**FE19 Test by Mayo** is experimental and unbooted on SM-X520. It adds shared Reims command batches, an earlier retry for ready display fences and bounded Wi-Fi recovery. It keeps FE18's native landscape orientation. [Signed APK, checksums and test report](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe19) · [Installation and recovery](fe/FE19.md) · [Build instructions](fe/FE19-build.md)

**FE18 Test by Mayo** rotates the SM-X520 Mac desktop 180° from FE17 while keeping native resolution and the inverse finger and pen mapping. Experimental and unbooted on the tablet. [Signed APK and test report](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe18) · [Update and recovery](fe/FE18.md) · [Build guide](fe/FE18-build.md)

FE18 updates the FE14–16 Android app. It installs alongside the separate FE17 app. Close other FE controllers before using the shared guest.

## Earlier builds

**FE16 Test by Mayo is experimental and unbooted on SM-X520.** [Installation, testing and recovery](fe/FE16.md) · [APK and checksums](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe16) · [Build guide](fe/FE16-build.md)

Finger touch worked on [FE15](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe15). FE16 updates that controller in place. It changes GPU communication, KMS retry timing, app scheduling and memory reclamation while retaining the native guest and Samsung Vulkan path. [Host measurements](fe/FE16-upstream.md) cover CPU work only. Performance, peripherals, storefront pages and return to Android still need a new physical session.

**Experimental macOS 27.2.1 on the Galaxy Tab S10 FE Wi-Fi (SM-X520).** The APK handles setup, graphics checks, Apple downloads and a manually confirmed takeover on the tablet. No computer or ADB is needed. You must already have temporary root and a compatible root manager.

**FE 10 Test still has four reported problems on the SM-X520.** The tablet had no internet in macOS, Bluetooth pairing was unavailable, finger touch failed and the desktop lagged. The S Pen worked and One UI returned in place. See the [technical investigation](fe/FE10-RESEARCH.md), [tablet results and next steps](HANDOVER.md) and [FE 10 prerelease](https://github.com/Floppa-is-cool/oneMacOS-FE/releases/tag/v0.1.125-fe10).

The source on `main` now includes the [FE 10 Android controller](fe/android), runtime and guest preparation changes. See the [FE 10 build and recovery guide](fe/FE10.md) for the trial package. The instructions below cover the separate FE 7 app.

## FE 7 baseline and recovery

[Download the FE 7 APK](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/10fdeec95ebe465fd813c0fdaebe7589e1188e6c/OneMacOS-FE-7.apk) · [Release and checksums](https://github.com/Floppa-is-cool/oneMacOS-FE/releases/tag/v0.1.125-fe7) · [Test and recovery guide](fe/HARDWARE.md)

FE 7 restores the storage device parent that macOS uses to discover disks. The [disk discovery tests](fe/DISK-DISCOVERY.md) explain the likely connection to the filecoordinationd crash. The FE 7 session recorded both finger and S Pen frames. Later builds have different input results.

**FE 5 safety notice** — One owner lost finger touch in One UI after returning. Restarting restored it. Stop using FE 5 for takeover. FE 7 leaves the touch and pen power controls alone and uses the inverse rotation for pointer input. The FE 7 desktop and app issues are documented in the [historical investigation](HANDOVER.md#historical-fe-7-app-launch-investigation).

**Updating from FE 2 through 6?** Confirm that finger touch works in One UI. Install FE 7 over the existing app and tap **Set up and check GPU**. This updates the runtime in place. Tap **Read session logs** before any further switch to look up previous crash addresses with the installed guest files. Keep your guest data and downloads by leaving the removal option alone.

## On the tablet

1. Install the signed APK and tap **Set up and check GPU**. Allow temporary root. The included ARM64 runtime installs locally and tests rendering while Android stays active.
2. If setup finds a prepared guest, skip to step 3. Otherwise, after a successful check, tap **Download and prepare macOS** over Wi-Fi. Allow at least 60 GB free on /data after setup. Extra space is recommended. The system files come from Apple. Keep the app open.
3. Tap **Run full preflight**. Stop on any refusal or unexpected behavior.
4. Only when ready to test, tap **Switch to macOS**, read the warning, tap the finger test with a bare finger, check the acknowledgment and tap **Start takeover**. Nothing starts automatically.

**Return by holding both volume keys together for 3 seconds.** If the tablet remains frozen, hold the Side key and Volume Down for at least 7 seconds to restart. See the [rollback instructions](fe/HARDWARE.md) before switching.

## Port

The guest uses native ARM64 iKernel, Metal2Vulkan/Reims and Samsung's system Vulkan driver. The experimental profile requires gts10fewifi, Exynos 1580 and the Xclipse 540 hardware checks. Display selection requires an advertised 2304×1440 or transposed 90 Hz Exynos DSI mode. No VM, CPU emulator, partition flash or replacement driver is required.

- [Compatibility report and limitations](fe/REPORT.md)
- [Build instructions and dependency pins](fe/BUILD.md)
- [Device-specific implementation](fe/README.md)
- [Upstream OneiOS documentation](README.upstream.md)

Built on [OneiOS](https://github.com/akshaynexus/OneiOS), [OneOS](https://github.com/akshaynexus/OneOS) and [iDroid](https://github.com/tiann/iDroid). See [credits](CREDITS.md), [license](LICENSE), [FE notices](fe/NOTICE) and the component licenses. Apple firmware and signing keys are excluded.
