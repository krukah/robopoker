//! Shared replay interface for [`Perfect`] and [`Witness`], the complete-info
//! and hero-only views of a game history.
//!
//! Blinds are constant and deterministic, so they are NOT stored in `actions()`:
//! `root()` returns a POST-blind state, and `complete()` re-attaches them for
//! display.
use super::*;
use deuce::Card;
use pokerkit::Probability;
use std::collections::BTreeMap;

/// A game history that can be replayed from a root state.
pub trait Recall {
    /// The starting game state for replaying actions (POST-blind).
    fn root(&self) -> Game;

    /// The action sequence from root to current state (excludes blinds).
    fn actions(&self) -> &[Action];

    /// Complete action sequence including blinds (for client display).
    fn complete(&self) -> Vec<Action> {
        Game::blinds()
            .into_iter()
            .chain(self.actions().iter().copied())
            .collect()
    }

    /// Current game state (replay actions from root).
    fn head(&self) -> Game {
        self.actions()
            .iter()
            .copied()
            .fold(self.root(), |mut g, a| g.consume(a))
    }

    /// Sequence of game states from root to head.
    fn states(&self) -> impl Iterator<Item = Game> {
        let root = self.root();
        std::iter::once(root).chain(
            self.actions()
                .iter()
                .scan(root, |game, action| Some(game.consume(*action))),
        )
    }

    /// The head as training would hold it, reading the last action as `edge`. Only that one
    /// action is retold: over a whole line the chips drift until the two disagree on whose turn
    /// it is.
    fn retold(&self, edge: Option<Edge>) -> Game {
        let head = self.head();
        edge.zip(
            self.actions()
                .len()
                .checked_sub(1)
                .and_then(|last| self.states().nth(last)),
        )
        .map_or(head, |(edge, before)| head.retold(&before, edge))
    }

    /// What a blueprint's `edge` means against the real stacks.
    fn reply(&self, edge: Edge) -> Edge {
        self.head().reply(&self.retold(self.history().last().copied()), edge)
    }

    /// `policy` by the [`name`](Game::name) of what each edge plays here: a bet that several sizes
    /// come to is as likely as all of them.
    fn merge(&self, policy: BTreeMap<Edge, Probability>) -> BTreeMap<Edge, Probability> {
        let head = self.head();
        let depth = self.aggression();
        policy
            .into_iter()
            .filter(|(edge, _)| edge.is_choice())
            .map(|(edge, mass)| (head.name(edge, depth), mass))
            .fold(BTreeMap::new(), |mut merged, (edge, mass)| {
                *merged.entry(edge).or_default() += mass;
                merged
            })
    }

    /// How many actions came before this street's first.
    fn opening(&self) -> usize {
        self.actions()
            .iter()
            .rposition(|action| !action.is_choice())
            .map_or(0, |deal| deal + 1)
    }

    /// Current aggression (trailing aggressive actions on current street).
    fn aggression(&self) -> usize {
        self.actions()
            .iter()
            .copied()
            .rev()
            .take_while(Action::is_choice)
            .filter(Action::is_aggro)
            .count()
    }

    /// Full edge history (all streets), via the global [`pokerkit::Translation::current`]. Every
    /// raise reads as an on-tree edge; [`Stride::strays`] says which were off it.
    fn history(&self) -> Vec<Edge> {
        self.walk().map(Stride::edge).collect()
    }

    /// A [`Stride`] at every point of this recall's own walk. One bet reads as one edge however
    /// often it is walked, so a range told from here agrees with the key and the solve's prefix.
    fn walk(&self) -> impl Iterator<Item = Stride> {
        self.states()
            .zip(self.actions().iter())
            .scan(Subgame::default(), |past, (game, action)| {
                let step = Stride::read(game, *action, past.aggression());
                *past = past.flow(step.edge());
                Some(step)
            })
    }

    /// Current street edges only (trailing choice edges before any Draw). Width-pinned by
    /// player count: heads-up `Subgame = Path<1>`.
    ///
    /// Saturating: a live opponent's marathon min-raise war can exceed the packed capacity that
    /// training's raise grid never reaches. The key keeps its street prefix and the lookup
    /// degrades gracefully; see [`Path::saturated`].
    fn subgame(&self) -> Subgame {
        Subgame::saturated(
            self.history()
                .into_iter()
                .rev()
                .take_while(Edge::is_choice)
                .collect::<Vec<_>>()
                .into_iter()
                .rev(),
        )
    }

    /// Available actions at current state.
    fn choices(&self) -> Path {
        self.head().choices(self.aggression())
    }

    /// See [`Game::name`].
    fn name(&self, edge: Edge) -> Edge {
        self.head().name(edge, self.aggression())
    }

    /// See [`Game::menu`].
    fn menu(&self) -> Path {
        self.head().menu(self.aggression())
    }

    /// Community cards in deal order (flop first, then turn, then river).
    fn dealt(&self) -> Vec<Card> {
        self.actions()
            .iter()
            .filter_map(|a| match a {
                Action::Draw(h) => Some(Vec::<Card>::from(*h)),
                _ => None,
            })
            .flatten()
            .collect()
    }
}
