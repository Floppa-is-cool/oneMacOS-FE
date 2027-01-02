# OneMacOS FE18 Test · Mayo

**Experimental, host-checked and unbooted on the Samsung Galaxy Tab S10 FE Wi-Fi (SM-X520).** This build addresses the upside-down macOS desktop in landscape. The visible orientation and touch alignment need confirmation on the tablet.

[Signed APK](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/refs/heads/downloads/fe18/OneMacOS-FE-18-Test.apk) · [SHA-256 checksums](SHA256SUMS-FE18) · [Source archive](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/refs/heads/downloads/fe18/OneMacOS-FE-18-source.tar.zst) · [Source commit](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/06814ace97c7b73864fba87e29abf8c1417f3c1d) · [Build guide](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/06814ace97c7b73864fba87e29abf8c1417f3c1d/fe/FE18-build.md) · [Installation and recovery](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/06814ace97c7b73864fba87e29abf8c1417f3c1d/fe/FE18.md)

## Screen orientation

FE18 turns the macOS desktop 180° from FE17 on the reported 1440 × 2304 portrait panel. It requests a 90° clockwise GPU turn in place of the old automatic 270°. The existing finger and portrait S Pen code takes the inverse 270° turn. Native 2304 × 1440, the 90 Hz display target, stock Samsung Vulkan, Reims and direct DRM/KMS remain unchanged. This is a fixed landscape setting.

## Installation

The APK is `0.1.125-fe18`, version code 18, package `dev.onemacos.fe.trial14`. It updates FE14–16. It installs alongside FE13 or FE17, which use a different package and certificate. Keep all other controllers closed. They share one guest and runtime.

```text
3ef6ce49e740bcd696f1a4e799f27b19b739cf35025a6e0266b6873ace2a4461  OneMacOS-FE-18-Test.apk
```

Back up important guest files. Check both volume keys. Use **Set up and check GPU** in FE18 to stage the new profile, then **Run full preflight** with the existing guest. Stop if checks fail or a fresh download is requested. Avoid **Remove runtime and guest**. Start only manually. Hold the tablet the same way as before, check the top menu bar and test all four corners, pen hover, clicks, drag and two-finger scroll.

Hold **both volume keys for three seconds** to return. If frozen, hold **Side and Volume Down for at least seven seconds** to restart. Verify Android recovery and SELinux enforcing. Use **Restore FE 7 runtime** before changing controllers.

## Host report

* 128 selected xnuhost tests passed, including the shipped display profile, GPU arguments, four digitizer corners, both scroll directions, pen handling, Side key shortcuts and scanout. The test model used a 1440 × 2304 panel at 90 Hz. No physical panel or guest ran here.
* Launcher checks at five sizes, local relay, FE preflight and service policy, thermal cap and Android return fixtures passed.
* Verified API 33 ELF dependencies, APK v3 signature, alignment, ZIP integrity, DEX pin, profile, launcher assets and source revision. The test certificate matches FE16. All FE17 native binaries are unchanged. The FE7 recovery overlay still selects automatic rotation.
* Installer simulations from FE13, FE16 and FE17 rejected modified configurations, retained a guest sentinel and verified rollback markers. Both runtime sets verified 49 runtime and four setup files each.
* No other hardware issue is claimed resolved. Earlier [FE16 host limitations](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe16) remain open. No automatic takeover was started.

Source `06814ace97c7b73864fba87e29abf8c1417f3c1d` includes the pinned OneOS and iDroid trees in the archive. The build reuses verified [FE17](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe17) native assets. No Apple system image or private signing key is supplied.
