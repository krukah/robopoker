use crate::*;
use mccfr::*;

/// Encodes NLHE nodes as [`FullInfo`]: no tables, so Deep CFR on NLHE trains without a database.
#[derive(Debug, Default, Clone, Copy)]
pub struct FullEncoder;

impl CfrSpec for FullEncoder {
    type F = FullInfo;
}

impl Encoding for FullEncoder {
    fn public<P>(&self, game: &NlheGame, past: P) -> FullPublic
    where
        P: IntoIterator<Item = NlheEdge>,
    {
        let game = game.as_ref();
        let history = past
            .into_iter()
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect::<History>();
        let ledger = Ledger::new(game.pot(), game.to_call(), game.stacks(), game.effective());
        FullPublic::new(history, game.choices(history.aggression()), ledger, game.turn(), game.button())
    }

    fn secret(&self, game: &NlheGame, _: NlheTurn) -> FullSecret {
        FullSecret::new(game.as_ref().arrangement().canonical())
    }
}

impl Retrace for FullEncoder {}
