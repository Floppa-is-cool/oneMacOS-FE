# FE16 Bluetooth on SM-X520

**Experimental, unbooted on the tablet.** FE15 reached the Mac daemon, offered H4 and exposed the serial endpoint. The daemon found address and transport information and recorded a controller lookup miss. The excerpt contained no serial open, accepted H4 peer, HAL initialization or controller reply. The later memory-pressure event concerned the Bluetooth settings extension. It does not explain the earlier missing transport connection.

## What changed

* With the existing bridge socket and the FE desktop profile (2304 × 1440 at 249 ppi), iKernel supplies the system Mac Bluetooth daemon with the explicit H4 callout path `/dev/cu.bluetooth`. The [OneiOS parser](../drivers/bluetooth/oneios_bt_env.h) accepts an optional device field. The installed Mac daemon may use a different transport contract. Explicit environment choices retain precedence and other profiles keep the old default.
* The guest serial endpoint supports the 64-bit Darwin `IOSSIOSPEED` request. It updates the input and output rates for the open line, including duplicate descriptors. A separate open keeps its own rates. The implementation follows Apple's [ioctl definitions](https://github.com/apple-oss-distributions/IOSerialFamily/blob/1c12ee3d9ec665bb53d0151644408d25e54fe012/IOSerialFamily.kmodproj/ioss.h) and [serial client](https://github.com/apple-oss-distributions/IOSerialFamily/blob/1c12ee3d9ec665bb53d0151644408d25e54fe012/IOSerialFamily.kmodproj/IOSerialBSDClient.cpp). These rates are guest state. Android's UART and vendor libraries remain untouched.
* FE15 grouped several controller classes and operations into a single category. FE16 also reports the first hit and miss for selected exact match keys and property lookups. A hit refers to the whole matching query. No arbitrary values or addresses are included. A controller lookup still fails when the requested service is absent. No controller is advertised on the strength of a listener alone.

## Validation

The Linux socket and registry filters passed 30 of 30. The OneiOS parser separately accepted the explicit path in a host assertion. These checks cover guest transport selection, registry filters, rate state, duplicate descriptors, framing and simulated traffic. They cannot establish that the Mac daemon reads this option or that a physical radio starts.

```sh
cargo test --locked --manifest-path runtime/ikernel/Cargo.toml --bin ikernel -- \
    bt::tests:: bt_serial_stat macos_bluetooth macos_radio_tree --test-threads=1
```

In the next tablet report, `H4 callout` means the daemon received the new value. Check the exact `match` and `property` outcomes, then look for `serial open`, `serial rate set` if requested, or UART/Skywalk activity. Check for an accepted peer, HAL initialization and actual guest HCI replies separately. Test BLE discovery and Bluetooth Classic independently. For a known keyboard or mouse, verify pairing, input and reconnection after power cycling. Recheck Android Bluetooth after returning to One UI. Leave device names and addresses out of the report.
