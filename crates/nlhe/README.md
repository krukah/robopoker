# nlhe

No-Limit Hold'em CFR implementation bridging `kicker` and `mccfr`. Game-tree shape and bet-sizing abstraction live here.

How a live game state becomes a policy lookup:

```mermaid
flowchart LR
  Game["Game<br/><i>kicker state</i>"] --> Enc["NlheEncoder<br/><i>abstraction bucket (lloyd)</i>"]
  Enc --> Info["NlheInfo<br/><i>public edges + secret bucket</i>"]
  Info --> Prof["Book#lt;NlheInfo#gt;<br/><i>regret + strategy tables</i>"]
  Prof --> Pol["Policy over NlheEdge<br/><i>Grid: opens / raises</i>"]
```

| Module | Holds |
|---|---|
| `state/` | The CFR newtypes over `kicker`: `NlheEdge`, `NlheGame`, `NlheTurn`, `NlheInfo<H>` = `NlhePublic<H>` + `NlheSecret` |
| `cfr/` | The `Flagship` configuration of `Tabular<NlheEncoder, …>`, the `NlheSolver` queries, `NlheEncoder`, and the subgame samplers `Adapt` / `Nest` |
| `blueprint/` | Trained-strategy views: `Strategy`, `Record`, `Lookup`, and the DB-backed `LazyBlueprint` |
| `store/` | PostgreSQL I/O (`server` feature): `Source`, `Sink`, the binary-COPY `Wire`, and the blueprint table `NlheBlueprint` |
| `full/` | `neural` feature: `FullInfo` (whole-hand history, `Ledger` of chips, canonical `Arrangement` of cards), built only by the table-free `FullEncoder::resume`; each part is a `neural::Block`, so `NlheEmbedder` is `FullInfo`'s own 918-wide block, with the 18-edge grid as outputs. |

## Info Set Memory (`--lookback`)

The key is generic over what it keeps of the betting: `NlheInfo<H>`, `NlhePublic<H>`, `NlheEncoder<H>`, `Flagship<H>`, each defaulting to `H = Myopic`, the historical key. `H` is a `kicker::Hindsight`: it owns the current street's edges and as much of the earlier streets as its lookback reads, recalled in one heap-free pass over the full path that `mccfr::Encoding::public` already passes. Every lookback builds on `Myopic`, so its packed words begin with the street's.

```mermaid
flowchart LR
  Flag["--lookback"] --> Retro["Retrospect::active<br/><i>one match</i>"]
  Retro --> Fast["forge::Launch<br/>FastSession&lt;H&gt;"]
  Retro --> Serve["parlor::Hydration<br/>dyn Model"]
  Fast --> Flag2["Flagship&lt;H&gt;"]
  Serve --> Flag2
  Flag2 --> Info["NlheInfo&lt;H&gt;"]
  Info --> Past["Past<br/><i>past BYTEA</i>"]
```

| `--lookback` | `H` | Keeps, besides the current street | Table suffix |
|---|---|---|---|
| `street` (default) | `Myopic` | nothing: the historical key | none |
| `initiative` | `Initiative` | pot at the start of the street (log₂ bucket) + who raised last on the street before | `_initiative` |
| `summary` | `Gist` | pot + one `Line` per earlier street (raise count capped at 2, last raiser), nearest street first | `_summary` |
| `full` | `Verbatim` | every earlier edge, exactly | `_full` |

### How big each key is

Reachable info sets at 100BB heads-up: each street's distinct public keys times its buckets
(169 / 256 / 256 / 101). `Keyspace::walk` counts the keys by expanding every edge from the
root the way training does, keyed off the path of edges. Regenerate with
`REGIME=<regime> cargo test -p nlhe --release keyspace -- --ignored --nocapture`.

| `--lookback` | `pluribus` | `slumbot` | `taper` | `narrow` |
|---|---:|---:|---:|---:|
| `street` | 181,498 | 136,294 | 118,074 | 91,032 |
| `initiative` | 1,196,276 | 1,218,782 | 561,252 | 412,646 |
| `summary` | 4,407,392 | 4,265,058 | 1,204,108 | 992,520 |
| `full` | 41,896,816 | 38,888,820 | 12,433,332 | 5,447,792 |

Public keys per street (preflop / flop / turn / river) under `pluribus`:

| `--lookback` | Keys |
|---|---|
| `street` | 334 / 204 / 204 / 204 |
| `initiative` | 334 / 1,288 / 2,332 / 2,110 |
| `summary` | 334 / 1,288 / 6,494 / 23,354 |
| `full` | 334 / 5,714 / 49,550 / 274,186 |

Training fills the bound. The `pluribus` street-key run (1.87B iterations) and the summary run
(saturated within its first hour) wrote exactly 181,498 and 4,407,392 info sets: every
reachable key in every bucket.

