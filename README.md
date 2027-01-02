# OneMacOS FE19 Test · Mayo

**Experimental, host checked and unbooted on the Samsung Galaxy Tab S10 FE Wi-Fi (SM-X520).** No tablet performance measurements or physical recovery tests were performed for FE19.

[Download the signed APK](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/refs/heads/downloads/fe19/OneMacOS-FE-19-Test.apk) · [SHA-256 checksums](SHA256SUMS-FE19) · [Source archive](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/refs/heads/downloads/fe19/OneMacOS-FE-19-source.tar.zst) · [Source commit](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/632c529c6ad534379412e17f03024c1feb557ab1) · [Build guide](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/632c529c6ad534379412e17f03024c1feb557ab1/fe/FE19-build.md) · [Installation, recovery and test plan](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/632c529c6ad534379412e17f03024c1feb557ab1/fe/FE19.md)

## Changes from FE18

* [GPU communication](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/632c529c6ad534379412e17f03024c1feb557ab1/fe/FE19-rpc.md) uses shared memory for Reims command batches from 1,024 to 4,096 bytes. A maximum-size batch sends a 176-byte socket request instead of 4,272 bytes after setup. This measures packet size only. The host still takes a private copy and validates every record. A refused setup falls back to inline calls. Uncertain submissions are never replayed.
* [Frame pacing](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/632c529c6ad534379412e17f03024c1feb557ab1/fe/FE19-pacing.md) removes a possible 8 ms delay on an already-signaled fence after a busy KMS flip. It keeps acquire and release fences and measures both sides of frame receipt during drag and scroll.
* [Managed Wi-Fi](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/632c529c6ad534379412e17f03024c1feb557ab1/fe/FE19-wifi.md) can reselect after 3 and 6 seconds when a temporarily missing access point returns. The existing limit of three selections and the 20-second recovery deadline remain. A queued late completion cannot start DHCP after expiry. Address, route and DNS checks repeat every three minutes.

The native 2304 × 1440 desktop, 90 Hz target, FE18 orientation and inverse digitizer mapping, Samsung Vulkan, Reims and direct DRM/KMS are retained. The guest, vendor libraries, recovery scripts and thermal controls are unchanged. Bluetooth and App Store behavior remain unresolved.

## Install

Version `0.1.125-fe19`, code 19, package `dev.onemacos.fe.trial14`. This updates FE18 and FE14–16. Close all other controllers, including FE17, before touching the shared runtime. Save work and back up guest files. Select **Set up and check GPU**, then **Run full preflight**. Use the existing guest. Start a session manually only after preflight passes. To return to Android hold **both volume keys for three seconds**. The app includes the FE7 runtime recovery option. Read the [full checklist](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/632c529c6ad534379412e17f03024c1feb557ab1/fe/FE19.md) before switching.

```text
Source revision    632c529c6ad534379412e17f03024c1feb557ab1
FE18 parent        06814ace97c7b73864fba87e29abf8c1417f3c1d
APK SHA-256        8f1cfb4e5f64a48f8d570ecb6af50853aba604c74e5315b3fac9a803dee6cd2d
Source SHA-256     4f266dfc6f073e2c591fd4e4df9db9bb7ac9f57647bda207b2b81ab5ccb21ce3
Certificate SHA-256 7cfcb8844029428b4496f2709406dc2910dae6b3ef5c092856fbb04e5e0e87d4
```

The source archive includes the pinned OneOS model and iDroid trees. The build reuses unchanged dependencies from the checksum-pinned FE18 APK, including Reims. The private test key and macOS image are excluded. Local rebuilds use a separate signing key.

## Host results

| Check | Result |
| --- | --- |
| Focused Linux tests | 578 passed across xnuhost (216), radio bridges (94), guest preparation (42), GPU host (149) and iKernel (77). Three ignored tests cover two benchmarks and an external header comparison. |
| Separate overlapping KMS and motion filter | 73 passed with a simulated display backend. |
| Controller | Launcher at five sizes, relay, report filtering, preflight, service policy, thermal protection and return failsafes passed. |
| ARM64 package | Built xnuhost, iKernel and GPU host. Checked ELF dependencies, manifest, APK v3 signature, certificate continuity, zip alignment, archive integrity and embedded source revision. The build warned about the optional drm2kgsl renderer. The SM-X520 profile uses the separate iKernel Reims host. |
| Upgrade fixtures | FE13, FE16, FE17 and FE18 to FE19 passed. Signed runtime lists, modified configuration refusal, guest sentinel preservation and FE7 marker rollback passed on the host. |
| Wider iKernel filter | 82 passed and 11 failed on both FE19 and a separate FE18 checkout on this host. Identical failure names appear below. These guest memory and network cases remain unverified. |

<details><summary>Matching failures in both builds</summary>

```text
bsd_if::tests::batch_scan_ioctl_ends_an_empty_list_only_on_wifi
bsd_if::tests::interface_ioctls_report_link_addresses
bsd_net::tests::bound_interface_options_report_and_clear_ipv4_and_ipv6_scope
bsd_net::tests::necp_ipv6_flags_flow_sampling_and_advisory_sol_socket_options
bsd_net::tests::netsrc_libinfo_query_queues_the_selected_source
bsd_net::tests::resolve4_short_circuits_ipv4_literal_and_global_ipv6_probe_preserves_errors
wifi::tests::channel_queries_pad_valid_tails_and_fault_on_inaccessible_tails
wifi::tests::event_filter_packets_and_readback_do_not_outlive_close
wifi::tests::guest_faults_reach_apple80211_and_event_callers
wifi::tests::guest_power_switch_validates_payload_masks_off_state_and_tracks_host_radio
wifi::tests::ios27_bsd_directed_scan_selects_a_wpa2_candidate_before_join
```
</details>

## Physical testing still needed

Finger touch was confirmed on FE15. Its lease and routing snapshot at 180 seconds did not establish continuous access to fresh sites. Compare FE18 and FE19 using matched active movement windows, temperature and refresh mode. Check finger and S Pen corners, audio, Bluetooth Classic and BLE, fresh HTTPS pages through six minutes, hotspot interruption and reconnection, and One UI recovery with SELinux enforcing. Share only redacted results. No takeover was started here.

[Previous FE18 build](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/downloads/fe18)
