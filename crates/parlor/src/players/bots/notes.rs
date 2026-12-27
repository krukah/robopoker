use deuce::Hole;
use kicker::*;
use mccfr::Diary;
use mccfr::Posterior;

/// What a bot did at the decisions it searched, for as long as the hand lasts: where each was, the
/// action it took, and how likely every hand was to take the same.
#[derive(Default)]
pub struct Notes(Vec<(Witness, Action, Posterior<Hole>)>);

impl Notes {
    /// Forgets all but what led to `recall`: other hands, and actions the table never took.
    pub fn follow(&mut self, recall: &Witness) {
        self.0.retain(|(spot, action, _)| {
            recall.follows(spot) && recall.actions().get(spot.actions().len()) == Some(action)
        });
    }

    pub fn jot(&mut self, spot: Witness, action: Action, hands: Posterior<Hole>) {
        self.0.push((spot, action, hands));
    }

    pub fn diary(&self) -> Diary<Hole> {
        self.0
            .iter()
            .map(|(spot, _, hands)| (spot.plays().count(), hands.clone()))
            .collect()
    }
}
