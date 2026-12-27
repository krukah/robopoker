//! A running backend as an [`Oracle`], for duelling without database credentials.
//!
//! [`crate::mind`] is the fast path: an in-memory blueprint answers a lookup in microseconds.
//! It needs `$DB_URL`, and the production database is private.
//!
//! Worlds of one spot repeat most of their lookups, so answers are cached: each hit saves a round
//! trip.

use kicker::ApiSolved;
use kicker::Edge;
use kicker::Witness;
use kicker::dto::GetPolicy;
use phh::Oracle;
use phh::Policy;
use pokerkit::Bot;
use pokerkit::Probability;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::sync::Mutex;

/// Threads issuing blueprint lookups. The backend answers in a couple of
/// milliseconds and the wall clock is round trips; past this a shared
/// deployment starts to notice.
const LANES: usize = 32;

/// Threads issuing subgame solves. Each one burns roughly a second of backend
/// CPU rather than a map read, so this is a courtesy limit on a deployment that
/// is also serving the analysis UI — not a throughput choice.
const SOLVE_LANES: usize = 8;

/// The strategy API, with the round trips memoized.
pub struct Remote {
    client: reqwest::Client,
    handle: tokio::runtime::Handle,
    cache: Mutex<HashMap<String, Policy>>,
    api: String,
    bot: Bot,
}

impl Remote {
    pub fn new(api: &str, bot: Bot) -> Self {
        Self {
            client: reqwest::Client::new(),
            handle: tokio::runtime::Handle::current(),
            cache: Mutex::new(HashMap::new()),
            api: api.to_string(),
            bot,
        }
    }

    fn client(&self) -> &reqwest::Client {
        &self.client
    }

    fn handle(&self) -> &tokio::runtime::Handle {
        &self.handle
    }

    fn cache(&self) -> &Mutex<HashMap<String, Policy>> {
        &self.cache
    }

    fn api(&self) -> &str {
        &self.api
    }

    fn bot(&self) -> Bot {
        self.bot
    }

    /// `/policy` is a map lookup; `/solve` runs a real CFR re-solve, seconds of *backend* CPU.
    pub fn route(&self) -> &'static str {
        if self.solves() { "solve" } else { "policy" }
    }

    /// Whether every lookup costs a CFR re-solve rather than a map read.
    pub fn solves(&self) -> bool {
        self.bot().search()
    }

    /// Queries answered from cache rather than over the wire.
    pub fn hits(&self) -> usize {
        self.cache().lock().as_deref().map_or(0, HashMap::len)
    }

    /// The policy a bot of this kind plays. The backend has no dirac route, so the likeliest action
    /// is taken here.
    fn sharpen(&self, policy: &BTreeMap<Edge, Probability>) -> Policy {
        if self.bot().dirac() {
            nlhe::Strategy::argmax_of(policy).into_iter().collect()
        } else {
            policy.clone().into_iter().collect()
        }
    }

    async fn ask(&self, query: &GetPolicy) -> Result<Option<ApiSolved>, reqwest::Error> {
        self.client()
            .post(format!("{}/strategy/{}", self.api(), self.route()))
            .json(query)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }
}

impl Oracle for Remote {
    /// A failed request is indistinguishable from an unreached information set
    /// here, and both are counted the same way — as a miss on the [`phh::Wager`]
    /// that asked. The report prints the total.
    fn policy(&self, witness: &Witness) -> Policy {
        let query = GetPolicy::from(witness);
        let Ok(key) = serde_json::to_string(&query) else {
            return Policy::default();
        };
        if let Some(policy) = self.cache().lock().ok().and_then(|c| c.get(&key).cloned()) {
            return policy;
        }
        let policy = self
            .handle()
            .block_on(self.ask(&query))
            .ok()
            .flatten()
            .map_or_default(|solved| self.sharpen(solved.played(witness).policy().accumulated()));
        if let Ok(mut cache) = self.cache().lock() {
            cache.insert(key, policy.clone());
        }
        policy
    }
}

impl Remote {
    /// Duels `spots` across [`LANES`] threads, since each one's lookups are serial.
    ///
    /// Runs on plain OS threads rather than tokio tasks: [`Oracle::policy`] is
    /// synchronous, and blocking on a runtime handle is only legal from a thread the
    /// runtime does not own.
    pub fn ledger(remote: &Remote, spots: &[phh::Spot], worlds: usize, seed: u64) -> phh::Ledger {
        let lanes = if remote.solves() { SOLVE_LANES } else { LANES }.min(spots.len().max(1));
        std::thread::scope(|scope| {
            spots
                .chunks(spots.len().div_ceil(lanes))
                .map(|chunk| {
                    scope.spawn(move || {
                        chunk
                            .iter()
                            .filter_map(|spot| {
                                phh::Duel::play(&remote, spot, &phh::Duel::worlds(spot, worlds, seed), seed)
                            })
                            .collect::<Vec<_>>()
                    })
                })
                .collect::<Vec<_>>()
                .into_iter()
                .filter_map(|lane| lane.join().ok())
                .flatten()
                .collect()
        })
    }
}
