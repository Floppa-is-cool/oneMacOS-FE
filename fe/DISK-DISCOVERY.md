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

## Missing block storage parent

Apple's [DADiskCreateFromIOMedia](https://github.com/apple-oss-distributions/DiskArbitration/blob/main/diskarbitrationd/DADisk.c#L550-L570) walks the recursive IOService parents of a medium. It fails disk creation if no parent conforms to IOBlockStorageDevice. This public source explains the test criterion. The exact 26B131 implementation may differ.

The [pinned iDroid size_disk implementation](https://github.com/tiann/iDroid/blob/1a7bdada05131e92e64c99215f5cbeb6381c6528/kernel/iokit.cpp#L1319-L1344) supplies that parent when missing. In the Rust port the same insertion required a storage budget that only iPhone guests initialize. The Mac registry from fwprep starts disk0 under AppleARMPE. The separate IOBlockStorageDriver that publishes statistics is a sibling and cannot satisfy this parent lookup.

The test built a representative path from AppleARMPE through disk0, a partition, synthesized APFS media and a volume. Before the fix the disk had one ancestor, AppleARMPE, and zero qualifying devices. The corrected virtual service setup supplies one parent above disk0, retains existing ancestors, leaves disk indices intact and avoids adding iPhone partition properties. The test verifies recursive discovery from all four media, the reverse traversal, a dictionary for the provider's properties, a unique ID and repeat setup.

This is a plausible cause of a missing disk description in filecoordinationd. The tests reproduce the missing prerequisite, not the Apple process crash. They do not establish that the ChronoServices trap or other launches share the same cause.

### Host runs

```bash
(cd runtime/ikernel && cargo test --locked --bin ikernel -- macos_disk macos_mounts macos_block_storage boot_volume_reaches partition_lookup boot_partition apfs diskimage:: macos_session_daemons macos_scroll macos_display macos_trackpad protected_and_meminfo pressure_tier log_categories_enable --test-threads=1)
(cd tools/oneios-tool && cargo test --release --locked -p oneios-fwprep -- macos::tests registry_migrate --test-threads=1)
```

All 17 focused iKernel and 22 firmware-preparation tests passed. The earlier broad selection on the baseline had 17 passes and seven failures. Three passed in isolation after removing shared lock poisoning. The remaining four tests exercised guest memory copies. On this host both process_vm_readv and process_vm_writev returned ENOSYS even on the calling thread's own stack. Those four tests remain unverified. No guest memory checks were disabled.
