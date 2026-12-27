use super::*;
use deuce::Hand;
use deuce::HandIterator;
use deuce::Observation;
use kicker::*;
use mccfr::*;
use std::collections::BTreeMap;

/// Hold'em queries over a blueprint: keys, per-hand strategies and range posteriors at a live hand.
pub trait NlheSolver<H = Myopic>: Solver<F = NlheInfo<H>, N = NlheEncoder<H>>
where
    H: Hindsight,
{
    /// The info set at a live hand's current decision.
    fn key(&self, recall: &Witness) -> NlheInfo<H> {
        NlheInfo::from((recall, self.encoder().abstraction(&recall.seen())))
    }

    /// How many of `subject`'s own decisions [`Suppose::reach`] multiplies
    /// over. Card-independent — the action history is fixed — so a single
    /// count describes the whole posterior. Zero means every candidate hand
    /// got an empty product, and [`Self::observations`] is reporting the
    /// uniform prior over `deck − board`, not anything the blueprint learned.
    fn decisions(&self, recall: &Witness, subject: NlheTurn) -> usize {
        recall
            .plays()
            .filter(|ply| NlheTurn::from(ply.seat()) == subject)
            .count()
    }

    /// Blueprint policy for every concrete private holding still compatible
    /// with the public board. A client may then fold suit-distinct combos
    /// into its 169-cell range grid without erasing board-specific strategy.
    fn strategies(&self, recall: &Witness) -> Vec<Combo> {
        let board = *recall.seen().public();
        let public = NlhePublic::recalled(recall);
        let names = public
            .menu()
            .map(|edge| (edge, recall.name(recall.reply(Edge::from(edge)))))
            .collect::<BTreeMap<_, _>>();
        HandIterator::from((2, board))
            .map(|hole| Observation::from((hole, board)))
            .map(|seen| {
                let info = NlheInfo::new(public, NlheSecret::from(self.encoder().abstraction(&seen)));
                Combo::new(
                    seen,
                    self.profile().averaged_strategy(&info).into_iter().fold(
                        BTreeMap::new(),
                        |mut played, Scored(edge, mass)| {
                            *played.entry(names[&edge]).or_default() += mass;
                            played
                        },
                    ),
                )
            })
            .collect()
    }

    /// Normalized hole-card-level posterior over `subject`'s hand — the shared body of
    /// `/strategy/range` ([`NlheTurn::opponent`]) and `/strategy/signalled`
    /// ([`NlheTurn::narrator`]). Clients care about hole cards rather than the buckets CFR
    /// solves at, so there is no projection.
    fn observations(&self, recall: &Witness, subject: NlheTurn) -> Posterior<Observation> {
        let board = *recall.seen().public();
        self.encoder()
            .candidates(recall, NlheTurn::narrator(recall))
            .map(|hole| {
                Scored(
                    Observation::from((Hand::from(hole), board)),
                    self.encoder().reach(self.profile(), recall, subject, hole),
                )
            })
            .collect::<Posterior<_>>()
            .normalize()
    }
}

impl<H, R, W, S> NlheSolver<H> for Tabular<NlheEncoder<H>, R, W, S, 128>
where
    H: Hindsight,
    R: RegretSchedule,
    W: WeightSchedule,
    S: SamplingScheme,
{
}
