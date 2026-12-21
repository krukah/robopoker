use super::*;
use serde::{Deserialize, Serialize};

/// Aggregate statistics over N played hands.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Summary {
    #[serde(default)]
    pub population: usize,
    pub hands: usize,
    pub won: Chips,
    pub vpip: usize,
    pub pfr: usize,
    pub showdowns: usize,
    pub showdown_wins: usize,
    pub folds: usize,
    pub calls: usize,
    pub raises: usize,
    pub checks: usize,
    pub total_pot: i64,
    pub series: Vec<Chips>,
}

impl Summary {
    pub fn population(&self) -> usize {
        self.population
    }

    pub fn hands(&self) -> usize {
        self.hands
    }

    pub fn won(&self) -> Chips {
        self.won
    }

    pub fn vpip(&self) -> usize {
        self.vpip
    }

    pub fn pfr(&self) -> usize {
        self.pfr
    }

    pub fn showdowns(&self) -> usize {
        self.showdowns
    }

    pub fn showdown_wins(&self) -> usize {
        self.showdown_wins
    }

    pub fn folds(&self) -> usize {
        self.folds
    }

    pub fn calls(&self) -> usize {
        self.calls
    }

    pub fn raises(&self) -> usize {
        self.raises
    }

    pub fn checks(&self) -> usize {
        self.checks
    }

    pub fn total_pot(&self) -> i64 {
        self.total_pot
    }

    pub fn series(&self) -> &[Chips] {
        &self.series
    }
}

impl Summary {
    pub fn bb_per_hand(&self) -> Utility {
        Numeric::ratio(f32::from(self.won()), Numeric::count(self.hands())) / f32::from(B_BLIND)
    }

    pub fn mbb_per_hand(&self) -> Utility {
        self.bb_per_hand() * 1000.0
    }

    pub fn vpip_pct(&self) -> Probability {
        Numeric::ratio(Numeric::count(self.vpip()), Numeric::count(self.hands()))
    }

    pub fn pfr_pct(&self) -> Probability {
        Numeric::ratio(Numeric::count(self.pfr()), Numeric::count(self.hands()))
    }

    pub fn wtsd_pct(&self) -> Probability {
        Numeric::ratio(Numeric::count(self.showdowns()), Numeric::count(self.hands()))
    }

    pub fn wsd_pct(&self) -> Probability {
        Numeric::ratio(Numeric::count(self.showdown_wins()), Numeric::count(self.showdowns()))
    }

    pub fn aggression(&self) -> f32 {
        Numeric::ratio(Numeric::count(self.raises()), Numeric::count(self.calls()))
    }

    #[allow(clippy::cast_precision_loss, reason = "pot totals stay far below 2^24 chips")]
    pub fn avg_pot(&self) -> f32 {
        Numeric::ratio(self.total_pot() as f32, Numeric::count(self.hands()))
    }

    pub fn cumulative(&self) -> Vec<Chips> {
        self.series()
            .iter()
            .scan(0i16, |acc, &x| {
                *acc = acc.saturating_add(x);
                Some(*acc)
            })
            .collect()
    }

    pub fn stddev(&self) -> f32 {
        let mean = Numeric::ratio(f32::from(self.won()), Numeric::count(self.hands()));
        self.series()
            .iter()
            .map(|&x| (f32::from(x) - mean) * (f32::from(x) - mean))
            .sum::<f32>()
            .then(|ss| Numeric::ratio(ss, Numeric::count(self.hands())))
            .sqrt()
    }

    pub fn stderr(&self) -> f32 {
        Numeric::ratio(self.stddev(), (Numeric::count(self.hands())).sqrt())
    }
}

impl ThenF32 for f32 {
    fn then(self, f: impl FnOnce(f32) -> f32) -> f32 {
        f(self)
    }
}
