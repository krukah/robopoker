use deuce::Street;
use kicker::*;
use nlhe::*;
use subgame::Seed;

use crate::Player;

/// Knows the blueprint, and plays what wins the most off it: see [`NlheEncoder::respond`]. It
/// checks and calls until `from`, since a big bet early on wins less than a well-read one later.
pub struct Responder<H>
where
    H: Hindsight,
{
    model: &'static Flagship<H>,
    from: Street,
}

impl<H> Responder<H>
where
    H: Hindsight,
{
    pub fn new(model: &'static Flagship<H>, from: Street) -> Self {
        Self { model, from }
    }

    fn model(&self) -> &'static Flagship<H> {
        self.model
    }

    fn from(&self) -> Street {
        self.from
    }

    fn follow(game: &Game) -> Action {
        if game.may_check() { Action::Check } else { game.snap(game.calls()) }
    }
}

#[async_trait::async_trait]
impl<H> Player for Responder<H>
where
    H: Hindsight,
{
    fn shows(&self) -> bool {
        true
    }

    async fn decide(&mut self, recall: &Witness) -> Action {
        if recall.street() < self.from() {
            Self::follow(&recall.head())
        } else {
            self.model()
                .encoder()
                .respond(self.model().profile(), recall, Seed::of(recall))
        }
    }
}
