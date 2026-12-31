# FE14 Wi-Fi on SM-X520

Experimental and unbooted. The FE13 report of a connection dropping after a while does not identify whether the radio, DHCP, routing or guest connectivity failed.

With **Keep this connection** checked, FE14 gives a missing carrier sample one more normal three-second sampling interval. A vendor disconnect takes effect immediately. Either a confirmed carrier loss or a disconnect withdraws the old address, routes and DNS. FE14 can then accept a fresh completion from the same vendor network or select that existing network again. The worker waits for the current association callback before starting fresh DHCP. It keeps no password for a retry.

Each managed launch allows one recovery per loss, up to three in total. A failed selection, the normal 20-second association timeout, a dead supplicant or the fourth loss ends recovery. Power off, replacing the network and returning to Android still take precedence. Both automatic and manual guest leave requests can return busy on a managed link. Use Wi-Fi power off to disconnect. Starting offline or leaving the checkbox clear enables no recovery.

## Physical checks for Mayo

1. Join a personal network with the checkbox checked. Confirm association, a DHCP lease and a new HTTPS page in Safari. Open a different uncached site after at least three minutes.
2. Compare the private report's `FE Wi-Fi: link` records at `elapsed_s=0` and 180 seconds or later. Look for `ipv4=1 gateway=1 default=1` and at least one nameserver. These check the interface address and prefix, a gateway in the plan, a matching default via that gateway in the iKernel routing table and the installed resolver file. They cannot prove successful DNS queries, HTTPS or uninterrupted connectivity between samples. Time restarts on a new address or recovery.
3. If possible, briefly interrupt a test hotspot after the baseline. A lone `carrier recheck` can clear on the next sample. After `link down`, look for `reconnect attempt`, a new association, lease and link record. Test another fresh page. Record each loss and each outage duration separately. `reconnect unavailable` or `reconnect limit` ends automatic recovery.
4. Turn Wi-Fi off and verify there is no further recovery. Return with both volume keys and check Android reconnects and can load a fresh page. Share only redacted excerpts.

Host tests simulate callbacks, carrier, DHCP and cancellation. The actual vendor service, lease, routes, DNS, Safari and Android recovery require the tablet.
