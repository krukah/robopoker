//! Sum-friendly CPU accounting for parallel batches (CPU time, not wall clock).
//!
//! Once [`Solver::batch`](crate::Solver::batch) fans trees out across Rayon workers, wall-clock
//! time no longer reflects work done.

use std::time::Duration;

/// Namespace for the cpu routines.
pub(crate) struct Cpu;

impl Cpu {
    /// Runs `f`, returning its output plus this OS thread's CPU time consumed by it.
    /// Returns [`Duration::ZERO`] for the timing on non-Unix targets (placeholder).
    pub(crate) fn measure<R>(f: impl FnOnce() -> R) -> (R, Duration) {
        #[cfg(unix)]
        {
            let start = Cpu::now();
            let out = f();
            (out, Cpu::since(start))
        }
        #[cfg(not(unix))]
        {
            (f(), Duration::ZERO)
        }
    }

    #[cfg(unix)]
    fn now() -> Duration {
        let rustix::time::Timespec { tv_sec, tv_nsec } =
            rustix::time::clock_gettime(rustix::time::ClockId::ThreadCPUTime);
        Duration::new(u64::try_from(tv_sec).unwrap_or(0), u32::try_from(tv_nsec).unwrap_or(0))
    }

    #[cfg(unix)]
    fn since(start: Duration) -> Duration {
        Cpu::now().saturating_sub(start)
    }
}
