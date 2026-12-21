//! Snapshot of training progress at a checkpoint boundary.
use std::fmt::Display;
use std::fmt::Formatter;

/// Snapshot of training progress at a checkpoint boundary.
pub struct Checkpoint {
    epoch: usize,
    nodes: usize,
    infos: usize,
    rate: f64,
    cpu_util: f64,
}

impl Checkpoint {
    #[must_use]
    pub fn new(epoch: usize, nodes: usize, infos: usize, rate: f64, cpu_util: f64) -> Self {
        Self {
            epoch,
            nodes,
            infos,
            rate,
            cpu_util,
        }
    }

    #[must_use]
    pub fn epoch(&self) -> usize {
        self.epoch
    }

    #[must_use]
    pub fn nodes(&self) -> usize {
        self.nodes
    }

    #[must_use]
    pub fn infos(&self) -> usize {
        self.infos
    }

    #[must_use]
    pub fn rate(&self) -> f64 {
        self.rate
    }

    #[must_use]
    pub fn cpu_util(&self) -> f64 {
        self.cpu_util
    }
}

impl Display for Checkpoint {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{:<20}{:<20}{:<20}{:<20}{:<20}",
            format!("batch {}", self.epoch()),
            format!("nodes {}", self.nodes()),
            format!("infos {}", self.infos()),
            format!("I/sec {:.1}", self.rate()),
            format!("cpu {:.0}%", self.cpu_util()),
        )
    }
}
