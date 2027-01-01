# OneMacOS FE14 Test · Mayo

**Experimental and unbooted on Samsung Galaxy Tab S10 FE Wi-Fi (SM-X520, gts10fewifi).** All results below come from host tests. Finger touch, sustained Wi-Fi internet, Bluetooth, BLE and recovery still need a physical tablet test. No session was started during this build.

[Download the signed FE14 APK](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/refs/heads/downloads/fe14/OneMacOS-FE-14-Test.apk) · [SHA-256 checksums](SHA256SUMS-FE14) · [Full source archive](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/refs/heads/downloads/fe14/OneMacOS-FE-14-source.tar.zst) · [Source commit](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/061f5ba4cc6342647639b342014220220936d27d)

## Before using it

The latest report described Wi-Fi dropping after an initial connection, no Bluetooth and no finger input. The working assumption is FE13. The exact firmware and failure stage are unknown. This build retains the native ARM64 iKernel, existing macOS guest, Golden Gate launcher, Samsung Vulkan through Reims, 2304 × 1440 configuration and recovery controls.

1. Save your data and any previous report. Check Android touch and both volume keys. Keep the S Pen or an external mouse available. Use the existing authorized temporary root. No flashing or device security changes are required.
2. Install **OneMacOS FE 14 Test** alongside FE13. This APK has a separate test key and package `dev.onemacos.fe.trial14`. The controllers share one runtime and guest. Close earlier controllers before setup.
3. Choose **Set up and check GPU** and **Run full preflight**. Reuse the prepared guest. Stop if asked to download it again or if a check fails. Avoid **Remove runtime and guest**, which deletes guest data.
4. Only switch manually. Leave **Keep this connection** checked for the Wi-Fi test. Slide a bare finger across the screen when prompted for four seconds. Keep the first session brief.
5. Hold **both volume keys for three seconds** to return. If frozen, hold **Side and Volume Down for at least seven seconds** to restart. Check One UI finger input, internet, Bluetooth and SELinux enforcing after return. Stop testing if recovery fails.
6. In FE14 use **Device report → Read session logs** before any further switch. Review privately. Share only redacted sections. Keep passwords, SSIDs, addresses and device identifiers private.
7. For rollback use **Return and recovery → Restore FE 7 runtime** in FE14 first. Keep the original FE7 app. Earlier builds remain on [FE13](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe13), [FE11](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe11) and [FE10](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe10).

## What to verify on SM-X520

- **Wi-Fi** rechecks a single missing carrier sample. With retention selected, a confirmed loss can trigger a fresh association and DHCP on the same vendor network, up to three losses per session. The launcher retains no password for retries. Check the link records at address assignment and after 180 seconds, verify real DNS and use fresh HTTPS pages before and after the usual failure time. Record interruptions separately. Confirm Wi-Fi Off stops retries.
- **Touch** restricts the tablet reader to the Samsung multitouch node, checks a silent idle reader once when the guest is ready, handles two-finger scrolling and preserves button transitions on queue rejection. Compare the Android sample, native contacts, host sends and guest HID queue. Check tap, drag, scroll, pen, external input and Android after return. No digitizer power setting was changed.
- **Bluetooth** preserves H4 serial device identity across open and duplication, checks UART provider availability and releases a failed proxy. Look for actual daemon entry, transport negotiation and controller replies. Check BLE discovery and Classic inquiry independently. Verify pairing, input and reconnection with known accessories.
- **Performance** retains the GPU host, Reims library, batching and thermal protections. No new frame-rate claim is supported. Use the [tablet checklist](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/061f5ba4cc6342647639b342014220220936d27d/fe/FE14.md) for controlled comparisons.

## Build and host test report

Source `061f5ba4cc6342647639b342014220220936d27d` on `source/fe14` includes the ordered FE13 patch recovery from FE10. The full source archive includes the required pinned OneOS and iDroid trees. The [build guide](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/061f5ba4cc6342647639b342014220220936d27d/fe/FE14-build.md) lists the FE13 binary dependencies, toolchains and test commands. It excludes the private signing key and Apple system images. The APK version is `0.1.125-fe14`, code 14, minimum API 33. Its test certificate SHA-256 is `7cfcb8844029428b4496f2709406dc2910dae6b3ef5c092856fbb04e5e0e87d4`.

| Linux host check | Result |
| --- | --- |
| xnuhost input, network, Bluetooth, scanout and related filters | 198 passed |
| Wi-Fi and Bluetooth bridge filters | 93 passed, 1 benchmark ignored |
| Mac preparation, service policy and rollback filters | 31 passed |
| GPU host | 147 passed, 2 ignored. No Samsung GPU timing measured |
| iKernel comparison | FE14 had 75 passes and 11 failures. FE13 had 72 passes and the same 11 failures |
| Preflight and recovery | FE gate including 13 negative cases, CPU and thermal policy, and 17 return fixtures passed |
| Launcher and relay | Passed at five sizes. Short packet refusal, detached socket lifetime and peer checks passed |
| Packaging | ARM64 builds, API 33 ELF checks, APK v3 signature, alignment, ZIP integrity, manifest pins and 13 launcher files passed |
| Installer fixture | Both runtime selections verified 49 files and 4 setup assets each. FE13 migration, modified configuration refusal, guest sentinel preservation and FE7 marker rollback passed |

**Unresolved host failures.** The same two interface ioctl, four network socket and five guest Wi-Fi tests failed on the recovered FE13 control and on FE14. A one-byte self-copy probe returned `ENOSYS` for both `process_vm_readv` and `process_vm_writev` on this runner. The Bluetooth descriptor regression checks metadata before guest copy-out. Actual guest memory delivery remains unverified. These failures have not been counted as passes. The host fixtures do not establish hardware behavior.

[Exact failed tests](host-failures.txt) · [Touch procedure](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/061f5ba4cc6342647639b342014220220936d27d/fe/FE14-touch.md) · [Wi-Fi procedure](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/061f5ba4cc6342647639b342014220220936d27d/fe/FE14-wifi.md) · [Bluetooth procedure](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/061f5ba4cc6342647639b342014220220936d27d/fe/FE14-bt.md)
