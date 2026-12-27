use super::*;

/// The blueprint solver, configured as Pluribus was (Brown & Sandholm, Science 2019): Linear CFR,
/// which is DCFR(1, 1, 1), with pruning. `H` is the key's [`kicker::Hindsight`].
pub type Flagship<H = kicker::Myopic> =
    mccfr::Tabular<NlheEncoder<H>, mccfr::LinearRegret, mccfr::LinearWeight, mccfr::PluribusSampling, 128>;
