# FE 10 investigation on the Galaxy Tab S10 FE Wi-Fi

The SM-X520 lost finger input and internet access in macOS, Bluetooth pairing was unavailable and the desktop lagged. **Start with the lifetime of the Android helper shared by Wi-Fi and touch.** Bluetooth has a separate startup blocker. For graphics, measure the gaps before each frame reaches the display queue.

This report covers [FE 10](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/v0.1.125-fe10), runtime `01af3901c7ce`, and the [tablet observations](../HANDOVER.md#fe-10-tablet-result). It documents open problems. No new build was tested on hardware.

## Wi-Fi and touch share a startup dependency

[Stage.java](android/Stage.java#L221-L246) starts a separate root process before the switch. [The helper](../tools/oneios-tool/crates/oneios-fwprep/src/fe_session.rs#L14-L60) opens the touchscreen read-only and waits up to 60 seconds for the runtime to collect a one-time network request. It can signal readiness even if opening the digitizer failed. [The runtime](../runtime/xnuhost/src/ikernel_host/bridge.rs#L474-L482) starts its input reader before collecting the request.

The [OneOS launcher](https://github.com/akshaynexus/OneOS/blob/a0415b96d5b37bec46780b7b9018f7fc8582954b/app-android/app/src/full/assets/root/oneios_root.sh#L2941-L2954) and [switch script](../runtime/scripts/oneios_switch.sh#L3278-L3293) take steps to move out of the launching app's cgroup. The helper has no equivalent step of its own. Its actual cgroup depends on the root manager. If it exits early, the touchscreen hold ends and the network request is lost. The runtime [returns silently](../runtime/xnuhost/src/ikernel_host/net_uplink.rs#L309-L348) on a failed connection or peer check.

**Unconfirmed on this tablet.** The report does not establish that the helper exited early. The [report filter](android/Stage.java#L277-L286) sorts and deduplicates selected lines, so a missing join result is inconclusive. An early exit could defeat FE 10's workaround. Finger input already failed on FE 9, before this helper existed.

**First check.** Reproduce the handoff with synthetic data during launcher teardown. Verify the helper survives until the native reader opens, the socket is visible in the runtime mount namespace, and the request arrives exactly once. Cover offline startup, timeout and failed peer checks. Keep root peer validation and exclude credentials and network identifiers from reports.

## Wi-Fi security selection

Scans found three to five networks. The only reported publication was `primary=none nameservers=0`, an expected initial state after Android disconnects. The startup choice, association and DHCP result remain unknown.

There is a separate **WPA3-only compatibility issue**. The [join request](../runtime/xnuhost/src/ikernel_host/net_uplink.rs#L3399-L3421) selects automatic security. The [worker](../runtime/xnuhost/src/ikernel_host/net_uplink.rs#L4393-L4424) uses scan results if available. With an empty cache, the [supplicant planner](../runtime/bridges/wifi/supplicant.rs#L228-L278) chooses WPA2-PSK for a passphrase. A WPA3-only access point requires SAE. The tablet's network security mode is unknown.

Compare a cold join with a join after scanning on WPA2, mixed WPA2/WPA3 and WPA3-only networks. Verify association, lease, default route, DNS and HTTPS, then repeat HTTPS after three minutes.

## Finger input before rotation

The Android controller requires a [physical finger tap](android/Preflight.java#L260-L271) before takeover. FE 10 opened the touchscreen and delivered S Pen input. The [first input section](android/Stage.java#L332-L334) showed no finger contact. Its search covers only the first 16 MiB. The [reader](../runtime/xnuhost/src/ikernel_host/touch.rs#L1408-L1427) records a tracking ID before rotation and guest delivery. The host input reader, brightness bridge and FE profile were unchanged from the FE 7 baseline through FE 9.

[Samsung phone observations](../runtime/bridges/brightness/README.md#the-touch-ic-follows-the-display) describe a touchscreen controller staying asleep after display blanking. The [SM-X520 profile](../runtime/xnuhost/src/ikernel_host/run.rs#L883) deliberately leaves the digitizers passive. Holding an input descriptor open alone cannot establish that the controller is awake.

**Check without power writes.** Compare controller state and incoming tracking IDs across the display handoff. If IDs arrive, follow the first frame to the guest. If they stop, check controller sleep and reader lifetime first. Test a finger drag before pen use and verify Android touch after return. FE 5 once required a restart to restore touch. Preserve passive input and both hardware recovery paths.

## GPU and frame timing

The tablet uses Xclipse 540. The [interactive GPU boost code](../runtime/xnuhost/src/ikernel_host/kgsl_boost.rs#L963-L998) probes Qualcomm KGSL controls. With no usable KGSL floor it can keep CPU scheduling hints active through [NullSysfs](../runtime/xnuhost/src/ikernel_host/kgsl_boost.rs#L303-L341). That path has no GPU busy reading and performs no GPU clock write. The [hold released message](../runtime/xnuhost/src/ikernel_host/kgsl_boost.rs#L640-L642) can still appear with index zero. Actual Xclipse clocks during lag remain unknown.

| FE 10 measurement | Result |
| --- | --- |
| Final three panel samples | 28 frames in 3.30 seconds, about 8.5 FPS |
| Peak gaps between incoming swaps in those samples | 421.7, 246.4 and 304.1 ms |
| Largest reported queue and present times in those samples | 0.536 ms and 14.337 ms |
| Panel drops and release waits in those samples | 0 and 0 |
| Cumulative successful GPU presents | 9,618 of 9,618 attempts |

[SwapEnd](../runtime/ikernel/src/iokit.rs#L5043-L5048) measures spacing between submissions. The 421.7 ms gap is distinct from the time spent presenting a frame. The late samples cannot establish sustained scrolling speed or isolate the cause. The CPU copy optimization can be skipped during direct GPU presentation.

Compare the same scrolling gesture across builds. Align WindowServer submissions, GPU completions and [KMS commit times](../runtime/ikernel-gpuhost/src/scanout.rs#L411-L454). Correlate long gaps with available read-only Xclipse clock and utilization data. Keep Samsung Vulkan, thermal limits and Android recovery intact.

## Bluetooth startup

[Mac preparation](../tools/oneios-tool/crates/oneios-fwprep/src/macos.rs#L927-L944) disables `com.apple.bluetoothd`. The [audio plugin](../tools/oneios-tool/crates/oneios-fwprep/src/macos.rs#L1239) was disabled to avoid repeated daemon retries. The Android [AIDL bridge](../runtime/xnuhost/src/ikernel_host/bt_link.rs#L444) waits for a guest client before opening the controller. A listening socket and BLE queue prioritization cannot supply the missing daemon.

Verify the Mac guest transport and daemon dependencies before re-enabling jobs. Require controller readiness, discovery, pairing and reconnection without a retry loop.

## Host verification

147 selected xnuhost tests passed across touch, GPU boost policy, network uplink, Bluetooth and scanout with local Unix sockets available. The tests exercise simulated links and input handling. They do not reproduce the Samsung hardware, Android process teardown or Mac desktop workload. See the [original build limitations](FE10.md#build-and-verification) for three separate network tests that failed on the host.
