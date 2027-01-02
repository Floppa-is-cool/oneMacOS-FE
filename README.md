# OneMacOS FE16 Test · Mayo

**Experimental, host-checked and unbooted on the Samsung Galaxy Tab S10 FE Wi-Fi (SM-X520).** No FE16 session ran on a tablet. No claim of faster launches, sustained 90 FPS, Bluetooth operation, internet stability or App Store page loading has been verified.

[Signed APK](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/refs/heads/downloads/fe16/OneMacOS-FE-16-Test.apk) · [SHA-256 checksums](SHA256SUMS-FE16) · [Source archive](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/refs/heads/downloads/fe16/OneMacOS-FE-16-source.tar.zst) · [Source commit](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/63a7c12f92bb450f9d18acb4d7a66d9e86caaa53) · [Build guide](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/63a7c12f92bb450f9d18acb4d7a66d9e86caaa53/fe/FE16-build.md) · [Installation, tests and recovery](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/63a7c12f92bb450f9d18acb4d7a66d9e86caaa53/fe/FE16.md)

## Before installing

The APK is `0.1.125-fe16`, code 16, package `dev.onemacos.fe.trial14`. It updates the published FE15 controller with the same test key. Verify its SHA-256 before installing.

```text
5da082ea614728da1f76c1b69a13dd28880023fc7a0e34ba781bba5209f04c00  OneMacOS-FE-16-Test.apk
```

Back up important guest files. Keep the original FE7 controller. Reuse the existing guest and authorized temporary root. Run **Set up and check GPU** and **Run full preflight** before any manual switch. Stop if checks fail or a fresh download is requested. Do not select **Remove runtime and guest**. For in-place return hold **both volume keys for three seconds**. If frozen, hold **Side and Volume Down for at least seven seconds** to restart. Use **Restore FE 7 runtime** before changing controllers.

The source revision inside the APK and the archive is `63a7c12f92bb450f9d18acb4d7a66d9e86caaa53`. The archive includes the pinned OneOS and iDroid trees. The build reuses verified unchanged FE15 binary dependencies, including Reims and the on-device preparation tool. No Apple system image, network credentials or private signing key is supplied. Independent rebuilds require a local test key.

## What changed

* The [GPU client and host](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/63a7c12f92bb450f9d18acb4d7a66d9e86caaa53/fe/FE16-rpc.md) reuse bounded RPC buffers, reduce copies and index live surface offsets. Ownership, final release and fence requirements are preserved. A replacement mailbox packet no longer restarts the entire busy KMS retry delay.
* The [Mac scheduler](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/63a7c12f92bb450f9d18acb4d7a66d9e86caaa53/fe/FE16-performance.md) recognizes main system applications, cryptex Safari, Finder and Dock. A launch hint covers executable mapping. Non-emergency memory reclamation checks available memory between terminations and prefers suspended candidates at equal rank.
* The [input and display path](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/63a7c12f92bb450f9d18acb4d7a66d9e86caaa53/fe/FE16-display.md) keeps the FE15 touchscreen handoff. It consumes splash presses through lift and separates active finger drag and scroll timing from the ordinary log tail. Load samples reuse the existing control worker. No new CPU or GPU clock override was added.
* The [Mac Bluetooth transport](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/63a7c12f92bb450f9d18acb4d7a66d9e86caaa53/fe/FE16-bt.md) supplies an explicit serial path to an eligible daemon and supports serial rate requests. The [Mac DNS resolver](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/63a7c12f92bb450f9d18acb4d7a66d9e86caaa53/docs/port-handoff/native-dns.md) retries a validated truncated UDP reply over TCP on the same server under the original time limit. Neither change establishes the cause of the user-visible radio or storefront symptoms.
* Native ARM64 iKernel, 2304 × 1440 at a 90 Hz display target, stock Samsung Vulkan, Reims and Metal2Vulkan, GPU batching, direct DRM/KMS, thermal protection and the switch and recovery scripts are retained. The [six-PR audit](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/63a7c12f92bb450f9d18acb4d7a66d9e86caaa53/fe/FE16-upstream.md) explains why the full upstream ring protocol, new attachment pruning, XR10 lowering and DMA-heap imports are deferred. No renderer change or new pass pruning is included.

## Linux checks

Counts below come from separate filters and overlap. No device, guest boot or emulator was used.

| Check | Result |
| --- | --- |
| ARM64 release builds | iKernel, GPU host and xnuhost built. The optional virglrenderer backend was absent. The FE profile requires separate hardware Reims and its on-device GPU preflight. |
| Packaging | API 33 ELF check passed for 16 dynamic and 11 static files. Runtime checks, SHA-256 lists, APK v3 signature, ZIP integrity, alignment, DEX pin, UI assets and embedded revision passed. |
| Recovery and controller | FE eligibility, negative cases, thermal caps, return failsafes, five browser sizes, detached relay and report filtering passed. Both runtime sets verified 49 runtime and four setup files each. The FE15 update and FE16 to FE7 marker rollback kept a guest sentinel and refused a modified configuration. These were fixtures. |
| xnuhost and bridges | 209 passed. Wi-Fi and Bluetooth bridge filters had 93 passes and one ignored. |
| GPU host | 148 passed and two ignored in the standard run. The separate release benchmark exercised the batch fixture. |
| Scheduling and memory | 12 and 13 passed respectively. |
| iKernel focused | 76 passed across Bluetooth, DNS, GPU, IOKit reader and guest reboot tests. |
| Guest preparation | 42 passed. |
| iKernel wider network and input filter | 82 passed and [11 failed](host-failures.txt). The failure list matches FE15. |
| Combined GPU and IOKit filter | 81 passed and 21 failed, including failures after a poisoned registry lock. Running 77 IOKit tests individually produced 73 passes and the same four failures on FE15 and FE16. [Details](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/63a7c12f92bb450f9d18acb4d7a66d9e86caaa53/fe/FE16-rpc.md) |

The host returned `ENOSYS` for both `process_vm_readv` and `process_vm_writev` in a separate one-byte self-copy check. The four isolated IOKit failures reached those unavailable calls. Real guest-memory delivery remains unverified. The wider suite is not green.

The CPU-only release benchmark measured non-final surface hold release with tables of 4, 64 and 512 live blocks. FE15 medians were 16, 62 and 461 ns. FE16 medians were 19, 22 and 26 ns. The index cost more on the smallest table. These numbers exclude GPU execution and display time. [Method and script](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/63a7c12f92bb450f9d18acb4d7a66d9e86caaa53/fe/FE16-upstream.md)

## Physical evidence and remaining work

Only FE15 has tablet results here. The tester confirmed touch. The final sample showed 9,172 successful presents with zero failures and zero IDFB publications. The timing tail includes application exits. Wi-Fi had a lease, default route and two nameservers at start and 180 seconds. The Mac Bluetooth daemon started and logged a controller lookup miss. The App Store opened and exited normally. One UI returned in place with SELinux enforcing. A late logind breakpoint is unexplained.

Compare FE15 and FE16 on the same firmware, resolution, refresh mode, content, brightness, charge state and starting temperature. Record sustained drag and scroll separately, including active commit rate, p50/p95/p99 intervals, guest submission, GPU time, CPU, memory, temperatures and time to usable window. Check finger, pen, external input, audio, fresh HTTPS past three minutes, public App Store pages, BLE and Classic discovery, accessory pairing, reconnection and safe Android return. Review any report before sharing. Omit identifiers and account information.

[FE15](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe15) · [FE11](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe11) · [FE10](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe10) · [FE7](https://github.com/Floppa-is-cool/oneMacOS-FE/releases/tag/v0.1.125-fe7)
