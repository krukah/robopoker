use super::super::nest::*;
use mccfr::*;
use subgame::*;

impl Nest<'static, mccfr::LinearRegret, mccfr::LinearWeight, mccfr::PluribusSampling> {
    fn drivable<T>()
    where
        T: Solver + Harvest,
    {
    }
}

/// Compile-time proof the nested solver satisfies `Solver + Harvest`.
#[test]
fn nested_solver_is_drivable() {
    Nest::drivable::<
        SubGameSolver<
            'static,
            { pokerkit::N_WORLDS },
            { pokerkit::FRONTIER_LEAVES },
            Nest<'static, mccfr::LinearRegret, mccfr::LinearWeight, mccfr::PluribusSampling>,
        >,
    >();
}
