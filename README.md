# OneMacOS FE 17 Test

[Download the APK](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/refs/heads/downloads/fe17/OneMacOS-FE-17-Test.apk) · [Install, test and recover](https://github.com/Floppa-is-cool/oneMacOS-FE/blob/6a5a148955d5a80a07af304bf72693eba2bab263/fe/FE17.md) · [Source](https://github.com/Floppa-is-cool/oneMacOS-FE/tree/6a5a148955d5a80a07af304bf72693eba2bab263) · [SHA-256](SHA256SUMS-FE17)

Experimental for rooted Galaxy Tab S10 FE Wi-Fi SM-X520 only. No FE 17 tablet boot has been verified. Back up important files and check both volume buttons first.

Install over FE 13 without uninstalling. Close other FE controllers. Reuse the existing guest, run full preflight and stop if it fails. If prompted, move the pen away, slide a bare finger for four seconds and lift before Android exits.

* Tap Side to send Control–Command–Q. Confirm the lock screen requests authentication before relying on it.
* Hold Side and tap a volume button briefly for brightness. Release both promptly.
* Hold both volume keys for three seconds to return to One UI. If frozen, hold Side and Volume Down for at least seven seconds to restart.
* Check finger gestures, a real BLE device, keyboard or mouse pairing and fresh HTTPS pages on Wi-Fi. These results remain unverified.

The host and launcher include the FE 16 input handoff and radio transport work. FE 17 also explains low-battery refusals separately from root failures. Keep session logs private.

## Host test report

* 186 selected xnuhost tests and 30 iKernel Bluetooth and registry tests passed. The host tests include simulated traffic.
* Launcher checks at five sizes, service policy, preflight checks, CPU caps and return safeguards passed.
* Verified Android signing, manifest, ZIP alignment, API 33 ELF dependencies, 49 runtime files and four setup files for each of the trial and rollback.
* Migration fixtures from FE 13 and FE 16 retained the guest sentinel, refused modified configuration and verified FE 7 rollback markers.
* Package dev.onemacos.fe.trial11, version code 17, certificate SHA-256 `afb69fc16fb2bc06397db9f6c6e8b3c2bc7e1ca95248d7ff96ebaecfb9fe7399`. FE 14–16 use a separate app identity.
