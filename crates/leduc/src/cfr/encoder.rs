use crate::*;
use mccfr::units::Utility;
use mccfr::*;
use rand::seq::IteratorRandom;
use subgame::*;

#[derive(Default)]
pub struct LeducEncoder;

impl CfrSpec for LeducEncoder {
    type F = LeducInfo;
}

impl Encoding for LeducEncoder {
    fn public<P>(&self, game: &GameOf<Self>, _: P) -> PublicOf<Self>
    where
        P: IntoIterator<Item = EdgeOf<Self>>,
    {
        let (r1, r2) = game.spots();
        LeducPublic::new(matches!(game.turn(), LeducTurn::Player(_)), game.board_rank(), r1, r2)
    }

    fn secret(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self> {
        game.hole_rank(match turn {
            LeducTurn::Player(i) => i,
            _ => 0,
        })
    }
}

/// The deal's exact value with both seats on the blueprint, whatever they pick.
impl Frontier for LeducEncoder {
    const PICKS: usize = usize::MAX;

    fn payoff<P, R>(&self, blueprint: &P, at: &Horizon<GameOf<Self>>, _: &Picks<TurnOf<Self>>, _: &mut R) -> Utility
    where
        P: Profile<F = Self::F>,
        R: rand::Rng + ?Sized,
    {
        self.value(blueprint, at.twin(), at.walker())
    }
}

impl Suppose for LeducEncoder {
    type Hand = Card;
    type Line = Line<LeducGame>;

    fn candidates(&self, line: &Self::Line, turn: LeducTurn) -> impl Iterator<Item = Card> {
        let head = line.head();
        Card::ALL
            .into_iter()
            .filter(move |&c| head.board() != Some(c))
            .filter(move |&c| match line.hero() {
                LeducTurn::Player(hero) if turn != line.hero() => head.hole_card(hero) != c,
                _ => true,
            })
    }

    fn bucket(&self, _: &Self::Line, hand: Card) -> Rank {
        hand.rank()
    }

    fn suppose(&self, line: &Self::Line, turn: LeducTurn, hand: Card) -> impl Iterator<Item = Played<LeducGame>> {
        line.steps(match turn {
            LeducTurn::Player(actor) => line.root().with_card(actor, hand),
            _ => line.root(),
        })
    }
}

impl Redeal for LeducEncoder {
    fn redeal<R>(&self, game: &GameOf<Self>, deal: DealOf<Self>, rng: &mut R) -> Option<GameOf<Self>>
    where
        R: rand::Rng + ?Sized,
    {
        let LeducTurn::Player(actor) = deal.turn() else {
            return Some(*game);
        };
        Card::ALL
            .into_iter()
            .filter(|&c| c != game.hole_card(1 - actor))
            .filter(|&c| game.board() != Some(c))
            .map(|c| game.with_card(actor, c))
            .filter(|root| deal.secret().is_none_or(|s| s == root.hole_rank(actor)))
            .choose(rng)
    }
}

/// Suits never matter, so the hands of a rank lose nothing by sharing a key.
impl Sighted for LeducEncoder {
    type Hand = Card;
    type Fine = ();

    fn hands(&self, game: &GameOf<Self>) -> impl Iterator<Item = Card> {
        let board = game.board();
        Card::ALL.into_iter().filter(move |&c| board != Some(c))
    }

    fn sight(&self, _: &GameOf<Self>, hand: Card) -> Sight<(), Rank> {
        Sight::new((), hand.rank())
    }

    fn held(&self, game: &GameOf<Self>, turn: LeducTurn) -> Card {
        game.hole_card(match turn {
            LeducTurn::Player(i) => i,
            _ => 0,
        })
    }

    fn deal(&self, game: &GameOf<Self>, turn: LeducTurn, hand: Card) -> Option<GameOf<Self>> {
        match turn {
            LeducTurn::Player(i) => (game.hole_card(1 - i) != hand).then(|| game.with_card(i, hand)),
            _ => Some(*game),
        }
    }
}

impl LeducEncoder {
    /// `hero`'s expected payoff from `twin` on, both seats on the blueprint's average strategy.
    pub fn value<P>(&self, blueprint: &P, twin: Twin<LeducGame>, hero: LeducTurn) -> Utility
    where
        P: Profile<F = LeducInfo>,
    {
        let game = twin.real();
        match game.turn() {
            LeducTurn::Terminal => game.payoff(hero),
            LeducTurn::Chance => {
                game.deals()
                    .map(|deal| self.value(blueprint, twin.apply(deal), hero))
                    .sum::<Utility>()
                    / game.stub().count() as Utility
            }
            LeducTurn::Player(_) => blueprint
                .averaged_strategy(&self.encode(twin.told(), std::iter::empty()))
                .iter()
                .map(|Scored(edge, p)| p * self.value(blueprint, twin.apply(*edge), hero))
                .sum(),
        }
    }
}
