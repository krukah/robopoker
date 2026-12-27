//! A match played in this process, with no service on the other side.

use crate::stats::*;
use kicker::Dealt;
use kicker::PlayError;
use kicker::Turn;
use parlor::Player;
use pokerkit::B_BLIND;
use pokerkit::Position;

/// So many deals, each played from both seats so that its cards favour neither player, with some
/// of them on at once.
#[derive(Debug, Clone, Copy)]
pub struct Mirror {
    deals: u64,
    sessions: usize,
}

impl Mirror {
    pub fn new(deals: u64, sessions: usize) -> Self {
        Self {
            deals,
            sessions: sessions.max(1),
        }
    }

    /// What `hero` takes off `rival`, a deal to a sample: the mean over its two hands, in big
    /// blinds. Each deal seats players of its own.
    pub async fn play<D, H, R>(self, deal: D, hero: H, rival: R) -> Result<Stats, PlayError>
    where
        D: Fn(u64) -> Dealt + Copy + Send + 'static,
        H: Fn(u64) -> Box<dyn Player> + Copy + Send + 'static,
        R: Fn(u64) -> Box<dyn Player> + Copy + Send + 'static,
    {
        let sessions = (0..self.sessions())
            .map(|session| {
                tokio::spawn(async move {
                    let mut taken = Vec::new();
                    for nth in (session as u64..self.deals()).step_by(self.sessions()) {
                        taken.push(Self::both(&deal(nth), hero(nth).as_mut(), rival(nth).as_mut()).await?);
                    }
                    Ok::<_, PlayError>(taken)
                })
            })
            .collect::<Vec<_>>();
        let mut taken = Vec::new();
        for session in sessions {
            taken.extend(session.await.expect("a session that did not panic")?);
        }
        Ok(Stats::of(taken.into_iter()))
    }

    async fn both(deal: &Dealt, hero: &mut dyn Player, rival: &mut dyn Player) -> Result<f64, PlayError> {
        Ok(f64::midpoint(Self::hand(deal, 0, hero, rival).await?, Self::hand(deal, 1, hero, rival).await?))
    }

    /// One hand with `hero` in `seat`.
    async fn hand(
        deal: &Dealt,
        seat: Position,
        hero: &mut dyn Player,
        rival: &mut dyn Player,
    ) -> Result<f64, PlayError> {
        let mut line = Vec::new();
        loop {
            let game = deal.game(&line)?;
            let Turn::Choice(actor) = game.turn() else {
                return Ok(f64::from(game.settlements()[seat].won()) / f64::from(B_BLIND));
            };
            let ref recall = deal.witness(actor, &line)?;
            line.push(if actor == seat {
                hero.decide(recall).await
            } else {
                rival.decide(recall).await
            });
        }
    }

    fn deals(&self) -> u64 {
        self.deals
    }

    fn sessions(&self) -> usize {
        self.sessions
    }
}
