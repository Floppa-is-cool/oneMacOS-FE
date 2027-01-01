#!/bin/sh
# SPDX-License-Identifier: GPL-3.0-or-later
# From the FE16 git checkout. Inject the same measurement in isolated copies
# of the two test modules. No production binary, device, timing gate or GPU.
set -eu
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
base=6729db77edcafe947f47682393f92ead0d40db14
for ref in "$base" HEAD; do
    dest=$tmp/$ref
    mkdir -p "$dest"
    git archive "$ref" runtime | tar -xf - -C "$dest"
    crate=$dest/runtime/ikernel-gpuhost
    file=$crate/src/host.rs
    test "$(tail -1 "$file")" = '}'
    sed -i '$d' "$file"
    cat >> "$file" <<'RS'
    #[test]
    #[ignore]
    fn fe_release_hold_cost() {
        let cpu_ns = || {
            let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
            // SAFETY: ts is writable for the duration of this call.
            assert_eq!(unsafe { libc::clock_gettime(libc::CLOCK_THREAD_CPUTIME_ID, &mut ts) }, 0);
            ts.tv_sec as u64 * 1_000_000_000 + ts.tv_nsec as u64
        };
        for count in [4u32, 64, 512] {
            let h = TestHarness::new(0, false);
            let mut state = h.host.surface_lock.lock().unwrap();
            for id in 1..=count {
                let offset = id as u64 * K_PAGE;
                state.surfaces.insert(id, SurfaceBlock {
                    offset, holds: BTreeMap::from([(1, 200_000)]), ..Default::default()
                });
RS
    if test "$ref" != "$base"; then
        echo '                state.by_offset.insert(offset, id);' >> "$file"
    fi
    cat >> "$file" <<'RS'
            }
            drop(state);
            let mut samples = [0; 9];
            for sample in &mut samples {
                let start = cpu_ns();
                for i in 0..65536u32 {
                    // Same permutation of all offsets. No last release or concurrent owner.
                    let id = (i.wrapping_mul(151) & (count - 1)) + 1;
                    let result = h.host.surface_let_go(1, 1, id as u64 * K_PAGE, false);
                    assert_eq!(result, K_IO_RETURN_SUCCESS);
                }
                *sample = (cpu_ns() - start) / 65536;
            }
            samples.sort_unstable();
            eprintln!("{count} live surfaces: {} ns/hold (median)", samples[4]);
        }
    }
}
RS
    echo "$(git rev-parse "$ref")"
    cargo test --locked --release --manifest-path "$crate/Cargo.toml" --lib -- \
        fe_release_hold_cost submit_batch_cost --ignored --nocapture --test-threads=1
done
