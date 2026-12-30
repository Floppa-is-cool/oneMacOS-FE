# OneMacOS-FE 0.1.125-fe7 | Compatibility report

**The owner booted FE 7 on an SM-X520. The following source changes have only been tested on the host.** See HARDWARE.md for the staged procedure and rollback.

## FE 7 tablet observations

The report identifies runtime `e7d03910feac`. The FE 7 controller passed a hardcoded version code of 6 to the switch helper. The manifest declares 7. The updated controller reads the installed package version.

Calculator PID 250 entered at 14861.242 and exited at 14861.376. Two more launches lasted 106 and 107 ms. All three statuses were `0x100` (exit code 1). The return signal arrived more than 49 seconds after the last Calculator exit. No Calculator signal stack appears. System Settings and Terminal entered, with no matching exit in the excerpt.

The owner saw no menu bar. ControlCenter and chronod repeatedly hit signal 5 at the same ChronoServices address, `0x197ccdf4c`. The nearest public symbol cannot identify the assertion. WallpaperAgent and NotificationCenter exited with code 1. The last framebuffer sample recorded 4,716 successful presents and zero failures. Those counts cannot establish what WindowServer drew. Finger and pen frames reached the guest and One UI restored in place. Check Android touch separately.

## Source changes after FE 7

The prepared macOS user is UID 501, GID 20. When no persona was assigned, the Rust kernel supplied mobile persona 1000 to both PID lookups and XPC bank vouchers. Pinned iDroid `1a7bdada` preserves the spawn persona on macOS. The new isolated Mac fixture failed with 1000 in both fields before the change. It now sees no persona until one is explicitly assigned. The mobile account retains its existing default. The report lacks the failing app's original caller stack, so the role of this difference in the observed exits is still unknown.

With launch logging enabled, macOS app bundles calling exit with a nonzero status now record their PID and caller addresses in one line. The Android report selects app callers separately from desktop restarts and includes bounded addresses in shared cache lookup. MenuBarAgent and SystemUIServer have a separate section. These changes require a rebuilt runtime and controller.

### Host checks on the source changes

On Linux x86-64 with Rust 1.101.0, the 17 focused kernel tests in DISK-DISCOVERY.md passed along with three new cases. Add `macos_desktop_persona mobile_account_keeps_default_persona exit_callers` before `--test-threads=1` in the kernel command. Firmware preparation passed 22 tests and symbol lookup passed 12 with one ignored benchmark. The 95 selected xnuhost checks passed across two runs, including a rerun of the scanout suite outside the socket-restricted sandbox. FE preflight passed all 13 negative cases. Packaging passed 22 tests and macOS preparation passed nine.

Three additional tests in bsd_misc and mach failed writing their guest fixtures before reaching the persona assertions. The host refused self memory copies. These tests remain unverified. No guest checks were disabled.

A non-root JVM fixture retained menu service records and Calculator callers through 90 synthetic wallpaper starts and forwarded the expected addresses to a mock lookup. The FE 7 APK's 49 runtime list entries verified. The upgrade fixture accepted that list, rejected a modified configuration before changing ownership and skipped migration when the pins already matched. The initial fixture checked only the marker transition.

## FE 7 disk discovery

Two new host tests failed on the previous implementation. Both now pass. See [DISK-DISCOVERY.md](DISK-DISCOVERY.md) for the failure conditions, source comparison with Apple and pinned iDroid, test commands and host limitations.

- The macOS I/O registry lacked the block device ancestor required by Disk Arbitration to create disk descriptions. The corrected registry exposes that parent above disk0. This could explain the null description seen in the FE 5 filecoordinationd stack.
- Volume queries now use the prepared APFS UUIDs and the Preboot name for the Preboot and OS cryptex mounts. Clients caching old IDs may need to resolve paths again.
- The guest root and Samsung drivers are unchanged. The test did not run Apple's daemons. ControlCenter, the black background, app window creation and input still require device verification.

### FE 7 host checks

