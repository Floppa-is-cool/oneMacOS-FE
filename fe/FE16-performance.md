# FE16 performance on SM-X520

## Physical evidence from FE15

The tablet recorded 9,172 successful GPU presents, zero failed presents and zero software IDFB publications in the final sample. KMS windows included 9 frames in 1.01 seconds and 62 in 1.00 second. The last 2.30-second interval overlaps desktop shutdown. Neither that interval nor the 90 Hz display mode measures continuous scrolling performance.

After System Settings exited, iKernel reported 546,360 kB available out of 7,839,696 kB. About one second later it reported eight extension terminations against one reading of 793,344 kB. These included Bluetooth and WallpaperAerialsExtension. The Bluetooth settings pane and the Bluetooth daemon are separate processes. The pressure events occurred over 100 seconds before the last timing windows. The supplied excerpt cannot attribute those later pauses to memory pressure.

## Memory pressure

FE15 could act on one stale memory sample for an entire group, even after reclaiming enough memory. On a non-emergency Mac pass, FE16 rechecks Linux MemAvailable between successful terminations before proceeding to another eligible target. If available memory reaches the existing 12% cutoff it stops. If the Android reserve recovers first, it stops before the reserve-only tiers. A failed refresh retains the last valid reading. The log may include `jetsam: batch recovered after` with a count and available kB.

For equally ranked interactive candidates, FE16 prefers the longest suspended processes and leaves active desktop providers last. It checks that a suspended process has remained suspended before acting. Closing Settings alone does not establish that a pane is idle. No new application becomes eligible. The existing cooldown, emergency path below 6%, return reserve and upper limits of eight or sixteen remain in force. A termination is asynchronous, so all eight may still be necessary. There is no waiting for memory in the frame path.

## Verification

Run the Linux fixtures from the repository root.

```sh
cargo test --locked --manifest-path runtime/ikernel/Cargo.toml --bin ikernel -- macos_jetsam jetsam_orders repeated_pressure mac_keeps_the_wallpaper webkit_helpers macos_session_daemons protected_and_meminfo_helpers proc::memory::idle_tests:: proc::retention::tests:: --test-threads=1
```

For a physical comparison, keep the 2304 × 1440 configuration and use the same content, temperature range and brightness. Measure equal-duration Finder window movement and scrolling before and after visiting the Bluetooth, Displays and Wallpaper panes. Check that the open pane and desktop remain usable. Compare pressure counts, available memory, guest WindowServer completions, GPU execution, placement latency, KMS intervals and thermal state separately. Exclude startup, idle and shutdown when comparing active frame intervals. Verify return to One UI. FE16 has not been booted here.
