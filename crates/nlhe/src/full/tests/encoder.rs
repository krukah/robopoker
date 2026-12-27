use super::super::encoder::*;
use crate::*;
use deuce::*;
use kicker::*;
use mccfr::*;
use neural::*;
use pokerkit::Arbitrary;

#[test]
fn retrace_agrees_with_the_game() {
    (0..1 << 10)
        .map(|_| Witness::from(Street::random()))
        .for_each(|witness| {
            witness
                .walk()
                .enumerate()
                .filter(|(_, stride)| stride.turn().is_choice())
                .zip(FullEncoder.retrace(&witness))
                .for_each(|((depth, stride), choice)| {
                    let info = choice.info();
                    let game = stride.game();
                    let subgame = info
                        .public()
                        .history()
                        .edges()
                        .map(Edge::from)
                        .fold(Subgame::default(), Subgame::flow);
                    assert_eq!(info.public().history().length(), depth);
                    assert_eq!(info.street(), game.street());
                    assert_eq!(info.public().turn(), game.turn());
                    assert_eq!(
                        info.public().ledger(),
                        Ledger::new(game.pot(), game.to_call(), game.stacks(), game.effective())
                    );
                    assert!(
                        CfrInfo::menu(info)
                            .map(Edge::from)
                            .eq(game.choices(subgame.aggression()))
                    );
                });
        });
}

#[test]
fn cards_are_canonical_and_split_by_street() {
    (0..1 << 10)
        .map(|_| Witness::from(Street::random()))
        .for_each(|witness| {
            let cards = FullEncoder
                .encode(&NlheGame::from(witness.head()), std::iter::empty())
                .secret()
                .cards();
            assert_eq!(cards.observation(), Observation::from(Isomorphism::from(witness.head().sweat())));
            assert_eq!(cards.street(), witness.street());
        });
}

#[test]
fn deep_cfr_walks_full_infosets() {
    let solver = DeepCfr::<FullEncoder, MockNet<FullInfo>, ExternalSampling>::default().solve(2);
    let tree = solver.tree(0);
    assert!(tree.partition().len() > 1);
}