- All 17 focused iKernel tests, 22 preparation tests and 12 symbol lookup tests passed. One benchmark was ignored. The broader baseline had four unresolved memory-copy tests on this Linux host. See DISK-DISCOVERY.md for details.
- The simulated preflight passed with 13 negative cases. CPU and thermal policy tests and the return failsafe suite passed. No takeover was launched.
- The API 33 ELF check covered 16 dynamic and 11 static files. All 48 archive payloads matched the manifest sizes, modes and SHA-256 values. The signed APK passed v3 verification, certificate comparison, ZIP checks, alignment and comparison with the extracted runtime. Only iKernel, the Android preparation tool, the notice and runtime manifest differed from FE 6.
- A non-root JVM fixture staged the signed APK with a simulated root command. Fresh install, repeat verification, removal and upgrades from FE 5 and FE 6 passed. Sample guest, scratch, download and session files retained their hashes. A modified FE 6 runtime was rejected before ownership changed. These fixtures did not touch a tablet or run macOS.

## SM-X520 owner evidence from FE 5

The Dock and pointer were visible. Finger touch did not work and the pen pointer was on the opposite side. The pen reader sent its first frame. The report shows a touchscreen device but no first delivered finger frame. The brightness bridge logged Samsung touch wake, gesture and pen power operations. One UI returned with SELinux enforcing but finger input remained unavailable until the owner restarted. The responsible hardware operation has not been isolated.

WallpaperAgent entered repeatedly about once per second. ControlCenter trapped twice at 0x197ccdf4c (signal 5) and filecoordinationd faulted twice at 0x18482c260 accessing address zero (signal 11). The different process IDs show recurrence. The log lacks an individual app target failure and a confirmed memory kill. It records 8314 successful and 59 failed GPU presents. A host exit of zero after the return request does not establish a healthy guest. Leave RAM Plus unchanged for comparison.

## FE 5 crash analysis

The host lookup used the same 26B131 OS cryptex from Apple with cache UUID c208f2eb29b03d9eba5645fd90e37b16. The iKernel loader maps shared cache segments at their recorded addresses. The report's last signal 11 stack was decoded with a zero slide and the image symbol tables. No local symbol sidecar was present.

| Address | What it establishes |
| --- | --- |
| 0x18482c260 | CoreFoundation ___CF_IS_OBJC at entry. The reported failing memory address was zero. |
| 0x1846d6cc8 | CoreFoundation CFDictionaryGetValue + 0x3c. |
| 0x180e52d94 | Foundation NSFileAccessArbiter handling a disk event. The call site passes the result of DADiskCopyDescription into CFDictionaryGetValue. The crash is consistent with a missing disk description. |
| 0x180e536f8 | Foundation NSFileAccessArbiter initialization. |
| 0x197ccdf4c | ControlCenter trapped inside ChronoServices. The nearest public symbol is too distant to identify the throwing function. |

These observations locate a file-coordination failure during disk discovery. They cannot identify which disk was involved or why the description was absent. WallpaperAgent started many times but the excerpt did not include its exit reason. No Calculator or Terminal crash can be inferred from these other processes.

## FE 6 changes and host results

- The pinned iDroid kernel protects 15 core macOS service names from pressure-based eviction. The Rust port lacked those entries. FE 6 restores them on macOS, including diskarbitrationd and launchservicesd. This removes one possible source of service loss. The available log does not show that eviction caused the FE 5 failures. Other eligible processes, the One UI reserve, temperature limits and return mechanisms keep their previous policies.
- Direct cache lookup now uses the image symbol table when local symbols are absent. It warns that the nearest named symbol can be unrelated. Persistent index generation still requires full symbol data. Twelve host symbol tests passed, with one ignored benchmark. The host report fixture also resolved the supplied fault addresses against the actual 26B131 cache.

