# OneMacOS-FE

**Experimental macOS 27.2.1 on the Galaxy Tab S10 FE Wi-Fi (SM-X520).** The APK handles setup, graphics checks, Apple downloads and a manually confirmed takeover on the tablet. No computer or ADB is needed. You must already have temporary root and a compatible root manager.

[Download the FE 4 APK](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/3e2304350b71283d9be9430c57c48e0e04daed29/OneMacOS-FE-4.apk) · [Release and checksums](https://github.com/Floppa-is-cool/oneMacOS-FE/releases/tag/v0.1.125-fe4) · [Test and recovery guide](fe/HARDWARE.md)

**FE 4 is host-tested only.** An earlier SM-X520 session showed a normal boot screen and a scrambled desktop. One UI recovered with SELinux enforcing. FE 4 corrects the row width used for padded linear buffers on Exynos. The tablet still needs to confirm the result. A takeover stops One UI and could freeze the tablet. Back up your work before testing. Keep both volume buttons accessible.

**Updating from FE 2 or FE 3?** Install FE 4 over the existing app and tap **Set up and check GPU**. This updates the runtime in place. Keep your guest data and downloads by leaving the removal option alone.

## On the tablet

1. Install the signed APK and tap **Set up and check GPU**. Allow temporary root. The included ARM64 runtime installs locally and tests rendering while Android stays active.
2. If setup finds a prepared guest, skip to step 3. Otherwise, after a successful check, tap **Download and prepare macOS** over Wi-Fi. Allow at least 60 GB free on /data after setup. Extra space is recommended. The system files come from Apple. Keep the app open.
3. Tap **Run full preflight**. Stop on any refusal or unexpected behavior.
4. Only when ready to test, tap **Switch to macOS**, read the warning, check the acknowledgment and tap **Start takeover**. Nothing starts automatically.

**Return by holding both volume keys together for 3 seconds.** If the tablet remains frozen, hold the Side key and Volume Down for at least 7 seconds to restart. See the [rollback instructions](fe/HARDWARE.md) before switching.

## Port

The guest uses native ARM64 iKernel, Metal2Vulkan/Reims and Samsung's system Vulkan driver. The experimental profile requires gts10fewifi, Exynos 1580 and the Xclipse 540 hardware checks. Display selection requires an advertised 2304×1440 or transposed 90 Hz Exynos DSI mode. No VM, CPU emulator, partition flash or replacement driver is required.

- [Compatibility report and limitations](fe/REPORT.md)
- [Build instructions and dependency pins](fe/BUILD.md)
- [Device-specific implementation](fe/README.md)
- [Upstream OneiOS documentation](README.upstream.md)

Built on [OneiOS](https://github.com/akshaynexus/OneiOS), [OneOS](https://github.com/akshaynexus/OneOS) and [iDroid](https://github.com/tiann/iDroid). See [credits](CREDITS.md), [license](LICENSE), [FE notices](fe/NOTICE) and the component licenses. Apple firmware and signing keys are excluded.
