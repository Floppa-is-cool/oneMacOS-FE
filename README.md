# OneMacOS FE15 Test · Mayo

**Experimental, host-checked and unbooted on Samsung Galaxy Tab S10 FE Wi-Fi (SM-X520, gts10fewifi).** No tablet session ran during this build. Finger input, Bluetooth, BLE, Mac App Store pages, sustained internet access and return to Android still need a physical test.

[Signed FE15 APK](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/refs/heads/downloads/fe15/OneMacOS-FE-15-Test.apk) · [SHA-256 checksums](SHA256SUMS-FE15) · [Full source archive](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/refs/heads/downloads/fe15/OneMacOS-FE-15-source.tar.zst) · [Source commit](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/6729db77edcafe947f47682393f92ead0d40db14) · [Build guide](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/6729db77edcafe947f47682393f92ead0d40db14/fe/FE15-build.md)

## Update from FE14

1. Save your data and the previous report. Check Android touch and both volume keys. Keep the S Pen or an external mouse available. Close other FE controllers and retain your FE7 app.
2. Install **OneMacOS FE 15 Test** over the published FE14 APK. Both use `dev.onemacos.fe.trial14` and the same test key. The controllers share one runtime and guest. Continue using the existing authorized temporary root.
3. Choose **Set up and check GPU** and **Run full preflight**. Use the existing guest. Stop if checks fail or setup asks for another guest download. **Remove runtime and guest** deletes data.
4. Only switch manually. Use **Join and start**, keeping **Keep this connection** checked for the Wi-Fi test. Move the S Pen away, slide a bare finger for four seconds at the prompt and then lift.
5. Hold **both volume keys for three seconds** to return. If frozen, hold **Side and Volume Down for at least seven seconds** to restart. Verify Android touch, internet, Bluetooth and SELinux enforcing. Stop testing if recovery fails.
6. Read **Device report → Read session logs** before switching again. Review privately and share only redacted results. Exclude network names, addresses, identifiers, credentials, search terms and account details.
7. For rollback use **Return and recovery → Restore FE 7 runtime** in FE15 first. Follow the [recovery instructions](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/6729db77edcafe947f47682393f92ead0d40db14/fe/FE15.md#update-and-recover) before replacing the Android app. Android normally blocks downgrading an installed package. The [FE14 files](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe14) remain available.

## Physical evidence from FE14 and what to test on FE15

| Area | FE14 on Android 17 X520XXUBDZJA | FE15 experiment and next physical check |
| --- | --- | --- |
| [Finger input](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/6729db77edcafe947f47682393f92ead0d40db14/fe/FE15-touch.md) | 208 Android reports, zero native reports even after both reopens. S Pen delivered a pointer frame. | Reuse the verified pre-switch reader when idle and sample live kernel contacts if the event stream is silent. Compare handoff, IRQ changes, slots, sends and visible input. Test a one-second press, taps, drag, scroll, corners, pen and external mouse. No power writes. |
| [Bluetooth](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/6729db77edcafe947f47682393f92ead0d40db14/fe/FE15-bt.md) | The Mac daemon launched. Samsung AIDL and an H4 listener appeared without a recorded transport open. | Publish a discoverable Mac serial client. Check the registry, transport open, HAL start and controller replies separately. Verify discovery, input, pairing and reconnection with BLE and Classic accessories independently. |
| [App Store](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/6729db77edcafe947f47682393f92ead0d40db14/fe/FE15-store.md) | The app opened with blank pages. The cause is unknown. | Preflight can restore the guest’s own eligible on-demand CommerceKit service removed during preparation. Compare a fresh public Safari page and the Apple App Store website with a category, search and app details. Record job status, launches and any visible error. No login or purchase needed. |
| [Wi-Fi](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/6729db77edcafe947f47682393f92ead0d40db14/fe/FE14-wifi.md) | Associated with DHCP, default route and two resolver entries at 0 and 180 seconds. | Keep FE14 radio recovery and check fresh HTTPS pages immediately, at three minutes and past the previous drop time. These host checks cannot prove internet access. |

The last FE14 sample had 22,139 successful GPU presents, three failures and three IDFB publications. Android returned in place with SELinux enforcing. Uneven frame cadence, Weather crashes and mobileactivationd breakpoints remain open. FE15 retains the Golden Gate interface, ARM64 iKernel, Samsung Vulkan through Reims and existing GPU batching, thermal policy and recovery controls. No account, activation, TLS or device security settings were changed.

## FE15 host report

Source `6729db77edcafe947f47682393f92ead0d40db14` on `source/fe15` follows FE14 `061f5ba4cc6342647639b342014220220936d27d`. The archive includes the required pinned OneOS and iDroid trees. The build reuses verified FE14 binaries as documented in the build guide. It excludes private signing keys and Apple system images. The APK version is `0.1.125-fe15`, code 15, minimum API 33 and target 37. The test signing certificate SHA-256 is `7cfcb8844029428b4496f2709406dc2910dae6b3ef5c092856fbb04e5e0e87d4`.

| Linux host check | Result |
| --- | --- |
| xnuhost filtered input, network, Bluetooth, scanout and bridge coverage | 204 passed |
| Wi-Fi and Bluetooth bridge filters | 93 passed, one benchmark ignored |
| Mac preparation, session, local descriptor and network tests | 42 passed, including commerce rollback, interrupted updates and custom-job protection |
| GPU host | 147 passed, two ignored. No Samsung GPU timing measured |
| iKernel comparison | 79 passed, 11 failed. FE14 had 75 passes and the same 11 failures. The 27 focused Bluetooth tests passed and overlap the wider run |
| Preflight and recovery | FE device and service checks, 13 negative cases, CPU and thermal policy and 17 return fixtures passed |
| Launcher and relay | Passed at five sizes. Short packet refusal, listener lifetime and peer checks passed. Report fixture retained early and late events and omitted unexpected fields |
| Packaging | Three ARM64 builds, API 33 ELF checks, APK v3 signature, alignment, ZIP integrity, revision and digest pins and 13 launcher files passed. Among runtime payloads, only NOTICE, ikernel, xnuhost and oneios-tool changed. FE7 overlay matched FE14 |
| Installer fixture | Verified 49 runtime and four setup files for each selection. FE14 migration, modified configuration refusal, guest sentinel preservation and FE7 marker rollback passed. No Android installation ran here |

**[Eleven unresolved host failures](host-failures.txt)** cover guest network interfaces, sockets and Wi-Fi. Both `process_vm_readv` and `process_vm_writev` returned `ENOSYS` in a separate one-byte self-copy check on this runner. Guest memory delivery remains unverified. These failures are excluded from the passing counts.
