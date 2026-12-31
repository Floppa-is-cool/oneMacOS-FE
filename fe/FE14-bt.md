# FE14 Bluetooth on SM-X520

**Experimental, unbooted.** Bluetooth still failed in the latest tablet report. We do not yet know whether this guest launched its daemon, chose H4 or reached the controller. An AIDL probe and a listening socket precede all three steps. The first accepted guest connection starts the HAL.

## What changed

- The [Mac preparation code](../tools/oneios-tool/crates/oneios-fwprep/src/macos/fe_bluetooth.rs) keeps FE13’s one launch attempt, throttle, custom job protection, audio plugin check and rollback. It still accepts an ARM64 Mac executable without iOS marker strings. A framework can supply the transport. iKernel offers `BT_HCI_TRANSPORT=H4:POSIX` to `bluetoothd` when the socket exists. That alone cannot establish what this macOS build uses.
- The [Darwin calls](../runtime/ikernel/src/bsd.rs) used to report a character device before open and a socket after open. They now preserve the serial device identity for `fstat` and `F_GETPATH` across duplication, and discard that identity on replacement. The three serial aliases keep distinct device numbers. PF_SYSTEM controls retain their socket type.
- The [H4 transport](../runtime/ikernel/src/bt.rs) checks the socket file type before publishing. Both UART controls return a missing-provider error when unavailable. The legacy lookup previously fell through to an inert generic control. A failed send now closes the entire proxy so a half-closed client can release the HAL.
- The [host bridge](../runtime/xnuhost/src/ikernel_host/bt_link.rs) records startup stages and the first occurrence of each HCI milestone per peer. It omits addresses, keys and advertising contents. A successful command write and a controller event forwarded to the socket are separate observations. The former `init ok` message counted 32 commands and is now called `command threshold`.

The [OneiOS duplicate filter change](https://github.com/akshaynexus/OneiOS/commit/5e03db0206b035f6a3943a83d2c07e78678f959d) is already present. It applies once scanning begins. The existing Samsung AIDL backend, reset on connection and shutdown, and disabled audio plugin remain unchanged.

## Manual checks

1. Record the Android firmware and macOS build privately. Check the preflight verdict for `FE Bluetooth job one boot attempt`. After a manually confirmed session starts, look for `enter_image` for `/usr/sbin/bluetoothd` and any exit status. End the test if the daemon repeatedly exits.
2. Record UART or Skywalk lookup, connection or serial open, transport errors, `peer accepted`, `HAL initialized` and `controller ready`. Look for a guest command, a guest Reset completion and a version reply. The bridge’s own Reset must remain separate from guest commands.
3. Use a known BLE-only accessory. Check for scan requests and advertisements. Confirm the intended device appears in macOS, pair it, test input, then power cycle the accessory and retest. Record link and encryption separately.
4. Repeat with a Classic keyboard or mouse in Classic mode. Check inquiry, result, connection and secure simple pairing separately. Verify actual input and reconnection without USB. A radio event by itself cannot identify the accessory or prove pairing.
5. Hold both volume keys for three seconds to return to Android. Confirm One UI Bluetooth and the accessory work again. Stop testing if recovery fails. Share only redacted excerpts.

## Host checks

The 23 iKernel tests and 10 host bridge tests passed. They exercise local sockets, Darwin descriptor metadata, H4 framing, simulated controller events, cancellation, reset and reconnection. A direct host check of guest memory copy-out returned `EFAULT`. The descriptor regression therefore checks the actual metadata conversion and alias path before copy-out. Guest memory delivery, the installed Mac daemon, the radio and Android recovery still need a device test.

```sh
cargo test --locked --manifest-path runtime/ikernel/Cargo.toml --bin ikernel -- bt::tests bt_serial_stat --test-threads=1
cargo test --locked --manifest-path runtime/Cargo.toml -p xnuhost --lib -- ikernel_host::bt_link --test-threads=1
```
