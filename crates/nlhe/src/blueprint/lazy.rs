//! DB-backed lazy blueprint store for RAM-free subgame solving.
//!
//! [`subgame::SubgameSolver`] touches the blueprint only through [`Profile`] + [`Clock`],
//! over a *bounded* working set: the infosets reachable inside the subtree.
use super::*;
use kicker::*;
use mccfr::units::Accrual;
use mccfr::units::Mass;
use mccfr::*;
use pokerkit::*;
use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::sync::atomic::Ordering;

/// A read-only blueprint that never resides in RAM: each info is fetched on
/// first touch through a blocking `fetch` closure and memoized thereafter.
pub struct LazyBlueprint<H = Myopic> {
    epochs: usize,
    fetch: Box<dyn Fn(NlheInfo<H>) -> Table<NlheEdge> + Send + Sync>,
    memo: Mutex<HashMap<NlheInfo<H>, Table<NlheEdge>>>,
    fetches: AtomicUsize,
}

impl<H> LazyBlueprint<H>
where
    H: Hindsight,
{
    /// `epochs` is the blueprint's trained-iteration count; `fetch` blocks until the info's rows arrive.
    pub fn new(epochs: usize, fetch: impl Fn(NlheInfo<H>) -> Table<NlheEdge> + Send + Sync + 'static) -> Self {
        Self {
            epochs,
            fetch: Box::new(fetch),
            memo: Mutex::new(HashMap::new()),
            fetches: AtomicUsize::new(0),
        }
    }

    /// Distinct infos pulled from the store — the realized working-set size.
    pub fn fetches(&self) -> usize {
        self.fetches_ref().load(Ordering::Relaxed)
    }

    /// Guarantee `info`'s row-set is memoized. One blocking fetch on miss.
    fn hydrate(&self, info: NlheInfo<H>) {
        if self.memo().lock().expect("memo").contains_key(&info) {
            return;
        }
        let table = (self.fetch())(info);
        self.fetches_ref().fetch_add(1, Ordering::Relaxed);
        self.memo().lock().expect("memo").entry(info).or_insert(table);
    }

    /// What is stored for `edge`, or its defaults if it was never trained.
    fn encounter(&self, info: &NlheInfo<H>, edge: NlheEdge) -> Encounter {
        self.hydrate(*info);
        self.memo()
            .lock()
            .expect("memo")
            .get(info)
            .expect("hydrated")
            .read(&edge)
    }

    fn fetch(&self) -> &(dyn Fn(NlheInfo<H>) -> Table<NlheEdge> + Send + Sync) {
        self.fetch.as_ref()
    }

    fn memo(&self) -> &Mutex<HashMap<NlheInfo<H>, Table<NlheEdge>>> {
        &self.memo
    }

    fn fetches_ref(&self) -> &AtomicUsize {
        &self.fetches
    }
}

impl<H> CfrSpec for LazyBlueprint<H>
where
    H: Hindsight,
{
    type F = NlheInfo<H>;
}

impl<H> Profile for LazyBlueprint<H>
where
    H: Hindsight,
{
    fn t(&self) -> usize {
        self.epochs
    }

    fn sum_regret(&self) -> Utility {
        0.0
    }

    fn cum_weight(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Mass {
        self.encounter(info, *edge).weight()
    }

    fn cum_regret(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Accrual {
        self.encounter(info, *edge).regret()
    }

    fn cum_payoff(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> Utility {
        self.encounter(info, *edge).payoff()
    }

    fn cum_visits(&self, info: &InfoOf<Self>, edge: &EdgeOf<Self>) -> u64 {
        self.encounter(info, *edge).visits()
    }
}

impl<H> Clock for LazyBlueprint<H>
where
    H: Hindsight,
{
    fn increment(&mut self) {}

    fn walker(&self) -> TurnOf<Self> {
        NlheTurn::from(0_usize)
    }
}
