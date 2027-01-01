# FE16 GPU communication

## What carries over

[iDroid #5301](https://github.com/tiann/iDroid/pull/5301) changes both sides of the link. In `kernel/gpu.cpp` and `gpu/host/gpu-host.cpp`, the open handshake negotiates ordered one-way calls (operation 21) and shared memory (22). A file descriptor establishes a single-producer, single-consumer ring. Synchronous barriers, separate blocking calls and cleanup across fork are part of that protocol. Its host also keeps some released surfaces warm, tracking holds, presentation history, eviction, and dirty data.

FE15 already shares surface RAM. In `runtime/ikernel/src/gpu.rs`, the last supported GPULink operation is 20. A pool of request/reply sockets supports parallel callers and a separate completion waiter. `runtime/ikernel-gpuhost/src/host.rs` shares a compatible live surface block, accounts for each client hold, and handles final release and synchronization. A unilateral ring or delayed last release could lose ordering or retain a stale backing store. FE16 keeps that protocol and those lifetimes. A future ring requires coordinated client and host changes.

## Changes

* The RGFX IOKit path reuses one thread-local receive buffer across inline and out-of-line method replies. This removes repeated inline allocation and the extra scratch-to-vector copy for large replies. The receiver still checks the current request limit, actual packet length, scalar count and descriptors before exposing bytes. The buffer returns to the cache after serialization or guest copy. Errors can discard it. Nested calls own distinct buffers. Scalar-only calls leave the cache untouched. Retained capacity is bounded at 64 KiB per participating thread.
* The existing exact mapping cache skips another tree search once a partial batch has exhausted the overlap range. Full batches continue scanning. Every registration still reaches the host. GPU cache maintenance, release fences, ownership and display synchronization are unchanged.
* GPU frame hints recognize the Mac app paths used by the CPU scheduler, including cryptex Safari and the exact Finder and Dock paths. Extension and XPC exclusions remain.

## Host checks

```sh
cargo test --locked --manifest-path runtime/ikernel/Cargo.toml --bin ikernel -- gpu::tests:: iokit::tests::reader_ --test-threads=1
```

28 tests passed on Linux, including local sequenced-packet sockets, alternating reply limits, truncated replies, descriptor cleanup, nested buffer use, mapping overlap batches and frame-hint paths.

The broader combined GPU and IOKit run reported 81 passes and 21 failures after a shared test lock was poisoned. Running all 77 IOKit fixtures in separate processes yielded the same 73 passes and four failures on FE16 and the archived FE15 source at `6729db77edcafe947f47682393f92ead0d40db14`. The baseband PCI, boot-UUID, GPU-parent PCI and guest-descriptor fixtures each hit `ENOSYS` for `process_vm_readv` or `process_vm_writev` in the FE16 host trace. This leaves real guest-memory copies unverified here.

During matched scrolling and window movement, compare `gpu calls:` where frame logging is available, WindowServer completion timing, GPU execution and KMS intervals separately. Check repeated surface creation and teardown for stale contents and display corruption. FE16 has not booted on SM-X520 here.
