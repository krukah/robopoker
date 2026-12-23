#![doc = include_str!("../doc/spot.md")]

use crate::*;
use deuce::*;
use kicker::*;
use pokerkit::*;

/// One postflop decision, from the deciding player's point of view.
#[derive(Debug, Clone)]
pub struct Spot {
    witness: Witness,
    game: Game,
    actions: Vec<Action>,
    holes: [Hole; 2],
    board: Vec<Card>,
    stacks: [Chips; N],
    played: Action,
    seat: usize,
    street: Street,
}

impl Spot {
    /// Everything the hero had seen when it was their turn.
    pub fn witness(&self) -> &Witness {
        &self.witness
    }

    /// The engine state at the decision, with **both** players' cards seated.
    ///
    /// Unlike [`witness`](Self::witness) this is not a point of view — it holds
    /// what the hero could not see, so a rollout from here can reach a showdown.
    pub fn game(&self) -> Game {
        self.game
    }

    /// Every action taken to reach the decision, deals included.
    pub fn actions(&self) -> &[Action] {
        &self.actions
    }

    /// Both hole cards, indexed by engine position: `0` in position, `1` out.
    pub fn holes(&self) -> &[Hole; 2] {
        &self.holes
    }

    /// The board the dealer actually ran out, however far it got before the hand
    /// ended. Three to five cards on a hand that saw a flop.
    pub fn board(&self) -> &[Card] {
        &self.board
    }

    /// Starting stacks, in engine chips.
    pub fn stacks(&self) -> [Chips; N] {
        self.stacks
    }

    /// What the hero actually did, in engine chips.
    pub fn played(&self) -> Action {
        self.played
    }

    /// The log's seat index for the hero.
    pub fn seat(&self) -> usize {
        self.seat
    }

    pub fn street(&self) -> Street {
        self.street
    }

    /// Pot before the decision, in engine chips.
    pub fn pot(&self) -> Chips {
        self.game.pot()
    }

    /// The abstract edge the hero's action maps to.
    ///
    /// This is the quantity a blueprint distribution is comparable against: the blueprint
    /// speaks in edges and the log speaks in chips. Deterministic nearest-anchor snapping, so
    /// the same played action always scores against the same edge — randomized translation
    /// would add noise to the comparison without making it fairer.
    pub fn edge(&self) -> Edge {
        self.witness().head().edgify(self.played(), self.witness().aggression())
    }
}

impl Spot {
    /// Every postflop decision in a hand that reduces to our tree.
    ///
    /// Returns `None` when the hand does not reduce, when the substituted preflop
    /// cannot be built, or when the log's stacks are not the depth our tree was
    /// trained at. Decisions by both players are returned; filter on [`Spot::seat`]
    /// for one player's.
    pub fn spots(record: &Record, outcome: &Outcome) -> Option<Vec<Spot>> {
        let reduction = Project::reduce(record, outcome)?;
        let bblind = record.blinds().iter().copied().max().unwrap_or(0);
        let projection = Projection::project(&reduction, bblind)?;
        let scale = Trace::scale(record).ok()?;
        let holes = record.holes();
        let board = record.board();
        let seats = reduction.seats();
        let stacks = Spot::depths(record, &seats, scale)?;
        let seated = [
            holes.get(seats.ip()).copied().flatten()?,
            holes.get(seats.oop()).copied().flatten()?,
        ];
        let mut spots = Vec::new();
        let mut actions = projection.actions().to_vec();
        // `Game::root` deals random hole cards. Seat the real ones before any board
        // card is dealt, or a `Draw` will collide with a phantom and be rejected.
        let mut game = actions
            .iter()
            .fold(Game::root().deal(0, seated[0]).deal(1, seated[1]), |g, a| g.apply(*a));
        for node in outcome.nodes().iter().filter(|n| n.street() != Street::Pref) {
            // Deal whatever the log has dealt but the engine has not.
            while game.turn() == Turn::Chance {
                let street = game.street().next();
                let draw = Action::Draw(Hand::from(
                    board
                        .get(street.n_board() - street.n_revealed()..street.n_board())?
                        .to_vec(),
                ));
                game = game.try_apply(draw).ok()?;
                actions.push(draw);
            }
            let hero = match node.seat() {
                seat if seat == seats.ip() => Turn::Choice(0),
                _ => Turn::Choice(1),
            };
            if game.turn() != hero {
                return None;
            }
            let played = game.snap(Trace::intent(&game, node, scale));
            spots.push(Spot {
                witness: Witness::try_arrange_with(
                    hero,
                    Spot::arrangement(&holes, &board, node.seat(), node.street()),
                    stacks,
                    actions.iter().copied().filter(Action::is_choice).collect(),
                )
                .ok()?,
                game,
                actions: actions.clone(),
                holes: seated,
                board: board.clone(),
                stacks,
                played,
                seat: node.seat(),
                street: node.street(),
            });
            game = game.try_apply(played).ok()?;
            actions.push(played);
        }
        Some(spots)
    }

    /// Every scoreable decision across a corpus.
    ///
    /// `player` selects one player's decisions by name and `others` inverts that selection into the
    /// control: if a strategy scores the rest of the table as well as it scores Pluribus, the score
    /// is measuring generic poker rather than Pluribus in particular. Hands that fail to reduce are
    /// skipped silently — [`Project::shape`](crate::Project::shape) is the place to count them.
    pub fn harvest(records: &[Record], player: Option<&str>, others: bool) -> Vec<Spot> {
        records
            .iter()
            .filter_map(|record| Some((record, Replay::replay(record).ok()?)))
            .filter_map(|(record, outcome)| Some((record, Spot::spots(record, &outcome)?)))
            .flat_map(|(record, spots)| {
                let seat = player.and_then(|name| record.seat_of(name));
                spots
                    .into_iter()
                    .filter(move |spot| player.is_none() || (seat == Some(spot.seat())) != others)
            })
            .collect()
    }

    /// Starting stacks in engine chips, and `None` if they are not our tree's depth.
    fn depths(record: &Record, seats: &Seats, scale: Amount) -> Option<[Chips; N]> {
        let depth = |seat: usize| Chips::try_from(*record.starting_stacks().get(seat)? / scale).ok();
        [depth(seats.ip())?, depth(seats.oop())?]
            .into_iter()
            .all(|stack| stack == STACK)
            .then_some([STACK; N])
    }

    /// Hole cards plus the board **as of** `street` — never further.
    fn arrangement(holes: &[Option<Hole>], board: &[Card], seat: usize, street: Street) -> Arrangement {
        Arrangement::from(
            holes
                .get(seat)
                .copied()
                .flatten()
                .map(|hole| Vec::<Card>::from(Hand::from(hole)))
                .unwrap_or_default()
                .into_iter()
                .chain(board.iter().copied().take(street.n_board()))
                .collect::<Vec<Card>>(),
        )
    }
}
