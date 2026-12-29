# OneMacOS-FE 0.1.125-fe4 | Compatibility report

**FE 4 is host-tested only. No tablet attached. FE 4 was not booted.** Follow HARDWARE.md for the staged test and rollback. The APK includes the matching ARM64 runtime. Takeover requires manual confirmation.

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
| Controller | Standalone API 33+ APK dev.onemacos.fe, target 37. The full OneOS launcher depends on authenticated TribalFS/SESL packages unavailable here. This tablet UI builds the patched OneOS model directly. It embeds the runtime and uses the pinned OneiOS root helper for staging, Apple downloads, preparation, a confirmed switch and removal. The APK itself has no network permission. Its root helper uses the network. ADB is optional for development. APK installation and UI are untested on Android. |
| GPU | The upstream OneiosGpuSupport.kt maps s5e8855 to IKERNEL_UNSUPPORTED and separately lists the A56. The launcher policy remains intact. The patch grants only an Unknown verdict for qualifying FE candidates with a reported Vulkan 1.3+ version. The live gate requires Reims hardware Metal success on Xclipse 540 and checks integrated GPU type, proprietary driver ID, dynamic rendering and shaderInt64. |
| Off-screen rendering | The NDK probe uses a 2304×1440 RGBA8888 Android hardware buffer, four Vulkan attachment clears, 36 readback comparisons and SYNC_FD export. It checks DRM driver names and cached panel modes and imports the first buffer FD through PRIME. No DRM master request or frame commit. This cannot prove a particular guest modifier, Metal shader correctness or scanout. Some stock drivers may reject the conservative allocation, driver or extension checks. Keep refusals for investigation. |
| Desktop | Requires an actual Exynos DSI mode at 2304×1440 or its transpose at rounded 90 Hz. The guest stays landscape with matching touch rotation. Density is an estimated 249 ppi. The default touch mode is a relative trackpad. Host geometry tests passed. Actual panel timing, orientation and USB/Bluetooth input are pending. |
| Bridges | Reuses upstream Wi-Fi uplink and DNS, BT/HCI and HID paths, audio HAL and host audio, battery and thermal code. Pairing, BLE, physical speakers, sensor accuracy, guest networking and recovery each require a tablet test. |
| Safety | The ordinary switch is refused on this build. The separate manual FE session requires the exact config, 26B131 root, runtime hashes, live GPU checks and upstream safeguards. The off-screen gate also rejects an unreadable or hot battery. Watchdog, return script, volume chord and thermal policy remain intact. One earlier recovery was logged. FE 4 recovery remains untested. |

The intended path is native ARM64 iKernel with Samsung's system Vulkan loader and Metal2Vulkan/Reims. The setting `ikernel-gpu-driver=off` disables the alternate driver. No RADV, Linux RadeonSI, Turnip, Gunyah or CPU emulator is deployed. The upstream loader shim is present but no alternate driver is selected. [OneLinux-FE](https://github.com/Floppa-is-cool/OneLinux-FE) and [RadeonSI-x540-Linux](https://github.com/Floppa-is-cool/RadeonSI-x540-Linux) are background for device identity and Linux graphics. Neither establishes Android Vulkan compatibility.

## Source and binary provenance

- [OneiOS](https://github.com/akshaynexus/OneiOS/tree/e0ba5e34dc81dfe7ce5e2ecfa873506e3e3ee1c6) main HEAD checked at checkout. The runtime records FE build commit fad374ec3f0b7b0562a46cd99bc6032a1c9e2fc3. The public import preserves the source as separate commits with new IDs. Upstream CI templates are archived under docs/upstream-workflows to avoid triggering upstream release jobs. The app pin is a0415b96d5b37bec46780b7b9018f7fc8582954b and iDroid is 1a7bdada05131e92e64c99215f5cbeb6381c6528. Two app patches are supplied separately inside fe/ so the original pin is preserved.
- Built xnuhost, ikernel, ikernel-gpuhost, x520, the controller and Linux tool locally. FE 4 rebuilds xnuhost, the controller and the on-device Android tool. Other runtime components are unchanged from FE 3. The repository's release-guest-pin.txt selects v0.1.125 at b269eeb897e6b9f3349a8d9006e8006ba5cc41b2. The release archive SHA-256 and 195 manifest entries were checked. It supplies libreims_vgpu.so, the macOS Reims wire-v3 bundle, iDroidAudio, DNS and input guest helpers and support binaries. The guest and Reims binaries were reused from this pin. The source replay is an independent compatibility check.
- [iDroid PR 3006](https://github.com/tiann/iDroid/pull/3006) merged at 3ed87ac6a5e9e18fabff9c35686ec73f018e0de1. The copied-chunk CPU cache patch appears once. Replayed 55 iDroid, 28 GPU host and 3 userland patches on Reims 3b899cbdf39314775630789ea9969b660c89e82a after Android preparation. Resulting tree 03b3a67efdb57f771353b12060b0bf53378758cc. No duplicate fix. The reported FE+ Safari 22–27 to 30 fps change is external evidence only.
- The four MacBookAir10,1 members were downloaded privately from the [Apple 26B131 IPSW](https://updates.cdn-apple.com/2026FallFCS/c202a724-db7e-4d56-917b-110aa0226507/UniversalMac_27.2.1_26B131_Restore.ipsw) using the URLs and selection in prepare_macos.rs. Direct remotezip access stalled in this environment. HTTPS range requests supplied the ZIP directory and data for OneiOS remotezip processing. Independent length, CRC-32 and SHA-256 checks matched. APPLE-INPUTS.sha256 contains local measurements, not Apple signatures. No Apple images or prepared root are distributed. On-device fwprep and native root validation are pending.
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
