# FE19 GPULink shared batches

This is a synchronous adaptation of the shared command transport in [iDroid #5301](https://github.com/tiann/iDroid/pull/5301). See [the earlier comparison](FE16-rpc.md) for the differences between Reims on this tablet and the upstream ordered ring. The [iKernel client](../runtime/ikernel/src/gpu.rs) and [GPU host](../runtime/ikernel-gpuhost/src/host.rs) compile the same [slot layout](../runtime/fe_gpu_slot.rs). The Apple guest, Reims bundle and library are unchanged.

## Cost and scope

The Mac profile at 2304 × 1440 and 249 ppi can stage selector 5 batches of 1,024 to 4,096 bytes. Both the control-only and queue-publishing forms retain their original scalar counts. At 4,096 bytes the request packet shrinks from 4,272 bytes to 176. At 1,024 bytes it shrinks from 1,200 bytes to 176. This saves socket payload handling. It still costs a writer copy and a private reader snapshot. The lower limit is an experimental choice. Small calls, completion waits, surface ownership and display traffic keep their original protocol.

Each participating connection pays one setup exchange plus a map on each end. The anonymous file has 4,096 bytes of payload and an aligned eight-byte publication counter. Actual memory use depends on the system page size. No new GPU allocations, surface retention, cache flush changes, CPU pixel operations or fence shortcuts are involved. A successful shared command count in Device report confirms use. Only the tablet can establish whether the tradeoff helps. A workload with small batches may never enter this path.

## Ordering and compatibility

* The existing OPEN and ATTACH exchanges remain byte-compatible. A checked-out socket negotiates one resize-sealed file via SCM_RIGHTS on first use. Both sides verify the extent and seals. A normal refusal from an older peer or an unavailable mapping selects inline delivery on that connection.
* The private FE operations are `0x46450001` for setup and `0x46450002` for a batch. Upstream operations 21 and 22 remain unused. The second request has zero trailing bytes. The unused method fields `client` and `key` carry the length and expected sequence. The writer publishes with release ordering. The host checks framing and acquires the exact next sequence before copying into its reusable packet. All translation, record validation and queue work use that private snapshot.
* The regular method reply echoes the sequence even on a method error. The writer waits for the full reply before reuse. A failed transfer or mismatched reply retires the socket without resending the method. The connection pool transfers the slot with the socket. In-flight mappings survive shutdown until the caller returns. Closed or stale entries cannot donate their slot to a reused descriptor. Mappings use `MADV_DONTFORK`.
* No asynchronous acknowledgment or delayed final surface release was introduced. The existing surface index, non-coherent GPU memory maintenance, Reims batching and KMS acquire and release rules still apply.

## Evidence

The [build guide](FE19-build.md) includes the host suites. Tests use Linux sequenced-packet sockets and descriptor passing. They check setup refusal and caching, resize seals, isolated OPEN and ATTACH mappings, malformed frames, repeated keys, shorter reuse, both scalar forms, normal method rejection and the completion-wait pool. A fake device drains the host control ring.

Read `FE GPU: shared batches=... last_bytes=...` as a per-process milestone on first success and every 1,024 successes. Different processes may produce the same count. `FE GPU: inline fallback` records a setup fallback. Neither line measures a frame or GPU completion. Compare the [active motion timings](FE19-pacing.md) with FE18, repeat window creation and teardown, and watch for missing or stale content.
