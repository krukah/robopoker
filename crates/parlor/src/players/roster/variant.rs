//! What a server needs of a [`Variant`], kept out of `pokerkit` so the browser client need not pull
//! in `bouncer`, `nlhe` and `vitals`.
use super::Agent;
use super::Fish;
use super::Model;
use super::*;
use crate::Player;
use bouncer::Member;
use bouncer::User;
use pokerkit::Adversary;
use pokerkit::Bot;
use pokerkit::ID;
use pokerkit::Variant;
use vitals::KeyValue;

/// A [`Variant`] as an account, a set of metric labels, and a player.
pub trait VariantExt {
    fn email(self) -> String;
    fn id(self) -> ID<Member>;
    fn member(self) -> Member;
    fn user(self) -> User;
    fn keys(self) -> [KeyValue; 3];
    fn into_player(self, model: Option<&'static dyn Model>) -> Box<dyn Player>;
}

impl VariantExt for Variant {
    fn email(self) -> String {
        format!("{}@robopoker.io", self.label())
    }

    fn id(self) -> ID<Member> {
        ID::from(self.uuid())
    }

    fn member(self) -> Member {
        Member::new(self.id(), self.username(), self.email())
    }

    fn user(self) -> User {
        User::Auth(self.member())
    }

    /// The label and both choices. The fish makes neither, and says `n/a` so that every series
    /// carries the same keys.
    fn keys(self) -> [KeyValue; 3] {
        let choice = |on: fn(Bot) -> bool| match self.bot().map(on) {
            None => "n/a",
            Some(true) => "on",
            Some(false) => "off",
        };
        [
            KeyValue::new("variant", self.label()),
            KeyValue::new("search", choice(Bot::search)),
            KeyValue::new("dirac", choice(Bot::dirac)),
        ]
    }

    /// Panics if a bot has no blueprint to play from.
    fn into_player(self, model: Option<&'static dyn Model>) -> Box<dyn Player> {
        match self {
            Self::Fish => Box::new(Fish),
            Self::Bot(bot) => Box::new(Agent::new(bot, model.expect("a bot plays from a blueprint"))),
        }
    }
}

impl AdversaryExt for Adversary {
    fn id(self) -> ID<Member> {
        ID::from(self.uuid())
    }

    fn member(self) -> Member {
        Member::new(self.id(), self.username(), self.email())
    }
}
