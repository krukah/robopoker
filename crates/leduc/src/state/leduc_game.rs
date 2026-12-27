use super::node::Node;
use crate::*;
use mccfr::units::*;
use mccfr::*;

/// Game state for Leduc Hold'em.
///
/// Hole cards are dealt at root. The `Node` enum encodes the
/// full game phase with zero invalid states.
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq, PartialOrd, Ord)]
pub struct LeducGame {
    hole: [Card; 2],
    node: Node,
}

impl LeducGame {
    fn hole(&self) -> [Card; 2] {
        self.hole
    }

    fn hole_mut(&mut self) -> &mut [Card; 2] {
        &mut self.hole
    }

    fn node(&self) -> Node {
        self.node
    }

    pub(crate) fn spots(&self) -> (Spot, Option<Spot>) {
        match &self.node() {
            Node::Start | Node::Dealt => (Spot::Open, None),
            Node::R1(s) => (*s, None),
            Node::Deal(s) => (*s, Some(Spot::Open)),
            Node::Over(Outcome::FoldR1(r1)) => (*r1, None),
            Node::R2(_, r1, r2) | Node::Over(Outcome::FoldR2(_, r1, r2) | Outcome::Showdown(_, r1, r2)) => {
                (*r1, Some(*r2))
            }
        }
    }

    #[must_use]
    pub fn with_card(mut self, actor: usize, card: Card) -> Self {
        self.hole_mut()[actor] = card;
        self
    }

    pub fn hole_card(&self, actor: usize) -> Card {
        self.hole()[actor]
    }

    pub fn board(&self) -> Option<Card> {
        match &self.node() {
            Node::R2(c, _, _) | Node::Over(Outcome::FoldR2(c, _, _) | Outcome::Showdown(c, _, _)) => Some(*c),
            _ => None,
        }
    }

    pub fn board_rank(&self) -> Option<Rank> {
        self.board().map(crate::Card::rank)
    }

    pub fn hole_rank(&self, actor: usize) -> Rank {
        self.hole()[actor].rank()
    }

    /// The cards no one has been dealt.
    pub fn stub(&self) -> impl Iterator<Item = Card> + '_ {
        let h0 = !matches!(self.node(), Node::Start);
        let h1 = !matches!(self.node(), Node::Start | Node::Dealt);
        let board = self.board();
        Card::ALL
            .into_iter()
            .filter(move |c| !h0 || *c != self.hole()[0])
            .filter(move |c| !h1 || *c != self.hole()[1])
            .filter(move |c| board != Some(*c))
    }

    pub fn all_roots() -> impl Iterator<Item = Self> {
        Card::ALL.into_iter().flat_map(|c0| {
            Card::ALL.into_iter().filter(move |c1| *c1 != c0).map(move |c1| Self {
                hole: [c0, c1],
                node: Node::R1(Spot::Open),
            })
        })
    }
}

impl CfrGame for LeducGame {
    type E = LeducEdge;
    type T = LeducTurn;

    fn turn(&self) -> Self::T {
        match &self.node() {
            Node::Start | Node::Dealt | Node::Deal(_) => LeducTurn::Chance,
            Node::Over(_) => LeducTurn::Terminal,
            Node::R1(spot) | Node::R2(_, _, spot) => LeducTurn::Player(spot.actor()),
        }
    }

    #[rustfmt::skip]
    fn apply(&self, edge: Self::E) -> Self {
        if let (Node::Start, LeducEdge::Deal(c)) = (&self.node(), edge) {
            return Self { hole: [c, self.hole()[1]], node: Node::Dealt };
        }
        if let (Node::Dealt, LeducEdge::Deal(c)) = (&self.node(), edge) {
            return Self { hole: [self.hole()[0], c], node: Node::R1(Spot::Open) };
        }
        if let Node::R1(spot) | Node::R2(_, _, spot) = self.node() {
            debug_assert!(spot.menu().contains(&edge), "{edge} is off the menu at {spot:?}");
        }
        let node = match (&self.node(), edge) {
            (Node::R1(s), LeducEdge::Raise)                         => Node::R1(s.raise()),
            (Node::R1(Spot::Open), LeducEdge::Check)                => Node::R1(Spot::Check),
            (Node::R1(s), LeducEdge::Check | LeducEdge::Call)       => Node::Deal(*s),
            (Node::R1(s), LeducEdge::Fold)                          => Node::Over(Outcome::FoldR1(*s)),
            (Node::Deal(r), LeducEdge::Deal(c))                     => Node::R2(c, *r, Spot::Open),
            (Node::R2(c, r, s), LeducEdge::Raise)                   => Node::R2(*c, *r, s.raise()),
            (Node::R2(c, r, Spot::Open), LeducEdge::Check)          => Node::R2(*c, *r, Spot::Check),
            (Node::R2(c, r, s), LeducEdge::Check | LeducEdge::Call) => Node::Over(Outcome::Showdown(*c, *r, *s)),
            (Node::R2(c, r, s), LeducEdge::Fold)                    => Node::Over(Outcome::FoldR2(*c, *r, *s)),
            _ => unreachable!(),
        };
        Self { node, ..*self }
    }

    fn payoff(&self, turn: Self::T) -> Utility {
        match (&self.node(), turn) {
            (Node::Over(outcome), LeducTurn::Player(p)) => outcome.payoff(p, self.hole()),
            _ => unreachable!(),
        }
    }

    fn deals(&self) -> impl Iterator<Item = Self::E> {
        self.stub().map(LeducEdge::Deal)
    }
}

impl Rooted for LeducGame {
    fn root() -> Self {
        let mut cards = Card::ALL;
        cards.swap(0, rand::random_range(0..6));
        cards.swap(1, rand::random_range(1..6));
        Self {
            hole: [cards[0], cards[1]],
            node: Node::R1(Spot::Open),
        }
    }

    fn exploitability_root() -> Self {
        Self {
            hole: [Card::ALL[0], Card::ALL[0]],
            node: Node::Start,
        }
    }
}
