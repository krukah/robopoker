use crate::*;
use mccfr::Node;
use mccfr::*;
use pokerkit::Utility;
use rand::seq::IteratorRandom;
use subgame::*;

#[derive(Default)]
pub struct LeducEncoder;

impl CfrSpec for LeducEncoder {
    type F = LeducInfo;
}

impl Encoding for LeducEncoder {
    fn seed(&self, game: &GameOf<Self>) -> InfoOf<Self> {
        let acting = matches!(game.turn(), LeducTurn::Player(_));
        LeducPublic::leduc_info(acting, if acting { game.hole_rank(0) } else { Rank::J }, None, Spot::Open, None)
    }

    fn public<P>(&self, game: &GameOf<Self>, _: P) -> PublicOf<Self>
    where
        P: IntoIterator<Item = EdgeOf<Self>>,
    {
        let (r1, r2) = game.spots();
        LeducPublic::new(matches!(game.turn(), LeducTurn::Player(_)), game.board_rank(), r1, r2)
    }

    fn secret(&self, game: &GameOf<Self>) -> SecretOf<Self> {
        game.hole_rank(match game.turn() {
            LeducTurn::Player(i) => i,
            _ => 0,
        })
    }

    fn branches(&self, node: &Node<Self::F>) -> Branches<GameOf<Self>> {
        match node.game().turn() {
            LeducTurn::Terminal => Branches::new(node.index(), *node.game(), std::iter::empty()),
            LeducTurn::Chance => Branches::new(node.index(), *node.game(), node.game().deals().map(LeducEdge::Deal)),
            LeducTurn::Player(_) => node.branches(),
        }
    }
}

/// The deal's exact value with both seats on the blueprint. The default reads the blueprint at a
/// chance info, which training never visits.
impl<const D: usize> Frontier<D> for LeducEncoder {
    fn holding(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self> {
        game.hole_rank(match turn {
            LeducTurn::Player(i) => i,
            _ => 0,
        })
    }

    fn payoff<P, R>(&self, blueprint: &P, at: &Horizon<GameOf<Self>>, _: Picks, _: &mut R) -> Utility
    where
        P: Profile<F = Self::F>,
        R: rand::Rng + ?Sized,
    {
        self.value(blueprint, *at.game(), at.internal())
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

impl LeducEncoder {
    /// `hero`'s expected payoff from `game` on, both seats on the blueprint's average strategy.
    pub fn value<P>(&self, blueprint: &P, game: LeducGame, hero: LeducTurn) -> Utility
    where
        P: Profile<F = LeducInfo>,
    {
        match game.turn() {
            LeducTurn::Terminal => game.payoff(hero),
            LeducTurn::Chance => {
                game.deals()
                    .map(|c| self.value(blueprint, game.apply(LeducEdge::Deal(c)), hero))
                    .sum::<Utility>()
                    / game.deals().count() as Utility
            }
            LeducTurn::Player(_) => blueprint
                .averaged_strategy(&self.encode(&game, std::iter::empty()))
                .iter()
                .map(|Scored(e, p)| p * self.value(blueprint, game.apply(*e), hero))
                .sum(),
        }
    }

    /// Uniform over every rank, as an outside observer sees a hand before any action.
    pub fn spectated(&self, game: &LeducGame) -> Posterior<Rank> {
        Card::ALL
            .into_iter()
            .filter(|&c| game.board() != Some(c))
            .map(crate::Card::rank)
            .fold(Posterior::default(), |post, rank| post.add(rank, 1.0))
    }

    pub fn baseline(&self, game: &LeducGame, external: LeducTurn) -> Posterior<Rank> {
        let LeducTurn::Player(actor) = external else {
            return Posterior::default();
        };
        Card::ALL
            .into_iter()
            .filter(|&c| c != game.hole_card(1 - actor))
            .filter(|&c| game.board() != Some(c))
            .map(crate::Card::rank)
            .fold(Posterior::default(), |post, rank| post.add(rank, 1.0))
    }
}
