use std::time::Duration;
use std::time::Instant;

/// When the last checkpoint was taken, and the infosets counted by then.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Lap {
    start: Instant,
    infos: usize,
}

impl Lap {
    pub(crate) fn new(infos: usize) -> Self {
        Self {
            start: Instant::now(),
            infos,
        }
    }

    pub(crate) fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    pub(crate) fn infos(&self) -> usize {
        self.infos
    }
}
