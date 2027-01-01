# FE15 macOS Bluetooth discovery

**Experimental, unbooted on SM-X520.** On FE14 the tablet reported a Samsung AIDL HAL, an H4 listener and entry into `/usr/sbin/bluetoothd`. The report recorded no UART or Skywalk lookup, serial open or accepted H4 peer. The listener opens the radio lazily, so the log does not establish that the guest reached controller initialization. It cannot identify which transport the installed Mac daemon requires.

## What changed

The [Mac registry importer](../tools/oneios-tool/crates/oneios-fwprep/src/macos.rs) keeps raw device tree entries in the IODeviceTree plane. FE14 could update the properties on an imported Bluetooth node while leaving it a generic service. It also offered H4 device paths without publishing a serial client for discovery. The [FE15 registry overlay](../runtime/ikernel/src/iokit/mac_bt.rs) runs in memory when the Mac guest has a Bluetooth bridge socket.

- A generic Bluetooth tree descriptor gains its platform-device type and IOService membership. The Bluetooth address in the chosen node agrees with the bridge's transport address, including its existing fallback when the vendor address is unavailable. The report omits the address.
- An `IOSerialBSDClient` exposes the H4 callout and dial-in paths under the existing Bluetooth module. The new `/dev/tty.bluetooth` alias is Mac-only. Both paths use the same H4 proxy and peer checks. The matching keys follow Apple's [IOSerialKeys.h](https://github.com/apple-oss-distributions/IOSerialFamily/blob/1c12ee3d9ec665bb53d0151644408d25e54fe012/IOSerialFamily.kmodproj/IOSerialKeys.h) and [IOSerialBSDClient](https://github.com/apple-oss-distributions/IOSerialFamily/blob/1c12ee3d9ec665bb53d0151644408d25e54fe012/IOSerialFamily.kmodproj/IOSerialBSDClient.cpp).
- The existing AIDL backend, one-shot daemon job and audio safeguards stay in place. The code creates no HCI controller service, firmware identity or paired device. A Mac client requiring a different controller API could still fail to open this transport.

## Interpreting the next report

1. After daemon image entry, `H4 offered` means the first matching environment value was H4:POSIX before entering guest code. `H4 unavailable` means it was missing or different. Only an open or a control lookup shows transport use.
2. On the first registry matching query, `registry ready` indicates that the serial endpoint is visible. `probe … hit` or `miss` records a matching query or property lookup by the daemon. A hit reflects the whole query. A controller miss followed by no UART, Skywalk or serial attempt is important evidence. A wake descriptor open alone does not reach HCI.
3. Check `peer accepted`, HAL initialization, controller readiness and a guest command and reply separately. Test a known BLE device and a Classic keyboard or mouse independently. Confirm discovery in macOS, pair, verify input, power-cycle the accessory and reconnect. Check Android Bluetooth on return.

## Host checks

The following Linux tests passed 27 of 27 with local sockets enabled. They exercise imported and missing registry entries, serial discovery, alias scope, descriptor metadata before guest copy-out, H4 framing and simulated traffic. No physical radio or installed Mac daemon ran here.

```sh
cargo test --locked --manifest-path runtime/ikernel/Cargo.toml --bin ikernel -- \
    bt::tests:: bt_serial_stat macos_bluetooth macos_radio_tree --test-threads=1
```
