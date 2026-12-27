use crate::*;
use deuce::Street;
use kicker::*;
use nlhe::Runout;
use parlor::Model;
use parlor::Player;
use rand::SeedableRng;
use rand::rngs::SmallRng;
use rand::seq::IndexedRandom;

/// A blueprint that knows nothing, played with dice that can be thrown again.
struct Novice(SmallRng);

impl Novice {
    fn boxed(seed: u64) -> Box<dyn Player> {
        Box::new(Self(SmallRng::seed_from_u64(seed)))
    }

    /// What a response takes off `rival` on the one board, from the river on.
    async fn robbed(deals: u64, rival: fn(u64) -> Box<dyn Player>) -> Stats {
        Mirror::new(deals, 8)
            .play(|nth| Runout::deal(&mut SmallRng::seed_from_u64(nth)), Self::response, rival)
            .await
            .expect("legal play")
    }

    fn response(_: u64) -> Box<dyn Player> {
        Runout::blueprint().responder(Street::Rive)
    }
}

#[async_trait::async_trait]
impl Player for Novice {
    async fn decide(&mut self, recall: &Witness) -> Action {
        let game = recall.head();
        let menu = recall.choices().into_iter().collect::<Vec<_>>();
        game.snap(game.actionize(*menu.choose(&mut self.0).expect("a choice")))
    }
}

/// The seats of a deal cancel out, and a response always answers one hand in one way.
#[tokio::test(flavor = "multi_thread")]
async fn a_response_breaks_even_with_itself() {
    let taken = Novice::robbed(1 << 3, Novice::response).await;
    assert_eq!((taken.hands(), taken.total(), taken.stddev()), (1 << 3, 0.0, 0.0));
}

/// Reading a blueprint that knows nothing beats it by more than luck.
#[tokio::test(flavor = "multi_thread")]
async fn a_response_beats_the_blueprint_it_reads() {
    let taken = Novice::robbed(1 << 6, Novice::boxed).await;
    assert!(taken.lower() > 0.0, "it takes {:.0} ± {:.0}", taken.rate(), taken.confidence());
}
