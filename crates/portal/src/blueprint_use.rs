/// An analysis route that needs the in-memory blueprint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BlueprintUse {
    StrategyRange,
    SubgameSolve,
    Posterior,
}

impl std::fmt::Display for BlueprintUse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::StrategyRange => "strategy range endpoint",
            Self::SubgameSolve => "subgame solve",
            Self::Posterior => "posterior endpoint",
        })
    }
}
