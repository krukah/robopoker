use std::time::Duration;

/// How far a solver got in the time it was given. See [`Solver::spend`](crate::Solver::spend).
#[derive(Debug, Clone, Copy)]
pub struct Spent {
    iterations: usize,
    elapsed: Duration,
}

impl Spent {
    pub fn new(iterations: usize, elapsed: Duration) -> Self {
        Self { iterations, elapsed }
    }

    pub fn iterations(&self) -> usize {
        self.iterations
    }

    pub fn elapsed(&self) -> Duration {
        self.elapsed
    }
}
