use super::*;
use kicker::*;
use lbr::*;
use mccfr::*;
use nesting::*;
use pokerkit::Chips;
use subgame::*;

/// The local best response to a blueprint `P`, which may bet any size and go on in `D` ways.
pub type Response<'blueprint, P, H, const D: usize> = LocalResponse<Nest<Trained<'blueprint, NlheEncoder<H>, P>>, D>;

impl<H> NlheEncoder<H>
where
    H: Hindsight,
{
    /// What wins the most, at the decision `recall` has come to, off players who keep to
    /// `blueprint`.
    pub fn respond<P>(&self, blueprint: &P, recall: &Witness, seed: Seed) -> Action
    where
        P: Clock<F = NlheInfo<H>> + Sync,
    {
        let head = recall.head();
        match self
            .response::<_, { Bias::COUNT }>(blueprint, recall)
            .respond(Self::replies(recall), &mut seed.rng(recall))
        {
            NestEdge::Game(edge) => head.snap(head.actionize(Edge::from(edge))),
            NestEdge::Off(detour) => detour.action(),
        }
    }

    /// The response to where `recall` has come to, with every bet up to there as the blueprint read
    /// it.
    pub fn response<'blueprint, P, const D: usize>(
        &'blueprint self,
        blueprint: &'blueprint P,
        recall: &Witness,
    ) -> Response<'blueprint, P, H, D>
    where
        P: Clock<F = NlheInfo<H>> + Sync,
    {
        let entry = NlheGrid::entry(recall, recall);
        LocalResponse::new(Nest::new(Trained::new(self, blueprint), &entry), entry, self.ranges(blueprint, recall))
    }

    /// The grid's edges, and what it lacks of the raises that double from the smallest to all-in.
    fn replies(recall: &Witness) -> impl Iterator<Item = LiveEdge> {
        let head = recall.head();
        let depth = recall.aggression();
        std::iter::successors(head.may_raise().then(|| head.to_raise()), |chips| Some(2 * chips))
            .take_while(move |chips: &Chips| *chips < head.to_shove())
            .map(move |chips| Stride::read(head, Action::Raise(chips), depth))
            .filter(|step| Stride::strays(*step))
            .map(Detour::from)
            .map(NestEdge::Off)
            .chain(head.choices(depth).into_iter().map(NlheEdge::from).map(NestEdge::Game))
    }
}
