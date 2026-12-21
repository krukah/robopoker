/// Which piece of kicker notation failed to parse, so a [`NotationError`]
/// names the grammar it was checked against.
///
/// [`NotationError`]: crate::NotationError
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Notation {
    Size,
    BbSize,
    SprNumerator,
    SprDenominator,
    Edge,
    Bb,
    Ratio,
    RatioNumerator,
    RatioDenominator,
    Odds,
    Fingerprint,
    Abstraction,
    AbstractionIndex,
    Street,
    State,
    Turn,
    Action,
    Spr,
}

impl std::fmt::Display for Notation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let name = match self {
            Self::Size => "size",
            Self::BbSize => "bb size",
            Self::SprNumerator => "SPR numerator",
            Self::SprDenominator => "SPR denominator",
            Self::Edge => "edge",
            Self::Bb => "bb",
            Self::Ratio => "ratio",
            Self::RatioNumerator => "ratio numerator",
            Self::RatioDenominator => "ratio denominator",
            Self::Odds => "odds (+n or -n)",
            Self::Fingerprint => "fingerprint term (key=value)",
            Self::Abstraction => "abstraction",
            Self::AbstractionIndex => "abstraction index",
            Self::Street => "street",
            Self::State => "state",
            Self::Turn => "player turn",
            Self::Action => "action",
            Self::Spr => "SPR bucket (committed|low|mid|deep)",
        };
        f.write_str(name)
    }
}
