use super::*;

/// A token that is no [`Bot`]'s label.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
#[error("no bot is called that; the bots are {}", Bot::ALL.map(Bot::label).join(", "))]
pub struct UnknownBot;
