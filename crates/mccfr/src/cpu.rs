//! Sum-friendly CPU accounting for parallel batches (CPU time, not wall clock).
//!
//! Once [`Solver::batch`](crate::Solver::batch) fans trees out across Rayon workers, wall-clock
//! time no longer reflects work done.

use std::time::Duration;

/// This OS thread's CPU time at a moment. Reads as zero on non-Unix targets (placeholder).
pub(crate) struct Cpu(Duration);

impl Cpu {
    pub(crate) fn start() -> Self {
        Self(Self::now())
    }

    /// CPU time this thread has used since.
    pub(crate) fn elapsed(&self) -> Duration {
        Self::now().saturating_sub(self.0)
    }

    #[cfg(unix)]
    fn now() -> Duration {
        let rustix::time::Timespec { tv_sec, tv_nsec } =
            rustix::time::clock_gettime(rustix::time::ClockId::ThreadCPUTime);
        Duration::new(tv_sec.cast_unsigned(), tv_nsec as u32)
    }

    #[cfg(not(unix))]
    fn now() -> Duration {
        Duration::ZERO
    }
}
