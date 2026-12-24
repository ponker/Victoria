//! RT BLAS super-batching, adapted from PegasusVI `PEGASUS_FG_RT_SUPERBATCH`.
//!
//! Consecutive bottom-level structure builds on one host list are kept as
//! jobs until the list needs to emit them. At the flush point the jobs are
//! recorded as one wave, each with a disjoint slice of the layer's scratch
//! buffer when it fits the VRAM budget, so no per-build global barrier is
//! needed between them. Every ordering point (draw, copy, barrier, TLAS,
//! copy/compaction, close) drains the hosting list's queue first, preserving
//! title order.

use std::sync::Arc;

/// Maximum bottom-level builds folded into one wave.
pub(crate) const MAX_PENDING_FUSED: usize = 512;

/// Maximum layer scratch allocated for one fused wave. Title scratch is kept
/// when a wave would exceed it (with the normal overlap barriers).
pub(crate) const MAX_FUSED_SCRATCH_BYTES: u64 = 32 << 20;

/// One queued build call: its BLAS jobs and the host shadow ranges they read.
pub(crate) struct PendingWave {
    pub(crate) jobs: Vec<crate::rt::Job>,
    pub(crate) copies: Vec<(Arc<crate::shadow::Shadow>, u64, u64)>,
}

/// Commands that force the queue to emit before they are recorded.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FlushReason {
    Barrier,
    DrawOrDispatch,
    CopyOrOther,
    RtOther,
    Close,
}

/// Whether a queued wave is worthwhile: single jobs stay on the normal
/// immediate path; two or more bottom builds can share one wave.
pub(crate) fn can_fuse(count: usize) -> bool {
    (2..=MAX_PENDING_FUSED).contains(&count)
}

#[cfg(test)]
mod tests {
    use super::{MAX_FUSED_SCRATCH_BYTES, MAX_PENDING_FUSED, can_fuse};

    #[test]
    fn only_multi_job_bounded_waves_are_fused() {
        assert!(!can_fuse(0));
        assert!(!can_fuse(1));
        assert!(can_fuse(2));
        assert!(can_fuse(MAX_PENDING_FUSED));
        assert!(!can_fuse(MAX_PENDING_FUSED + 1));
        assert_eq!(MAX_FUSED_SCRATCH_BYTES, 32 << 20);
    }

    #[test]
    fn larp_copy_sync_bit_is_nonzero() {
        assert_ne!(crate::barriers::SYNC_COPY, 0);
    }
}
