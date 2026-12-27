use super::*;
use deuce::*;
use kicker::*;
use nlhe::*;
use parlor::records::{Hand as HandRecord, Participant, Play};
use pokerkit::*;
use std::sync::Arc;
use tokio_postgres::Client;

/// AIVAT over the cards: takes the luck of the turn and river out of a result.
///
/// The baseline is the blueprint's value for each information set the deal could have led to, so
/// the estimate stays unbiased whoever is playing. AIVAT's action terms need a value for each
/// action, and the blueprint keeps one for the whole information set.
pub struct Aivat(Arc<Client>);

impl Aivat {
    pub fn new(client: Arc<Client>) -> Self {
        Self(client)
    }

    /// What the hand won `seat`, less what the turn and river were worth beyond their average.
    pub async fn evaluate(
        &self,
        hand: &HandRecord,
        parts: &[Participant],
        plays: &[Play],
        seat: Position,
        recap: &Recap,
    ) -> Result<Utility, ArenaError> {
        Ok(Utility::from(recap.won()) + self.correction(hand, parts, plays, seat).await?)
    }

    /// Compute AIVAT delta from the adjusted results and a precomputed summary.
    pub fn summarize(summary: &Summary, series: Vec<Utility>) -> AivatDelta {
        let n = series.len() as f32;
        let won = series.iter().sum::<Utility>();
        let mean = Numeric::ratio(won, n);
        let variance = Numeric::ratio(series.iter().map(|&x| (x - mean) * (x - mean)).sum(), n);
        let stderr = Numeric::ratio(variance.sqrt(), n.sqrt());
        let raw = summary.stddev() * summary.stddev();
        let adj = stderr * stderr * n;
        AivatDelta {
            series,
            won,
            stderr,
            reduction: if adj > 0.0 { raw / adj } else { 1.0 },
            pvalue: if stderr > 0.0 { 2.0 * Numeric::erf(-mean.abs() / stderr) } else { 1.0 },
        }
    }

    /// The turn's and river's corrections, summed.
    async fn correction(
        &self,
        hand: &HandRecord,
        parts: &[Participant],
        plays: &[Play],
        seat: Position,
    ) -> Result<Utility, ArenaError> {
        let mut walker = Replayer::new(hand, parts, plays)?;
        let villain_seat = 1 - seat;
        let hero_hole = parts
            .iter()
            .find(|p| p.seat() == seat)
            .map(parlor::Participant::hole)
            .ok_or(ArenaError::Seat(seat))?;
        let villain_hole = parts
            .iter()
            .find(|p| p.seat() == villain_seat)
            .map(parlor::Participant::hole)
            .ok_or(ArenaError::Seat(villain_seat))?;
        let stacks = Replay::stacks(parts)?;
        let sit = |seat, hole| {
            let reveals = Replay::plays_arrangement(hole, hand.board(), plays);
            Witness::initial_with(Turn::Choice(seat), reveals, stacks, hand.dealer())
        };
        let mut hero_recall = sit(seat, hero_hole);
        let mut villain_recall = sit(villain_seat, villain_hole);
        let hero_hand = deuce::Hand::from(hero_hole);
        let villain_hand = deuce::Hand::from(villain_hole);
        let mut total = 0.0f32;
        for play in plays.iter().filter(|p| p.action().is_choice()) {
            if walker.terminal() {
                break;
            }
            while walker.game().turn() == Turn::Chance {
                if walker.game().street() != Street::Pref
                    && let Some(observed) = walker.peek_deal()
                    && let Some(delta) = self
                        .chance_node_correction(
                            &hero_recall,
                            &villain_recall,
                            walker.game(),
                            deuce::Hand::add(hero_hand, villain_hand),
                            observed,
                            seat,
                        )
                        .await?
                {
                    total += delta;
                }
                walker.deal_one()?;
            }
            hero_recall = hero_recall.try_push(play.action())?;
            villain_recall = villain_recall.try_push(play.action())?;
            walker.apply(play.action())?;
        }
        Ok(total)
    }

    /// Chance-node correction using SQL CTE for batch computation.
    ///
    /// Enumerates all possible deals, maps each to an abstraction bucket via
    /// isomorphism, then computes `E[baseline]` - `observed_baseline` in one query.
    /// Skipped for preflop→flop (C(48,3) = 17,296 deals is too large).
    /// `holes` is both players' pockets, which no deal can produce.
    async fn chance_node_correction(
        &self,
        hero_recall: &Witness,
        villain_recall: &Witness,
        game: &Game,
        holes: deuce::Hand,
        observed: deuce::Hand,
        seat: Position,
    ) -> Result<Option<Utility>, ArenaError> {
        let board = deuce::Hand::from(game.board());
        let mask = deuce::Hand::add(holes, board);
        let n = game.street().next().n_revealed();
        let deals = HandIterator::from((n, mask)).collect::<Vec<deuce::Hand>>();
        if deals.is_empty() {
            return Ok(None);
        }
        // Determine who acts first after the deal (same for all deals)
        let sample = game.try_apply(Action::Draw(deals[0]))?;
        let (recall, hero_acts_next) = match sample.turn() {
            Turn::Choice(s) if s == seat => (hero_recall, true),
            Turn::Choice(_) => (villain_recall, false),
            _ => return Ok(None),
        };
        let pocket = *recall.seen().pocket();
        let isos = deals
            .iter()
            .map(|d| Observation::from((pocket, deuce::Hand::add(board, *d))))
            .map(Isomorphism::from)
            .collect::<Vec<Isomorphism>>();
        let observed_iso = Isomorphism::from(Observation::from((pocket, deuce::Hand::add(board, observed))));
        let Some((avg, obs)) = self
            .0
            .eval_chance_correction(&isos, Past::recalled(recall), recall.choices(), observed_iso)
            .await?
        else {
            return Ok(None);
        };
        Ok(Some(if hero_acts_next { avg - obs } else { obs - avg }))
    }
}
