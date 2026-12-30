# SM-X520 disk discovery tests after FE 6

These source changes are outside the FE 6 release. No tablet boot has tested them. The [FE 5 crash analysis](REPORT.md#fe-5-crash-analysis) identifies a null access during filecoordinationd startup. This test exercises iKernel's side of disk discovery with synthetic data. It does not execute Apple daemons.

## APFS volume identity

With the FE 6 code, the System volume advertised `DAC03225-0000-4000-8000-00000000DA74` through IOKit and the APFS probe, but the packed `getattrlist` response contained `01000000-0000-0000-0000-000000000000`. That value came from the mount number. The Preboot mount could report the label Data. Pinned iDroid also constructs the attribute UUID from a mount number, so this discrepancy alone does not explain the different device results.

The runtime now takes the macOS volume UUID from the same registry entry as the APFS probe. It preserves the previous fallback when a valid registry UUID is unavailable and leaves attached images and iOS alone. Preboot and the OS cryptex share the Preboot label and UUID. No files on the guest volume are rewritten. Clients caching the old volume ID may need to resolve paths again.

Run from the source root with the toolchain in [BUILD.md](BUILD.md).

```bash
(cd runtime/ikernel && cargo test --locked --bin ikernel -- macos_disk_discovery --test-threads=1)
```

The test failed before the change and passed afterwards. It compares IOMedia matching, raw device numbers, APFS probe selection, statfs sources and packed volume attributes across System, Data, a firmlink, Preboot, the OS cryptex and Hardware.
