# FE16 upstream audit and host comparison

The build starts at FE15 commit `6729db77edcafe947f47682393f92ead0d40db14`. The [GPU source manifest](https://github.com/tiann/iDroid/blob/1a7bdada05131e92e64c99215f5cbeb6381c6528/gpu/sources.lock) specifies Reims `3b899cbdf39314775630789ea9969b660c89e82a` and Metal2Vulkan `2d78d33a4aeacb7a25ba39c3d42dea265a008d6a`. The FE packaging process reuses the verified FE15 `libreims_vgpu.so`, SHA-256 `137ce9cd8a6e818a759dabac026edfea64575b051baebe0c77d1fe39837ed65a`. The patch inventory below describes the source pins. It does not demonstrate which driver paths ran during the FE15 tablet session.

## Changes reviewed

* [#5301](https://github.com/tiann/iDroid/pull/5301) defines ordered calls, a negotiated single-producer ring and a surface lifetime cache in the C++ client and host. The Rust client already shares surface RAM. The GPU host batches control records and tracks writer completion. Both sides of FE16 reuse RPC storage and avoid redundant lookup work. The host now indexes live blocks by offset under the surface mutex. The canonical table still verifies the block, client ownership and release state. See [protocol differences](FE16-rpc.md). FE16 does not implement operations 21 or 22, defer final release, or reuse an address as proof of identity.
* [#5965](https://github.com/tiann/iDroid/pull/5965) changes fork, exec, trap expiration and scheduling inheritance. [FE scheduling](FE16-performance.md) corrects the actual Mac main paths in both Rust scheduling sites. It bounds launch work by the mapping operation, preserves scheduler readback and adds no persistent utilization floor.
* [#3006](https://github.com/tiann/iDroid/pull/3006) is already present in rebased form in the pinned [Reims series](https://github.com/tiann/iDroid/blob/1a7bdada05131e92e64c99215f5cbeb6381c6528/gpu/patches/reims-vgpu/series) as `copied-cache-clean-chunks-in-CPU-base-when-Shared-re.patch`. The copied import path measures slow reads, lazily keeps clean comparison data in CPU memory and still merges changed chunks. Retain the runtime decision on this firmware. A second copy cache would consume more RAM.
* [#5504](https://github.com/tiann/iDroid/pull/5504) caps a one-shot warm pipeline checkpoint threshold and drops unused trailing memoryless attachments using the union of every draw's pipeline mask. The [pinned translator series](https://github.com/tiann/iDroid/blob/1a7bdada05131e92e64c99215f5cbeb6381c6528/gpu/patches/metal2vulkan/series) already throttles cache writes and avoids several memoryless stores. [FE overlay 0014](../runtime/ikernel-gpuhost/patches/metal2vulkan/0014-skip-clear-for-covered-window-drawables.patch) skips a redundant clear for a proven fully covered display drawable. These are narrower optimizations. This build retains them. No new render pass or attachment is removed. The host cannot infer all reads, aliasing, resolve or store actions from a present. Pruning needs matching decoder, pass validation and pipeline key changes, with conservative fallback for incomplete streams.
* [#5522](https://github.com/tiann/iDroid/pull/5522) tracks actual extended-range texture use per pipeline and persists variant information. Existing XR10 plane and read/write support does not establish that lazy lowering. Keep the current shader compiler and cache format until the new variants can be validated on the driver, including an SDR to XR10 transition on the same pipeline.
* [#5948](https://github.com/tiann/iDroid/pull/5948) distinguishes external buffer import from coherent access. Import from a DMA heap requires a compatible non-dedicated memory type, allocation accounting, visibility tests through both mappings and explicit tracking of escaped non-coherent blocks, including address-only accesses. A display dma-buf import does not establish these properties for a Shared heap. FE16 changes neither allocation policy nor cache maintenance on Xclipse. No physical alias test was available.

## CPU-only comparison

Run `sh fe/tests/compare-surfaces.sh` from the git checkout with the FE15 history available. The script creates disposable source copies, adds a fixture inside each test module and runs the same two optimized Linux tests. A single thread releases one non-final client hold in a permuted table of live blocks. A mock consumer acknowledges control batches. Median thread CPU nanoseconds over nine trials on this x86-64 runner were as follows.

| Operation | FE15 ns | FE16 ns |
| --- | ---: | ---: |
| Release one hold among 4 surfaces | 16 | 19 |
| Among 64 | 62 | 22 |
| Among 512 | 461 | 26 |
| One destroy record | 77 | 70 |
| 64 destroy records in a batch | 387 | 341 |
| 64 creation records in a batch | 281 | 270 |

A hash lookup adds work to tiny tables. The larger cases avoid scanning many live blocks under the mutex. The control batch implementation was retained, so small batch differences can reflect run variation. The test excludes socket traffic, last-release synchronization, Reims, driver execution and panel presentation. It cannot predict a tablet speedup.
