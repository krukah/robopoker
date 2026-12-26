use crate::World;
use mccfr::Scored;

/// A secret, its reach, and the world it was put in.
#[derive(Debug, Clone, Copy)]
pub struct Placed<Y>(pub World, pub Scored<Y>);