- The macOS brightness bridge skips Samsung touch, double-tap gesture and pen control writes for this profile. A simulated power-cycle test left those nodes untouched. The controller checks for a finger on the internal touchscreen on every manual confirmation. Only an on-device test can verify the Android UI and recovery.
- Absolute touch and pen invert the panel turn. A new contact can control the pointer even if the device assigns a nonzero slot. The 95 selected xnuhost tests passed, including rotation, slot ownership, pen, scanout and the Exynos pitch correction. The shell preflight passed the simulated success and 13 refusal cases.
- Launch logging now includes process exits. The report keeps app events separate from restarts of desktop agents. It asks the verified oneios-tool to name logged PC and LR addresses at slide zero, matching the fixed guest cache mappings. A synthetic cache resolved two addresses with the host version of the tool. A simulated upgrade retained guest, session and download data. Fresh installation, verification, diagnostics, tamper rejection and removal passed. APK v3 signature continuity, alignment, ZIP and all 48 runtime entries passed. The API 33 check covered 16 dynamic and 11 static ELF files.
- FE 6 does not claim a fix for the crashes, black wallpaper or missing windows. No stock driver or boot partition changes are required.

### Process test limitations

The focused macOS service protection and memory helper tests passed. The wider process test selection passed 42 tests and failed seven after allowing local sockets and subprocesses. FE 5 on the same host passed 41 and failed the identical seven tests. A small self-copy test returned ENOSYS for both process_vm_readv and process_vm_writev, which iKernel uses for guest buffers. These cases remain open on a Linux host with those calls available. They cover process statistics, termination reasons, jetsam priority, process lists, lifecycle, argument copying and waitid. The earlier sandboxed run had two additional failures which passed with the local permissions above. These host constraints do not diagnose the tablet.

## SM-X520 owner evidence from FE 4

The user reported a normal lock screen, smooth Dock animations and working external keyboard and mouse. The menu bar and wallpaper were black. Dock icons bounced without visible windows. Touch and S Pen did not work. The supplied report repeats one session. It shows the 2304×1440 desktop turned 270 degrees, linear XB24 at 5888 bytes per row, registered width 1472 and visible width 1440. The first flip used acquire and output fences. All 6871 recorded GPU presents succeeded. One interval had 43 frames in 1.01 seconds with zero drops and uneven pacing. These counters do not validate pixels or sustained 90 fps.

One UI recovered in place with SELinux enforcing after an orderly exit. The USB controller initially failed to rebind and was bound again by the later check. The audio bridge reported two underruns. Wi-Fi scanning found networks. Speaker quality, Internet access, Bluetooth, watchdog operation and sustained thermal behavior remain unverified.

## FE 5 changes and host results

