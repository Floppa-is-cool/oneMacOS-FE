// SPDX-License-Identifier: GPL-3.0-or-later
//! Discover the native H4 bridge on a prepared Mac root without editing
//! registry.bin. Only the transport is backed. A controller needs real HCI.

use super::*;
use crate::bt::{kCuDevice, kTtyDevice};

fn is_h4(n: &Node) -> bool {
    n.cls == b"IOSerialBSDClient" && n.props.get(b"IOCalloutDevice").is_some_and(|p| p.s == kCuDevice.to_bytes())
}

// Called only after bt::is_available(). The Mac importer leaves the raw
// Bluetooth DT descriptor as an IOService (plane 2) and can supply a
// different, static address in /chosen. Make both reads agree with bt.mac.
pub(super) fn publish(nodes: &mut Vec<Node>, mac: &[u8; 6]) {
    for n in nodes.iter_mut().filter(|n| n.planes & 2 != 0) {
        if n.name == b"chosen" || n.props.get(b"mac-address-bluetooth0").is_some() {
            set_prop(&mut n.props, b"mac-address-bluetooth0", vbytes(mac));
        }
        if n.name == b"bluetooth" && n.cls == b"IOService" {
            n.planes |= 1;
            n.cls = b"IOPlatformDevice".to_vec();
            n.chain = chain(&[b"IOPlatformDevice", b"IOService", b"IORegistryEntry", b"OSObject"]);
            set_prop(&mut n.props, b"IOClass", vstr(b"IOPlatformDevice"));
        }
    }

    // Mirror IOSerialFamily's IOSerialBSDClient discovery contract. Both
    // names are serviced by the same H4 proxy.
    let Some(parent) = nodes.iter().position(|n| n.planes & 1 != 0 && n.cls == b"AppleBluetoothModule") else {
        return;
    };
    if nodes.iter().any(is_h4) {
        return;
    }
    let Some(id) = nodes.iter().map(|n| n.id).max().and_then(|id| id.checked_add(1)) else { return };
    let index = nodes.len() as c_int;
    let mut props = Value::default();
    for (key, value) in [
        (b"IOClass".as_slice(), b"IOSerialBSDClient".as_slice()),
        (b"IOSerialBSDClientType", b"IOSerialStream"),
        (b"IOTTYDevice", b"bluetooth"),
        (b"IOTTYBaseName", b"bluetooth"),
        (b"IOTTYSuffix", b""),
        (b"IOCalloutDevice", kCuDevice.to_bytes()),
        (b"IODialinDevice", kTtyDevice.to_bytes()),
    ] {
        set_prop(&mut props, key, vstr(value));
    }
    nodes.push(Node {
        name: b"IOSerialBSDClient".to_vec(),
        cls: b"IOSerialBSDClient".to_vec(),
        chain: chain(&[b"IOSerialBSDClient", b"IOService", b"IORegistryEntry", b"OSObject"]),
        id,
        parent: parent as c_int,
        planes: 1,
        props,
        ..Default::default()
    });
    nodes[parent].children.push(index);
}

// The Mac daemon may use a controller user client instead of a UART.
// Report only fixed categories, never matching dictionaries or addresses.
fn category(key: &[u8]) -> Option<&'static std::ffi::CStr> {
    Some(match key {
        b"bluetooth" | b"marconi-bt" | b"IODeviceTree:/bluetooth" | b"IODeviceTree:/marconi-bt" => c"device tree",
        b"IOSerialBSDClient" | b"IOCalloutDevice" | b"IODialinDevice" => c"serial",
        b"AppleBluetoothModule" | b"AppleConvergedIPCOLYBTControl" | b"AppleConvergedIPCControl" => c"module",
        b"IOBluetoothHCIController" | b"IOBluetoothHostController" | b"IOBluetoothHCIControllerUSBTransport" => {
            c"controller"
        }
        b"transport-encoding"
        | b"transport-speed"
        | b"IOBluetoothHostControllerTransport"
        | b"IOBluetoothHostControllerUSBTransport"
        | b"IOBluetoothHostControllerUARTTransport" => c"transport",
        b"local-mac-address" | b"mac-address-bluetooth0" => c"address",
        b"IOPMrootDomain" => c"power",
        _ => return None,
    })
}

pub(super) fn note_match(m: &Value, found: bool) {
    if !daemon() {
        return;
    }
    // Report registry visibility on the first query even when the daemon
    // asks exclusively for services outside the small allowlist below.
    if !said_before(REGISTRY) {
        let state = if g_nodes().iter().any(is_h4) { c"ready" } else { c"missing" };
        ilog!(kLaunch, "ikernel: bt: stage registry %s", state.as_ptr());
    }
    for key in [b"IOProviderClass".as_slice(), b"IOClass", b"IONameMatch", b"IOPathMatch"] {
        if let Some(value) = m.get(key) {
            record(&value.s, found, true);
        }
    }
}

const REGISTRY: u64 = 0x4254_4d41_4300_0000;

fn daemon() -> bool {
    // SAFETY: g_exe_path is written before entering a new guest image.
    let exe = unsafe { &*crate::g_exe_path.get() };
    exe.starts_with(b"/usr/sbin/bluetoothd\0") && identity::mac()
}

pub(super) fn note(key: &[u8], found: bool) {
    record(key, found, false);
}

// FE15's controller miss could be a property lookup, a transport request
// or a controller-class query. Emit only these exact fixed names, at most
// once per (name, operation, outcome). Never stringify the guest query.
const DETAILS: [&std::ffi::CStr; 9] = [
    c"IOBluetoothHCIController",
    c"IOBluetoothHostController",
    c"IOBluetoothHCIControllerUSBTransport",
    c"IOBluetoothHostControllerUSBTransport",
    c"IOBluetoothHostControllerTransport",
    c"IOBluetoothHostControllerUARTTransport",
    c"IOSerialBSDClient",
    c"transport-encoding",
    c"transport-speed",
];
const _: () = assert!(DETAILS.len() * 4 <= u64::BITS as usize);

