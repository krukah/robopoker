use crate::units::Probability;
use crate::*;

/// An encoding whose lines of play can be told again with a player holding another hand. The game
/// supplies the telling; what a blueprint makes of it is worked out the same way for every game.
pub trait Suppose: Encoding<F: CfrInfo<X: CfrPublic<G: PartialEq>>> {
    /// What a player is dealt, finer than the secret it is known by.
    type Hand: Copy + Ord;
    /// A line of play as one seat saw it.
    type Line;

    /// Every hand `turn` could hold at the end of `line`. The seat that saw the line knows its own
    /// cards, so no other player holds them, but the others cannot rule anything out by them.
    fn candidates(&self, line: &Self::Line, turn: TurnOf<Self>) -> impl Iterator<Item = Self::Hand>;

    /// The secret `hand` is known by at the end of `line`.
    fn bucket(&self, line: &Self::Line, hand: Self::Hand) -> SecretOf<Self>;

    /// Each state of `line` with `turn` holding `hand`, and the edge taken from it. Only `turn`'s
    /// own decisions are read, so what the other seats hold is free.
    fn suppose(
        &self,
        line: &Self::Line,
        turn: TurnOf<Self>,
        hand: Self::Hand,
    ) -> impl Iterator<Item = Played<GameOf<Self>>>;

    /// How likely `turn` was to do what it did at each decision of its own on `line` with `hand`, by
    /// how many decisions came before it. An action counts under each of its [`Choice::aliases`].
    fn odds<P>(
        &self,
        blueprint: &P,
        line: &Self::Line,
        turn: TurnOf<Self>,
        hand: Self::Hand,
    ) -> impl Iterator<Item = (usize, Probability)>
    where
        P: Profile<F = Self::F>,
    {
        self.choices(self.suppose(line, turn, hand))
            .enumerate()
            .filter(move |(_, choice)| choice.turn() == turn)
            .map(|(decisions, choice)| {
                (
                    decisions,
                    choice
                        .aliases()
                        .map(|ref edge| blueprint.averaged_policy(choice.info(), edge))
                        .sum(),
                )
            })
    }

    /// How likely `turn` was to play `line` with `hand`: the product of its [`Self::odds`], and 1 if
    /// it made no decision.
    fn reach<P>(&self, blueprint: &P, line: &Self::Line, turn: TurnOf<Self>, hand: Self::Hand) -> Probability
    where
        P: Profile<F = Self::F>,
    {
        self.odds(blueprint, line, turn, hand).map(|(_, odds)| odds).product()
    }

    /// What `line` says `turn` holds, hand by hand.
    fn range<P>(&self, blueprint: &P, line: &Self::Line, turn: TurnOf<Self>) -> Posterior<Self::Hand>
    where
        P: Profile<F = Self::F>,
    {
        self.candidates(line, turn)
            .map(|hand| Scored(hand, self.reach(blueprint, line, turn, hand)))
            .collect()
    }

    /// [`Self::range`] for every player.
    fn ranges<P>(&self, blueprint: &P, line: &Self::Line) -> impl Iterator<Item = Range<TurnOf<Self>, Self::Hand>>
    where
        P: Profile<F = Self::F>,
    {
        (0..<TurnOf<Self>>::players())
            .map(<TurnOf<Self>>::from)
            .map(|turn| Range(turn, self.range(blueprint, line, turn)))
    }

    /// [`Self::range`] over the secrets the blueprint tells apart.
    fn posterior<P>(&self, blueprint: &P, line: &Self::Line, turn: TurnOf<Self>) -> Posterior<SecretOf<Self>>
    where
        P: Profile<F = Self::F>,
    {
        self.range(blueprint, line, turn)
            .project(|hand| self.bucket(line, hand))
    }
}
