# FE16 performance on SM-X520

## Physical evidence from FE15

The tablet recorded 9,172 successful GPU presents, zero failed presents and zero software IDFB publications in the final sample. KMS windows included 9 frames in 1.01 seconds and 62 in 1.00 second. The last 2.30-second interval overlaps desktop shutdown. Neither that interval nor the 90 Hz display mode measures continuous scrolling performance.

After System Settings exited, iKernel reported 546,360 kB available out of 7,839,696 kB. About one second later it reported eight extension terminations against one reading of 793,344 kB. These included Bluetooth and WallpaperAerialsExtension. The Bluetooth settings pane and the Bluetooth daemon are separate processes. The pressure events occurred over 100 seconds before the last timing windows. The supplied excerpt cannot attribute those later pauses to memory pressure.

## Memory pressure

FE15 could act on one stale memory sample for an entire group, even after reclaiming enough memory. On a non-emergency Mac pass, FE16 rechecks Linux MemAvailable between successful terminations before proceeding to another eligible target. If available memory reaches the existing 12% cutoff it stops. If the Android reserve recovers first, it stops before the reserve-only tiers. A failed refresh retains the last valid reading. The log may include `jetsam: batch recovered after` with a count and available kB.

For equally ranked interactive candidates, FE16 prefers the longest suspended processes and leaves active desktop providers last. It checks that a suspended process has remained suspended before acting. Closing Settings alone does not establish that a pane is idle. No new application becomes eligible. The existing cooldown, emergency path below 6%, return reserve and upper limits of eight or sixteen remain in force. A termination is asynchronous, so all eight may still be necessary. There is no waiting for memory in the frame path.

## App scheduling

The FE15 paths for System Settings, TextEdit, App Store, Safari, Finder and Dock fell through to the generic process tier. Both the initial thread and the worker scheduler now recognize the same Mac application paths. The executable must match its top-level bundle in the Mac system applications directory, Utilities or the preboot app cryptex. Only the exact Finder and Dock main programs qualify under CoreServices. Extension processes, nested helpers and XPC services do not gain that tier through their parent.

The existing application policy requests normal CFS nice -4 for interactive work and leaves background work at lower priority. The newly matched Mac executables retain their zero utilization floor. The compositor keeps its nice -8 request. Existing realtime rules, CPU limits, thermal protection and rendering backends remain intact.

[iDroid #5965](https://github.com/tiann/iDroid/pull/5965) sets utilization clamps around fork and exec for 50 and 300 ms, checks expiry on guest traps, and guards thread creation against inheriting the clamp. In FE, xnuhost deliberately drops CAP_SYS_NICE from the iKernel tree, so Android can refuse those clamps. FE16 instead uses a scheduling hint scoped to the synchronous shared cache and executable mapping calls. Only an eligible Mac app whose main thread already reads back as SCHED_OTHER nice -4 requests nice -6. It gives that hint back immediately after mapping, including on an error, before guest thread startup or a suspended launch. There is no timer, extra thread, forced frequency, affinity change or new work on the guest trap path.

Match `ikernel: FE launch pid` with the corresponding `enter_image` PID. The fields `setup_us` and `cpu_us` measure elapsed and calling-thread CPU microseconds from scheduler selection through dyld mapping, before any suspended-start wait. A clock failure gives -1. Measure tap to first usable window separately on both builds. A shorter setup time alone cannot establish that the application opened sooner. A `restored` hint means the restore syscall succeeded, `skipped` means the precondition or request failed, and `changed` leaves an intervening scheduler decision intact. Treat `failed` as a regression requiring investigation of the restore path.

## Verification

Run the Linux fixtures from the repository root.

```sh
cargo test --locked --manifest-path runtime/ikernel/Cargo.toml --bin ikernel -- macos_jetsam jetsam_orders repeated_pressure mac_keeps_the_wallpaper webkit_helpers macos_session_daemons protected_and_meminfo_helpers proc::memory::idle_tests:: proc::retention::tests:: --test-threads=1
cargo test --locked --manifest-path runtime/ikernel/Cargo.toml --bin ikernel -- macos_system_apps macos_launch_hint window_server_uses ui_sched_tier ui_sched_mismatch ui_sched_readback process_tier_classification qos_nice_protects a_policy_moves pending_queue_prioritizes only_host_helpers realtime_band --test-threads=1
```

On the Linux host, the memory group passed 13 tests and the scheduling group passed 12. The launch hint fixtures supply simulated scheduler responses, including refusal and a mid-launch priority change. The Linux readback test covers the normal default scheduler. None establish the policy applied on Samsung firmware or a frame-rate gain.

For a physical comparison, keep the 2304 × 1440 configuration and use the same refresh mode, content, temperature range and brightness. Time cold and warm starts of TextEdit and Safari separately. Measure equal-duration Finder window movement and scrolling before and after visiting the Bluetooth, Displays and Wallpaper panes. Check that the open pane and desktop remain usable. Compare pressure counts, available memory, guest WindowServer completions, GPU execution, placement latency, KMS intervals and thermal state separately. Exclude startup, idle and shutdown when comparing active frame intervals. Verify return to One UI. FE16 has not been booted here.
