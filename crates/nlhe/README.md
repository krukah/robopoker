# nlhe

No-Limit Hold'em for [`mccfr`](../mccfr), over the [`kicker`](../kicker) engine. How a live game state becomes a policy lookup:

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
| `cfr/` | The `Flagship` configuration of `Tabular<NlheEncoder, …>`, the `NlheSolver` queries, `NlheEncoder`, and its live re-solve: `NlheEncoder::live`, `Detour` (a bet that left the grid) and `Bias` (the continuations). `NlheEncoder::respond` is the [local best response](../lbr) to a blueprint. `FrontierHyperParams` sets how hard a `Bias` leans and the rollouts per price |
| `blueprint/` | Trained-strategy views: `Strategy`, `Record`, `Lookup`, and the DB-backed `LazyBlueprint` |
| `store/` | PostgreSQL I/O (`server` feature): `Source`, `Sink`, the binary-COPY `Wire`, and the blueprint table `NlheBlueprint` |
| `full/` | `neural` feature: `FullInfo` (whole-hand history, `Ledger` of chips, canonical `Arrangement` of cards), built only by the table-free `FullEncoder`; each part is a `neural::Block`, so `NlheEmbedder` is `FullInfo`'s own 918-wide block, with the 18-edge grid as outputs. |

## Info Set Memory (`--lookback`)

The key is generic over what it keeps of the betting: `NlheInfo<H>`, `NlhePublic<H>`, `NlheEncoder<H>`, `Flagship<H>`, each defaulting to `H = Myopic`. `H` is a `kicker::Hindsight`: it owns the current street's edges and as much of the earlier streets as its lookback reads. Every lookback builds on `Myopic`, so its packed words begin with the street's.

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
| `street` | `Myopic` | nothing | none |
| `initiative` | `Initiative` | pot at the start of the street (log₂ bucket) + who raised last on the street before | `_initiative` |
| `summary` (default) | `Gist` | pot + one `Line` per earlier street (raise count capped at 2, last raiser), nearest street first | `_summary` |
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

`--slow` trains `street` only, and refuses the default lookback. `nlhe::Past::recalled` keys DB lookups under the active lookback, and every lookback stores `past` as `BYTEA` of its words, little-endian. Any lookback but `street` adds a `LOOKBACK` term to the fingerprint. Pair `full` with the `taper` or `narrow` regime to keep the tree tractable.

## Bet Sizing Abstraction

A `Grid` is the raises one `(street, depth)` cell offers, and the active `Regimen` is the only place they are chosen:

```rust
pub enum Grid {
    Opening(&'static [Chips]),  // big blinds: the preflop opens, as Edge::Open(3)
    Raising(&'static [usize]),  // pot fractions, as indices into RAISES: Edge::Raise(1:2)
}
```

`Edge::raises(street, depth)` lists the cell's edges, and `Edge::Shove` is on offer whatever the menu. The tables, one row per street and depth, are `PLURIBUS_INDICES`, `TAPER_INDICES` and `NARROW_INDICES` in `crates/pokerkit/src/consts.rs`. `taper` and `narrow` keep Pluribus preflop and only remove sizes after it.

What the `pluribus` menu rests on, measured by [`phh`](../phh) over the published Pluribus hands:

- **3-bets reach 3:1.** 63% of Pluribus 3-bets exceed 2:1, and without 3:1 the next rung is all-in.
- **4-bets reach 2:1.** Every Pluribus 4-bet exceeds 1:1.
- **The flop has no 3:4.** Pluribus never plays it (0 of 3,059).
- **Opens go to 5 BB**, wider than Pluribus's 2.0–2.5. Preflop trains well, so the extra width is harmless.

Neither the menu nor the info-set key has an SPR axis. Pot-relative sizing already scales with stack depth (at SPR 1 a pot-sized bet *is* all-in), and Pluribus, Libratus, DeepStack, Slumbot and GTOWizard publish no menu conditioned on SPR either.

Do not confuse `Odds`, a bet size relative to the pot, with `kicker::SPR`, the stack-to-pot ratio in four buckets. `SPR` is only shown (`ApiStrategy.spr`) and checked (litmus `expected_spr`).