`kicker::Retrospect::active` is the one place `--lookback` becomes a type: `forge::Launch` trains under it, `parlor::Hydration` serves under it as a `&'static dyn parlor::Model`, and `nlhe::Past::recalled` keys DB lookups under it. Only `--slow` stays on `Myopic`. Any lookback but `street` adds a `LOOKBACK` term to the fingerprint. Every lookback stores `past` as `BYTEA` of its words, little-endian, so tables written before this layout need a rewrite or a `--reset`. Pair `full` with the `taper` or `narrow` regimes below to keep the tree tractable.

## Bet Sizing Abstraction

A `Grid` is the raises one `(street, depth)` cell offers, and the active `Regimen` is the only place they are chosen:

```rust
pub enum Grid {
    Opening(&'static [Chips]),  // big blinds: the preflop opens, as Edge::Open(3)
    Raising(&'static [usize]),  // pot fractions, as indices into RAISES: Edge::Raise(1:2)
}
```

`Edge::raises(street, depth)` lists the cell's edges. The default regime's table is `PLURIBUS_INDICES` in `crates/pokerkit/src/consts.rs`. The grid is keyed only on `(street, depth)` — there is **no SPR axis on the menu**, and the InfoSet key does not carry an SPR bucket. Pot-relative sizing already self-scales with stack depth (1× pot at SPR=1 *is* all-in), and `Edge::Shove` is always available regardless of the menu, so the implicit absorbing state handles the SPR collapse without a dedicated key dimension.

None of the published menus — Pluribus, Libratus, DeepStack, Slumbot, GTOWizard — condition on an SPR bucket.

### Menu per row (Pluribus regime)

| Row | Menu | Source |
|---|---|---|
| Pref/0 (opens) | `OPENS = [2, 3, 4, 5]` BB | Wider than Pluribus's 2.0–2.5 empirical; preflop is well-trained and the extra width is harmless |
| Pref/1 (3-bet) | `[1:1, 2:1, 3:1]` | 63% of Pluribus 3-bets exceed 2:1; without 3:1 the next rung is all-in (measured by [`phh-cli calibrate`](../../bin/phh)) |
| Pref/N (4-bet+) | `[1:1, 2:1]` | Every Pluribus 4-bet exceeds 1:1 |
| Flop/0 | `[1/4, 1/2, 1:1, 2:1]` | GTOWizard SRP-IP menu less `3:4`, which Pluribus never plays (0 of 3,059) |
| Flop/1 | `[1/2, 1:1]` | Pluribus-faithful shrink on 2nd raise |
| Flop/N | `[1:1]` | Raise war |
| Turn/0 | `[1/3, 1/2, 1:1, 2:1]` | Geometric setup, 4 sizes |
| Turn/1 | `[1:1, 2:1]` | |
| Turn/N | `[1:1]` | |
| Rive/0 | `[1/3, 1/2, 1:1, 2:1]` | Polar + block bet |
| Rive/1 | `[1:1, 2:1]` | |
| Rive/N | `[1:1]` | |

### Tapered regimes (`--regime taper | narrow`)

Both keep Pluribus preflop and only remove sizes after it (`TAPER_INDICES`, `NARROW_INDICES`); an empty row leaves Shove as the only raise. Sizes per first bet / first raise / later raises:

| Regime | Flop | Turn | River |
|---|---|---|---|
| `pluribus` | 4 / 2 / 1 | 4 / 2 / 1 | 4 / 2 / 1 |
| `taper` | 4 / 2 / 1 | 2 / 1 / 0 | 1 / 0 / 0 |
| `narrow` | 2 / 1 / 1 | 2 / 1 / 1 | 1 / 1 / 0 |

Their info-set counts under each lookback are in [How big each key is](#how-big-each-key-is).

### Two SPRs (the historical confusion)

- **`Odds`** — a *bet size* relative to the pot, carried by `Edge::Raise`. It was once spelled `SPR(n, d)`.
- **`kicker::SPR`** — discrete 4-bucket *stack-to-pot ratio* (`Committed` / `Low` / `Mid` / `Deep`, boundaries `[1.5, 4.0, 10.0]`), defined at `crates/kicker/src/table/geometry.rs`. Computed from live `Game::geometry()`. **Not on the InfoSet key.** Still surfaced via `ApiStrategy.spr` for display and via the litmus `expected_spr` validator as a sanity check on history-definition chip dynamics.

## Game Tree Constants (`pokerkit`)

- `N` — Number of players: 2, or 6 under the `sixmax` feature
- `STACK` — Starting stack: 200 chips (100 BB)
- `B_BLIND`, `S_BLIND` — Blinds: 2 and 1
- `MAX_RAISE_REPEATS` — Max consecutive raises before tree truncation: 3
- `MAX_PATH_EDGES` — Max edges in one packed `Path` word: 12
