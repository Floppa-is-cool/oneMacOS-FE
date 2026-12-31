# OneMacOS FE 12 Test for SM-X520

[Download FE 12](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/refs/heads/downloads/fe12/OneMacOS-FE-12-Test.apk) · [SHA-256 checksums](SHA256SUMS-FE12) · [Source patches](FE12-source-changes.zip)

This is an experimental update to the FE 11 test APK. The FE 11 tablet session returned to Android in place with SELinux enforcing. Wi-Fi scans worked, but the join helper refused the connection and the guest had no primary network. The pen sent a pointer frame. There was no recorded finger contact or Bluetooth guest connection. FE 12 has not been booted on a tablet.

## Install and recover

1. Save your work and the previous report privately. Back up important guest files. Keep an S Pen or USB mouse available. Verify Android finger input and both volume keys.
2. Install FE 12 over FE 11. Both use `dev.onemacos.fe.trial11` and the same test key. Keep the separate FE 7 app. Open only one controller at a time.
3. Choose **Set up macOS**, then **Set up and check GPU**. This changes the shared runtime. It should reuse your prepared guest. If asked to download macOS again on an existing installation, stop and save the report. Never choose **Remove runtime and guest** to update.
4. Run full preflight. Stop on any refusal. For Wi-Fi, use **Join and start** with a personal test network. **Start offline** does not request a connection. Keep passwords out of reports.
5. Test finger touch before bringing the pen near the screen. If the screen is silent, briefly press Side twice to turn the backlight off and on. This leaves macOS unlocked. Test one tap and drag, then return if it still fails.
6. Hold **both volume keys for three seconds** to return to One UI. If frozen, hold **Side and Volume Down for at least seven seconds** to restart. If Android touch fails, use the pen or keyboard to restart and stop testing.
7. For rollback after return, use **System Settings → Return and recovery → Restore FE 7 runtime** in FE 12. Wait for confirmation before opening the original FE 7 app. Uninstalling the controller alone does not roll back the runtime.

## Changes and evidence to check

- **Wi-Fi.** The tablet stop list now excludes wificond. The switch leaves netd and the Bluetooth hardware service off the list too. Android's system server and UI still exit. Only the native radio bridge can request a session join. A separate process holds the one-time request and touch descriptor across framework shutdown. Look for `join queued`, association, DHCP and `primary=wifi` with DNS. Load a fresh HTTPS page immediately and again after three minutes.
- **Touch.** After a Side wake, a reader with no contacts or frames releases the old device before reopening it. The pen and volume keys remain separate. Look for `first contact detected` and `first touch frame`. A successful reopen alone cannot confirm touch.
- **Bluetooth.** Compatible guest images get one daemon start at boot with a throttle and no KeepAlive. Unsupported transport, the retrying audio plugin or custom launch jobs still block changes. The device report now shows the guest job state. Check for a guest client and controller initialization, then test discovery, pairing and reconnection. Android and macOS must not both own the controller.
- **Graphics.** The FE 11 GPU host and rendering settings are unchanged. Frame pacing remains open.

## Build

Start with the [signed FE 11 APK](https://github.com/Floppa-is-cool/oneMacOS-FE/raw/350d5be330c729035ea22091031d6bb9bfd4fe30/OneMacOS-FE-11-Test.apk), SHA-256 `3aab006de1ad65ebebbcf5180df72164f05d2b49dabddea70465d01cf19cc92f`. Apply the source patches above and follow the packaging guide in `fe/FE11.md` with the following changes.

1. Extract the fe, fe7 and licenses asset directories. Verify the signed FE 11 list against FE11_LIST in Stage.java and all 49 entries against that list. Copy `assets/fe/runtime/lib/x520.conf` to `assets/fe7/runtime/lib/x520.conf` **before** replacing the main copy with `fe/xnuhost.conf`. The original config is required for rollback.
2. Rebuild ARM64 xnuhost and oneios-tool with Rust 1.101.0 and NDK r28c. Use version `0.1.125-fe12`. Retain the verified FE 11 iKernel, GPU host, switch and root helper. Refresh NOTICE and regenerate runtime.json, runtime.sha256 and Pins.java. Preserve the executable list.
3. Link the launcher assets and use the checked-in manifest, version code 12. Sign with the FE 11 test identity for updates. Verify the signature, alignment, all launcher assets, both runtime lists and setup hashes before installing.

Host checks include `sh fe/test.sh`, `node fe/test-relay.mjs tools/oneios-tool/target/debug/oneios-tool`, `node fe/test-launcher.cjs` and the input, wireless and macOS preparation suites in `fe/FE11.md`. A Linux socket test can check that the listener survives launcher exit and refuses an unprivileged peer. It cannot confirm Android root-manager behavior or a radio connection.
