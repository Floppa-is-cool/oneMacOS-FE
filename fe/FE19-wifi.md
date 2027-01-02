# FE19 Wi-Fi recovery on SM-X520

**Experimental, host tested, not booted.** The FE15 report showed an address, gateway, default route and two nameservers at startup and 180 seconds. It showed no confirmed loss. The cause of the earlier intermittent drops remains unverified.

## What changed

During [FE14 recovery](FE14-wifi.md), two network-missing callbacks could end the first selection. The host then removed the temporary vendor network even if the access point was about to return. With **Keep this connection** enabled, FE19 keeps that selection available for another attempt after 3 seconds, then 6 seconds if needed. The worker uses its existing timer and the same vendor network. It saves no password and sends no new credentials.

The original limits still apply. Recovery has 20 seconds to associate after a loss and can use at most three selections across the managed session, including immediate attempts. Only a missing network during recovery can schedule another attempt. The original join and ordinary guest joins receive no extra retries. Rejection, authentication failure, timeout, supplicant death, Wi-Fi off, network replacement and session shutdown stop recovery. Apple80211 can send the same leave request for a policy change and for a manual disassociation. On a managed session, **turn Wi-Fi off** to disconnect, or clear the checkbox before launch to let the guest manage disassociation.

Link loss withdraws the old address, routes and DNS. Only a current association can start fresh DHCP. FE now checks the address, gateway plan, installed default route and resolver file at address publication and every three minutes while carrier is present. The elapsed time starts over on a new address or recovery. These checks generate no Internet traffic. They cannot establish whether a DNS query or an HTTPS request succeeded.

## Host verification

From the repository root with the workspace toolchain and local sockets available, 54 uplink tests and 17 supplicant tests passed. A queued association at the deadline previously started DHCP before the worker serviced its timer. The new test reproduced that race and passed after the deadline check moved into the callback path as well.

```sh
cargo fmt --all --check --manifest-path runtime/Cargo.toml
cargo test --locked --manifest-path runtime/Cargo.toml -p xnuhost --lib -- ikernel_host::net_uplink --test-threads=1
cargo test --locked --manifest-path runtime/Cargo.toml -p onebridges --lib -- wifi::supplicant --test-threads=1
```

Tests simulate callbacks, late and duplicate results, cancellation races, recovery limits and checks at 180 and 360 seconds. They use a test radio and simulated deadlines.

## Tablet verification for Mayo

1. Use **Join and start** with **Keep this connection** on a test hotspot. Confirm association, a DHCP lease and a fresh HTTPS page in Safari. Try new hostnames after three and six minutes. Record any interruptions and check [DNS](../docs/port-handoff/native-dns.md) separately from page loading.
2. Compare the private `FE Wi-Fi: link` samples. Expect `ipv4=1 gateway=1 default=1`, at least one nameserver and elapsed times near 0, 180 and 360 seconds. A missing sample alone cannot diagnose radio loss.
3. If safe, briefly interrupt the hotspot. Look for `link down`, `reconnect attempt`, any `reconnect retry in 3s` or `6s`, then a fresh association and lease. Verify another uncached HTTPS page. Record outage duration. A quick reconnect can succeed on the first attempt.
4. Turn Wi-Fi off in macOS and check that recovery stops. Hold both volume keys for three seconds to return to One UI. Verify Android Wi-Fi, a fresh page and SELinux enforcing. Share only redacted timing, status and count lines.