fn detail(key: &[u8], found: bool, matching: bool) -> Option<(u64, &'static std::ffi::CStr)> {
    let index = DETAILS.iter().position(|name| name.to_bytes() == key)?;
    let bit = index * 4 + usize::from(matching) * 2 + usize::from(found);
    Some((1u64 << bit, DETAILS[index]))
}

fn record(key: &[u8], found: bool, matching: bool) {
    let Some(label) = category(key) else { return };
    if !daemon() {
        return;
    }
    let status = if found { c"hit" } else { c"miss" };
    if !said_before(REGISTRY ^ hash_bytes(label.to_bytes()).wrapping_shl(2) ^ (u64::from(found) << 1)) {
        ilog!(kLaunch, "ikernel: bt: stage probe %s %s", label.as_ptr(), status.as_ptr());
    }
    if let Some((bit, name)) = detail(key, found, matching) {
        static SEEN: AtomicU64 = AtomicU64::new(0);
        if SEEN.load(Ordering::Relaxed) & bit == 0 && SEEN.fetch_or(bit, Ordering::Relaxed) & bit == 0 {
            let op = if matching { c"match" } else { c"property" };
            ilog!(kLaunch, "ikernel: bt: stage %s %s %s", op.as_ptr(), name.as_ptr(), status.as_ptr());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_bluetooth_controller_and_transport_queries_are_distinct_and_bounded() {
        let mut seen = 0u64;
        for name in DETAILS {
            assert!(category(name.to_bytes()).is_some());
            for hit in [true, false] {
                for matching in [true, false] {
                    let (bit, fixed) = detail(name.to_bytes(), hit, matching).unwrap();
                    assert_eq!(seen & bit, 0);
                    assert_eq!(name, fixed);
                    seen |= bit;
                }
            }
        }
        assert!(detail(b"IOBluetoothHostController peer", false, true).is_none());
        assert!(detail(b"local-mac-address", true, false).is_none());
    }

    #[test]
    fn macos_bluetooth_h4_is_discoverable_on_imported_mac_tree() {
        let _lock = super::super::tests::REGISTRY_TEST_LOCK.lock().unwrap();
        let saved = std::mem::take(building_nodes());
        let addr = [2, 1, 2, 3, 4, 5];
        let mut nodes = vec![
            Node { name: b"Root".to_vec(), planes: 3, children: vec![1, 2, 3], parent: -1, ..Default::default() },
            Node { name: b"chosen".to_vec(), planes: 2, ..Default::default() },
            Node { name: b"bluetooth".to_vec(), cls: b"IOService".to_vec(), planes: 2, ..Default::default() },
            Node { cls: b"AppleBluetoothModule".to_vec(), planes: 1, id: 44, ..Default::default() },
        ];
        set_prop(&mut nodes[1].props, b"mac-address-bluetooth0", vbytes(&[0; 6]));
        set_prop(&mut nodes[2].props, b"untouched", vstr(b"preserved"));
        publish(&mut nodes, &addr);
        publish(&mut nodes, &addr);
        assert_eq!(nodes[1].props.get(b"mac-address-bluetooth0").unwrap().s, addr);
        assert_eq!(nodes[2].planes, 3);
        assert_eq!(nodes[2].props.get(b"untouched").unwrap().s, b"preserved");
        assert_eq!(nodes[3].children, [4]);
        assert_eq!(nodes[4].id, 45);
        assert_eq!(nodes.len(), 5);
        for key in [b"IOCalloutDevice".as_slice(), b"IODialinDevice"] {
            let path = std::ffi::CString::new(nodes[4].props.get(key).unwrap().s.clone()).unwrap();
            assert!(path.as_c_str() == kCuDevice || path.as_c_str() == kTtyDevice);
        }
        *building_nodes() = nodes;
        let mut query = Value::default();
        set_prop(&mut query, b"IONameMatch", vstr(b"bluetooth"));
        set_prop(&mut query, b"IOProviderClass", vstr(b"IOPlatformDevice"));
        assert_eq!(match_all(&query), [2]);
        let mut serial = Value::default();
        set_prop(&mut serial, b"IOProviderClass", vstr(b"IOSerialBSDClient"));
        set_prop(&mut serial, b"IOSerialBSDClientType", vstr(b"IOSerialStream"));
        set_prop(&mut serial, b"IOCalloutDevice", vstr(b"/dev/cu.bluetooth"));
        assert_eq!(match_all(&serial), [4]);
        set_prop(&mut serial, b"IOCalloutDevice", vstr(b"/dev/cu.gps"));
        assert!(match_all(&serial).is_empty());
        let mut controller = Value::default();
        set_prop(&mut controller, b"IOProviderClass", vstr(b"IOBluetoothHCIController"));
        assert!(match_all(&controller).is_empty());
        *building_nodes() = saved;
    }

    #[test]
    fn macos_bluetooth_no_module_no_serial_and_no_arbitrary_log_text() {
        let mut nodes = vec![Node::default()];
        publish(&mut nodes, &[1, 2, 3, 4, 5, 6]);
        assert_eq!(nodes.len(), 1);
        assert_eq!(category(b"local-mac-address"), Some(c"address"));
        assert_eq!(category(b"IOBluetoothHCIController"), Some(c"controller"));
        assert_eq!(category(b"IOSerialBSDClient"), Some(c"serial"));
        assert_eq!(category(b"IOBluetoothHCIController (peer details)"), None);
    }
}
