use super::super::*;
use mccfr::*;
use subgame::*;

struct Nested;

impl Nested {
    fn drivable<T>()
    where
        T: Solver + Harvest,
    {
    }
}

/// Compile-time proof the nested solver satisfies `Solver + Harvest`.
#[test]
fn nested_solver_is_drivable() {
    Nested::drivable::<
        SubGameSolver<'static, { pokerkit::N_WORLDS }, { pokerkit::FRONTIER_LEAVES }, NestOf<'static, Flagship>>,
    >();
}
