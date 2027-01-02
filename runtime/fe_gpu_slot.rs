// SPDX-License-Identifier: GPL-3.0-or-later
//! FE extension to GPULink. One synchronous writer and reader per checked-out
//! socket. The ordinary reply is the reuse barrier, including on method errors.
use std::os::fd::{AsRawFd, OwnedFd};
use std::sync::atomic::{AtomicU64, Ordering};

pub const SETUP: u32 = 0x4645_0001;
pub const BATCH: u32 = 0x4645_0002;
pub const CAP: usize = 4096;
pub const SIZE: usize = CAP + size_of::<AtomicU64>();
pub const SEALS: i32 = libc::F_SEAL_SHRINK | libc::F_SEAL_GROW | libc::F_SEAL_SEAL;

pub fn eligible(bytes: usize, inputs: u32, outputs: u32) -> bool {
    (1024..=CAP).contains(&bytes) && matches!((inputs, outputs), (0, 1) | (3, 2))
}

pub struct Slot {
    base: *mut u8,
    owner: libc::pid_t,
    seq: u64,
}

impl Slot {
    pub fn map(fd: &OwnedFd) -> Option<Self> {
        // SAFETY: verify immutable extent before mapping. Never expose a
        // reference to the shared command bytes, even while the peer waits.
        unsafe {
            let fd = fd.as_raw_fd();
            let seals = libc::fcntl(fd, libc::F_GET_SEALS);
            let mut st = std::mem::zeroed();
            if seals < 0 || seals & SEALS != SEALS || libc::fstat(fd, &mut st) != 0 || st.st_size != SIZE as i64 {
                return None;
            }
            let p = libc::mmap(std::ptr::null_mut(), SIZE, libc::PROT_READ | libc::PROT_WRITE, libc::MAP_SHARED, fd, 0);
            if p == libc::MAP_FAILED {
                return None;
            }
            if p.is_null() || libc::madvise(p, SIZE, libc::MADV_DONTFORK) != 0 {
                libc::munmap(p, SIZE);
                return None;
            }
            Some(Self { base: p.cast(), owner: libc::getpid(), seq: 0 })
        }
    }

    fn next(&self) -> u64 {
        self.seq.wrapping_add(1).max(1)
    }

    // One of the two operations is used by each endpoint.
    #[allow(dead_code)]
    pub fn publish(&mut self, data: &[u8]) -> u64 {
        assert!(!data.is_empty() && data.len() <= CAP);
        self.seq = self.next();
        // SAFETY: exclusive checkout, distinct input buffer and bounded
        // payload. The sequence word at CAP is naturally aligned.
        unsafe {
            std::ptr::copy_nonoverlapping(data.as_ptr(), self.base, data.len());
            AtomicU64::from_ptr(self.base.add(CAP).cast()).store(self.seq, Ordering::Release);
        }
        self.seq
    }

    #[allow(dead_code)]
    pub fn snapshot(&mut self, seq: u64, dst: &mut [u8]) -> bool {
        if seq != self.next() || dst.is_empty() || dst.len() > CAP {
            return false;
        }
        // SAFETY: acquire the published slot. Parse and mutate only the
        // private snapshot, under exactly the inline method's validation.
        unsafe {
            if AtomicU64::from_ptr(self.base.add(CAP).cast()).load(Ordering::Acquire) != seq {
                return false;
            }
            std::ptr::copy_nonoverlapping(self.base, dst.as_mut_ptr(), dst.len());
        }
        self.seq = seq;
        true
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        // SAFETY: DONTFORK removes even the in-flight mappings in a child.
        // Never unmap another allocation which reuses their address there.
        unsafe {
            if libc::getpid() == self.owner {
                libc::munmap(self.base.cast(), SIZE);
            }
        }
    }
}
