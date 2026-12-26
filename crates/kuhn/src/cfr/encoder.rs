use crate::*;
use mccfr::Node;
use mccfr::*;
use subgame::*;

#[derive(Default)]
pub struct KuhnEncoder;

impl CfrSpec for KuhnEncoder {
    type F = KuhnInfo;
}

impl Encoding for KuhnEncoder {
    fn seed(&self, game: &GameOf<Self>) -> InfoOf<Self> {
        let acting = matches!(game.turn(), KuhnTurn::Player(_));
        Info::kuhn_info(acting, if acting { game.hole_rank(0) } else { Rank::J }, History::Open)
    }

    fn public<P>(&self, game: &GameOf<Self>, _: P) -> PublicOf<Self>
    where
        P: IntoIterator<Item = EdgeOf<Self>>,
    {
        KuhnPublic::new(matches!(game.turn(), KuhnTurn::Player(_)), game.history())
    }

    fn secret(&self, game: &GameOf<Self>) -> SecretOf<Self> {
        game.hole_rank(match game.turn() {
            KuhnTurn::Player(i) => i,
            _ => 0,
        })
    }

    fn branches(&self, node: &Node<Self::F>) -> Branches<GameOf<Self>> {
        match node.game().turn() {
            KuhnTurn::Terminal => Branches::new(node.index(), *node.game(), std::iter::empty()),
            KuhnTurn::Chance => Branches::new(node.index(), *node.game(), node.game().deals().map(KuhnEdge::Deal)),
            KuhnTurn::Player(_) => node.branches(),
        }
    }
}

impl<const D: usize> Frontier<D> for KuhnEncoder {
    fn holding(&self, game: &GameOf<Self>, turn: TurnOf<Self>) -> SecretOf<Self> {
        game.hole_rank(match turn {
            KuhnTurn::Player(i) => i,
            _ => 0,
        })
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

impl KuhnEncoder {
    /// Uniform over every rank, as an outside observer sees a hand before any action.
    pub fn spectated(&self) -> Posterior<Rank> {
        Card::ALL
            .into_iter()
            .map(crate::Card::rank)
            .fold(Posterior::default(), |post, rank| post.add(rank, 1.0))
    }

    /// Baseline posterior: uniform reach over all opponent hands.
    ///
    /// Enumerates every card the external player could hold (excluding
    /// the internal player's card) and assigns equal reach. Used as the
    /// prior when no actions have been observed.
    pub fn baseline(&self, game: &KuhnGame, external: KuhnTurn) -> Posterior<Rank> {
        let KuhnTurn::Player(actor) = external else {
            return Posterior::default();
        };
        Card::ALL
            .into_iter()
            .filter(|&c| c != game.hole_card(1 - actor))
            .map(crate::Card::rank)
            .fold(Posterior::default(), |post, rank| post.add(rank, 1.0))
    }
}
