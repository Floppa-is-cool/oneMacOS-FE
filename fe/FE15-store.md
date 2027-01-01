# FE15 Mac App Store pages

The FE14 tablet opened the App Store but could not load pages. Its Wi-Fi report showed an address, gateway, default route and two resolver entries at the start and at 180 seconds. Those observations cannot establish that the guest resolved a store host, connected over HTTPS or received a catalog response. FE14 also omitted App Store starts and exits from its application filter.

## What changed

Mac guest preparation explicitly removes `com.apple.commerce` from the launchd cache and the LaunchAgents directory. The generic iOS storefront job list does not run on the Mac path. FE15 can restore the guest’s own CommerceKit provider for on-demand requests. A missing provider is one possible explanation for the blank pages. The supplied log does not establish that the app called it.

The FE preflight uses `fwprep fe-mac-jobs ROOT --storefront` on an idle Mac root. It requires the saved original Mac launchd entry, its expected label and program, enabled Mach listeners and a regular ARM64 executable. It removes eager startup triggers. It neither reinstalls the guest nor changes account data, personal preferences, trust settings, activation or purchase authorization. There is no change to generic Mac pruning or Bluetooth policy.

The launch agent and cache are updated atomically per file. A digest marker records ownership of the exact generated job. If the cache write fails the helper undoes the file change. Rerunning preflight can finish an interrupted update. The FE15 rollback operation `--disable-storefront` removes only an owned match. Custom jobs, conflicting cached providers and symlinked paths are left in place.

## Verify on the tablet

1. On a working Wi-Fi session, open a fresh HTTPS page in Safari, then open the public Apple App Store website. Record whether each loads without a certificate warning. Never bypass a warning.
2. Open the Mac App Store and try a public category, search and an app details page. No sign-in or purchase is needed for this test. Note which screens load and any visible error code.
3. Return to Android and read the private report. The read-only `--storefront-status` check reports `FE storefront: on demand` only when both the cache and file match. An unchanged, absent or incomplete state means preparation could not establish that result. The four flags in `FE storefront jobs` indicate cache entries for related executables. They do not prove a launch or a successful network request.
4. Compare the job state with actual App Store, commerce and store agent launches and exits. Send only redacted results. Exclude account identifiers, search text, URLs, credentials and purchase details.

## Host regression

From the source root, run `cargo test --locked --manifest-path tools/oneios-tool/Cargo.toml -p oneios-fwprep -- macos::fe_store --test-threads=1`. The fixtures cover Mac pruning, coexistence with Bluetooth, read-only inspection, interrupted changes, rollback, unsupported executables, symlinks, custom services and failed cache writes. They do not exercise a live storefront.