- The paired configuration selects direct single-pointer touch. The SM-X520 macOS path now accepts a discovered pen in pointer mode. Tip contact clicks, hover moves and barrel plus tip gives secondary click. No pressure or tilt is exposed to macOS.
- The [pinned iDroid GPU policy](https://github.com/tiann/iDroid/blob/1a7bdada05131e92e64c99215f5cbeb6381c6528/app/src/dev/idroid/panel/Gpu.java) enables RenderBox GPU rendering on the full stock driver. FE 5 follows this on the exact tablet profile with hardware Metal, Reims and no adapter or reduced floor. Other profiles retain their previous defaults.
- FE 5 leaves the Android swappiness value in place. The existing session cgroup limit still applies where available. No RAM Plus change is required. Memory pressure is a hypothesis. The FE 4 excerpt does not establish a memory kill, GPU fault or app crash.
- The app reports selected desktop process starts, input delivery, GPU errors and guest faults. Launch tracing records executable paths in the local session log. Review reports privately. Desktop rendering and app launches remain open until a device test.
- All 94 selected Rust input, configuration, launch argument and scanout tests passed. Formatting and the simulated preflight with 13 rejection cases passed. The non-root fixture verified an FE 4 upgrade, guest and download preservation, replacement of the paired config, refusal of a tampered stage, synthetic report extraction, fresh setup, repeat verification and removal. Android installation and actual pointer alignment are pending.
- APK signature continuity, alignment, ZIP data and the runtime archive were checked. All 48 payload hashes, modes and sizes matched. The API 33 check covered 16 dynamic and 11 static ELF files.

## FE 4 display correction

The SM-X520 owner reported a normal boot screen and a scrambled desktop on an earlier build. The supplied recovery log records One UI restored in place with SELinux enforcing. It contains no guest frame dimensions or stride. One recovery does not establish repeatability or validate the guest desktop.

OneiOS documents a Samsung display issue in docs/s24-exynos.md. Some Exynos display processors advance by the registered framebuffer width times four instead of the supplied row stride. macOS previously skipped the existing correction. On the exact Wi-Fi FE profile with Exynos DRM, the host now registers padded linear AB24, XB24, AR24 and XR24 buffers at stride divided by four and keeps the visible source rectangle unchanged. The change leaves tightly packed, tiled, HDR and other formats alone. The stock driver, Reims and return safeguards are unchanged.

If a frame already has tightly packed rows or a nonzero modifier, this change cannot explain an improvement for that frame. The report now shows early buffer imports and fence status after the return log so the next test can distinguish those cases. A clean boot screen alone does not confirm desktop rendering.

## FE 4 host results

- All 76 selected display, scanout, pitch and SM-X520 tests passed with local Unix sockets enabled. The simulated KMS backend checked 1440×2304 at strides of 5760, 5888 and 6144 bytes and 2304×1440 at 9216 and 9472 bytes. The plane retained the visible width in every case. The simulated refresh rate was 90 Hz. No physical panel timing was measured.
- All 20 OneOS GPU model tests passed. The shell preflight passed one positive and 13 negative cases. The CPU cap and return failsafe suites passed, including the 55 °C return safeguard. Rust formatting passed.
- A non-root JVM fixture staged the signed APK with the real installer and helper under a simulated root command. Fresh staging, verification, removal and updates from FE 2 and FE 3 passed. The FE 3 update preserved sample guest data, downloads and configuration. It displayed a synthetic early buffer record after 100 unrelated lines and a long recovery log. A modified FE 2 runtime was refused without changing its ownership marker.
- APK v3 signature, certificate continuity, ZIP integrity and alignment passed. All 16 dynamic and 11 static ELF checks passed. The extracted archive matched the manifest and all 48 payload sizes, modes and SHA-256 values. The only changes to the FE 3 runtime are the manifest, notice, xnuhost and on-device preparation tool.

## FE 3 storage update

The preparation tool now checks for 60,000,000,000 bytes free after setup. The app uses decimal GB and rounds available space down to two decimal places. The generated shell check accepted 58,593,750 KiB and one KiB above it. It refused one KiB below, empty and malformed inputs. The full host CLI reached a download stub at the threshold and refused one KiB less. The FE 3 installer streamed the signed APK into a non-root test directory, preserved sample guest and scratch files and configuration during an FE 2 upgrade, and refused a modified runtime and a different tablet model. Fresh staging, a second verification, logs and removal passed. Passing the space check does not guarantee that extraction will finish. The 2 GiB session reserve and temperature checks are unchanged.

## Scope and compatibility

| Area | Evidence and limits |
| --- | --- |
| Identity | Strict SM-X520, gts10fewifi, Exynos 1580 match. Model, device and SoC tests pass on the host. An SM-X620, A56, cellular model, missing SoC or incomplete identity cannot select the FE profile. |
| Controller | Standalone API 33+ APK dev.onemacos.fe, target 37. The full OneOS launcher depends on authenticated TribalFS/SESL packages unavailable here. This tablet UI builds the patched OneOS model directly. It embeds the runtime and uses the pinned OneiOS root helper for staging, Apple downloads, preparation, a confirmed switch and removal. The APK itself has no network permission. Its root helper uses the network. ADB is optional for development. The owner used FE 4 and 5 on Android. FE 6 awaits testing. |
| GPU | The upstream OneiosGpuSupport.kt maps s5e8855 to IKERNEL_UNSUPPORTED and separately lists the A56. The launcher policy remains intact. The patch grants only an Unknown verdict for qualifying FE candidates with a reported Vulkan 1.3+ version. The live gate requires Reims hardware Metal success on Xclipse 540 and checks integrated GPU type, proprietary driver ID, dynamic rendering and shaderInt64. |
| Off-screen rendering | The NDK probe uses a 2304×1440 RGBA8888 Android hardware buffer, four Vulkan attachment clears, 36 readback comparisons and SYNC_FD export. It checks DRM driver names and cached panel modes and imports the first buffer FD through PRIME. No DRM master request or frame commit. This cannot prove a particular guest modifier, Metal shader correctness or scanout. Some stock drivers may reject the conservative allocation, driver or extension checks. Keep refusals for investigation. |
| Desktop | Requires an actual Exynos DSI mode at 2304×1440 or its transpose at rounded 90 Hz. The guest stays landscape with matching touch rotation. Density is an estimated 249 ppi. FE 5 selects absolute touch and pen pointer input. Host geometry tests passed. Physical timing, touch alignment and transport-specific HID results are pending. |
| Bridges | Reuses upstream Wi-Fi uplink and DNS, BT/HCI and HID paths, audio HAL and host audio, battery and thermal code. Pairing, BLE, physical speakers, sensor accuracy, guest networking and recovery each require a tablet test. |
| Safety | The ordinary switch is refused on this build. The separate manual FE session requires the exact config, 26B131 root, runtime hashes, live GPU checks and upstream safeguards. The off-screen gate also rejects an unreadable or hot battery. Watchdog, return script, volume chord and thermal policy remain intact. The owner logged an FE 4 recovery. FE 5 required a restart to restore touch. FE 6 recovery remains untested. |

The intended path is native ARM64 iKernel with Samsung's system Vulkan loader and Metal2Vulkan/Reims. The setting `ikernel-gpu-driver=off` disables the alternate driver. No RADV, Linux RadeonSI, Turnip, Gunyah or CPU emulator is deployed. The upstream loader shim is present but no alternate driver is selected. [OneLinux-FE](https://github.com/Floppa-is-cool/OneLinux-FE) and [RadeonSI-x540-Linux](https://github.com/Floppa-is-cool/RadeonSI-x540-Linux) are background for device identity and Linux graphics. Neither establishes Android Vulkan compatibility.

## Source and binary provenance

- [OneiOS](https://github.com/akshaynexus/OneiOS/tree/e0ba5e34dc81dfe7ce5e2ecfa873506e3e3ee1c6) main HEAD checked at checkout. The runtime records FE build commit e7d03910feac76d5f637328092f59e9301a59316. The public import preserves the source as separate commits with new IDs. Upstream CI templates are archived under docs/upstream-workflows to avoid triggering upstream release jobs. The app pin is a0415b96d5b37bec46780b7b9018f7fc8582954b and iDroid is 1a7bdada05131e92e64c99215f5cbeb6381c6528. Two app patches are supplied separately inside fe/ so the original pin is preserved.
- Built xnuhost, ikernel, ikernel-gpuhost, x520, the controller and Linux tool locally. FE 7 rebuilds iKernel, the controller and the on-device Android tool. The FE configuration, guest components, Reims and GPU host are unchanged from FE 6. The repository's release-guest-pin.txt selects v0.1.125 at b269eeb897e6b9f3349a8d9006e8006ba5cc41b2. The release archive SHA-256 and 195 manifest entries were checked. It supplies libreims_vgpu.so, the macOS Reims wire-v3 bundle, iDroidAudio, DNS and input guest helpers and support binaries. The guest and Reims binaries were reused from this pin. The source replay is an independent compatibility check.
- [iDroid PR 3006](https://github.com/tiann/iDroid/pull/3006) merged at 3ed87ac6a5e9e18fabff9c35686ec73f018e0de1. The copied-chunk CPU cache patch appears once. Replayed 55 iDroid, 28 GPU host and 3 userland patches on Reims 3b899cbdf39314775630789ea9969b660c89e82a after Android preparation. Resulting tree 03b3a67efdb57f771353b12060b0bf53378758cc. No duplicate fix. The reported FE+ Safari 22–27 to 30 fps change is external evidence only.
- The four MacBookAir10,1 members were downloaded privately from the [Apple 26B131 IPSW](https://updates.cdn-apple.com/2026FallFCS/c202a724-db7e-4d56-917b-110aa0226507/UniversalMac_27.2.1_26B131_Restore.ipsw) using the URLs and selection in prepare_macos.rs. Direct remotezip access stalled in this environment. HTTPS range requests supplied the ZIP directory and data for OneiOS remotezip processing. Independent length, CRC-32 and SHA-256 checks matched. APPLE-INPUTS.sha256 contains local measurements, not Apple signatures. No Apple images or prepared root are distributed. The FE 5 report shows a prepared root passing the runtime check.
- Retained upstream credits and licenses. Signed locally for testing. APK signing certificate SHA-256 is `fca10c0b56d61be3a995e2fe28e930c1572d3b1e620a72b1cacb446b62fae441`. Check the file hashes in SHA256SUMS separately.

## Earlier host baseline

| Check | Result |
| --- | --- |
| Kotlin model and shell gate | 20 JUnit tests passed after applying the archived patch. One simulated pass and 13 rejection cases passed, including bad hashes, mismatched GPU, missing readiness, thermal limit, timeout and pixel failure. |
| Rust host and bridge tests | 340 bridge and 896 xnuhost tests initially passed. Two audio tests and one camera test failed under load, then passed in isolated reruns. Six ignored tests in those runs. Three focused display and config tests passed after the final changes. Runtime formatting checked. |
| GPU host | 129 library, 14 executable and 2 integration tests passed. The separately enabled wire test passed against the replayed headers. |
| Safety and preparation | CPU cap, macOS root and return failsafe shell fixtures passed. All 9 selected prepare_macos tests and 22 package tests passed. No live takeover or emulator boot. |
| Distribution | ELF API 33 validation passed for 16 dynamic and 11 static executables or libraries. APK v3 signature, alignment, ZIP and embedded pairing hashes verified. Zstd, extracted tool hashes, 48 runtime payload sizes, modes, hashes and the runtime manifest hash verified. The real installer and root helper staged the package through a simulated adb transport into an isolated non-root fixture. The ordered list matched. The FE 2 JVM installer also streamed the signed APK into a non-root fixture. Interrupted setup recovery, repeat verification, log access, removal, refusal of an FE+, an unrelated stage and a modified switch passed. No Android UI, su manager, guest download on a tablet or physical session was exercised. |

These are targeted tests. No complete device suite ran. Preserve the preflight output and Android build fingerprint with each hardware result.

## FE 8 test APK

See [FE8.md](FE8.md) for installation, recovery and the build record. This local build is **not booted**. Its Android package and test certificate are distinct from FE 7. Both apps use a single verified runtime directory. The kernel, NOTICE and runtime manifest are the only changed files in the staged runtime.

- The release ARM64 kernel compiled. API 33 ELF validation covered 16 dynamic files and 11 static files without failures. The standalone runtime archive matched all 49 hashes and all manifest sizes and modes.
- The APK passed v3 signature verification, ZIP integrity and alignment checks. Its launcher is dev.onemacos.fe.Preflight in package dev.onemacos.fe.trial8.
- A non-root JVM test ran Stage.install against the signed APK with a simulated root launcher and the bundled helper's ONEIOS_TEST_ROOT mode. It rejected a modified FE 7 configuration before migration, staged FE 8, verified a repeated install, restored FE 7 and verified a repeated restore. The restored runtime matched the published FE 7 files byte for byte. Sample guest, scratch, downloads and session files retained their hashes throughout.
- No tablet takeover, GPU probe or app window test ran on this host. Check the desktop and both input methods on the SM-X520 before drawing conclusions about the original symptom.
