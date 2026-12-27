use crate::*;
use mccfr::units::Utility;
use mccfr::*;
use subgame::*;

#[derive(Default)]
pub struct KuhnEncoder;

impl CfrSpec for KuhnEncoder {
    type F = KuhnInfo;
}

impl Encoding for KuhnEncoder {
    fn public<P>(&self, game: &GameOf<Self>, _: P) -> PublicOf<Self>
    where
        P: IntoIterator<Item = EdgeOf<Self>>,
    {
        KuhnPublic::new(matches!(game.turn(), KuhnTurn::Player(_)), game.history())
    }

    fn secret(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self> {
        game.hole_rank(match turn {
            KuhnTurn::Player(i) => i,
            _ => 0,
        })
    }
}

impl Frontier for KuhnEncoder {
    const PICKS: usize = 1;

    fn payoff<P, R>(&self, _: &P, _: &Horizon<GameOf<Self>>, _: &Picks<TurnOf<Self>>, _: &mut R) -> Utility
    where
        P: Profile<F = Self::F>,
        R: rand::Rng + ?Sized,
    {
        unreachable!("no card is dealt once a bet can be made")
    }
}

impl Suppose for KuhnEncoder {
    type Hand = Card;
    type Line = Line<KuhnGame>;

    fn candidates(&self, line: &Self::Line, turn: KuhnTurn) -> impl Iterator<Item = Card> {
        Card::ALL.into_iter().filter(move |&c| match line.hero() {
            KuhnTurn::Player(hero) if turn != line.hero() => line.root().hole_card(hero) != c,
            _ => true,
        })
    }

    fn bucket(&self, _: &Self::Line, hand: Card) -> Rank {
        hand.rank()
    }

    fn suppose(&self, line: &Self::Line, turn: KuhnTurn, hand: Card) -> impl Iterator<Item = Played<KuhnGame>> {
        line.steps(match turn {
            KuhnTurn::Player(actor) => line.root().with_card(actor, hand),
            _ => line.root(),
        })
    }
}

impl Redeal for KuhnEncoder {
    fn redeal<R>(&self, game: &GameOf<Self>, deal: DealOf<Self>, _: &mut R) -> Option<GameOf<Self>>
    where
        R: rand::Rng + ?Sized,
    {
        let (KuhnTurn::Player(actor), Some(secret)) = (deal.turn(), deal.secret()) else {
            return Some(*game);
        };
        Card::ALL
            .into_iter()
            .filter(|&c| c != game.hole_card(1 - actor))
            .map(|c| game.with_card(actor, c))
            .find(|root| secret == root.hole_rank(actor))
    }
}
