//! Local best response (Lisý & Bowling, 2017): play that exploits a blueprint one decision at a time.
//!
//! What [`LocalResponse`] wins off a blueprint is a lower bound on what a best response would, and it
//! needs neither the whole tree nor the blueprint's own abstraction. It holds real hands, and may
//! make any move its source can play.

mod local_response;

pub use local_response::*;
