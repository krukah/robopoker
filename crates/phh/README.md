# phh

Poker Hand History parsing, chip-exact replay, and the 6-max → 2-max reduction
used to evaluate a heads-up blueprint against multiway logs.

Written for the 10,000 hands published with Brown & Sandholm (2019). The commands look for them in
a sibling checkout, `../phh-dataset/data/pluribus`.

## What the dataset gives you

Every hand is a TOML document with a flat `actions` list.

| | |
|---|---|
| hands | 10,000 (92 directories, one per session) |
| hole cards | **all six players', in all 10,000 hands** — `d dh p3 KcJh` |
| board | however far the dealer got: 0 cards in 4,662 hands, 3 in 1,484, 4 in 1,106, **5 in 2,748** |
| stacks | `starting_stacks` and `finishing_stacks`, so every hand's ground-truth P&L |
| structure | `blinds_or_straddles`, `min_bet`, `antes`, `players` (six named seats) |
| actions | `f` fold, `cc` check/call, `cbr <to>` bet/raise-to, `d db <cards>` deal board, `sm` show/muck |

**There is no hidden information.** The file deals every hole card face-up, whether or not the hand
reached showdown (only 1,673 hands carry an explicit `sm`). So a rollout only ever has to sample the
streets the dealer never ran out.

The corpus does **not** contain Pluribus's strategy, its ranges, any counterfactual, or what the
others would have done facing an action nobody took. That absence is why
[Tier 3](#tier-3-what-a-decision-was-worth) exists.

## Architecture

```mermaid
flowchart TD
    FILES[(".phh files")] -->|parse| REC["Record<br/>typed TOML + Step list"]
    REC -->|replay| OUT["Outcome<br/>finishing stacks, Node list"]
    REC -->|"walk::&lt;6&gt;"| TRACE["Trace<br/>engine structural diff"]
    OUT --> TRACE
    OUT -->|"shape / reduce"| SHAPE["Shape, Reduction<br/>does this hand fit our tree?"]
    OUT -->|calibrate| CAL["Calibration<br/>observed sizes vs. raise grid"]
    SHAPE -->|project| PROJ["Projection<br/>substituted heads-up preflop"]
    PROJ -->|spots| SPOT["Spot<br/>one decision: witness + game + cards"]
    SPOT -->|"Verdict / Agreement"| AGREE["did we choose the same?"]
    SPOT -->|"worlds → duel → Ledger"| DUEL["what was it worth?"]
    ORACLE[["Oracle<br/>Witness → Policy"]] --> AGREE
    ORACLE --> DUEL
    KICK[("kicker::GameN&lt;6&gt;<br/>Grid::at")] --> TRACE
    KICK --> CAL
```

`replay` is the conformance oracle and is deliberately independent of `kicker`;
`walk` is the same hands run *through* `kicker` to diff the two.

Everything downstream of `Spot` asks a strategy through one synchronous `Witness → Policy` method,
[`Oracle`](src/judge/oracle.rs). Every bot satisfies it through `parlor::Agent::policy`, and so does
an HTTP client, so this crate depends on neither the blueprint nor the database. An oracle has no
memory, so a bot that searches is scored here without the notes it takes in live play.

| Module | Holds |
|---|---|
| `history/` | `.phh` → `Record` / `Step`, chip-exact `Replay` → `Outcome` / `Node`, and `Trace` (the `kicker` walk) |
| `reduce/` | `Shape`, `Seats`, `Reduction`, `Projection`, and the `Spot`s they yield |
| `sizing/` | Tier 1: `Calibrate` → `Calibration` of `Cell`s against the raise `Grid` |
| `judge/` | `Oracle` and its `Policy` answer; Tier 2 `Verdict` / `Agreement` |
| `rollout/` | Tier 3: `World` runouts, `Playout`, `Wager`, `Duel`, `Ledger` |

## Tier 3: what a decision was worth

At each logged decision, `duel` plays the hand out twice with **our own** strategy on both seats,
once behind their action and once behind ours, in the same cards:

```mermaid
flowchart LR
    D["logged<br/>decision"] --> T["their action"] --> RT["our strategy plays it out"] --> CT["chips"]
    D --> O["our action"] --> RO["our strategy plays it out"] --> CO["chips"]
    CT --> DELTA["δ = theirs − ours<br/>big blinds"]
    CO --> DELTA
```

**δ > 0 means that we are not converged at that node**: the log found a better move than ours,
against ourselves. The mean of δ is a lower bound on our own exploitability, so lower is better.
[`duel.md`](src/doc/duel.md) gives the argument, the scale and the biases.

## Two chip scales, on purpose

| | blinds | stack | type |
|---|---|---|---|
| PHH / Pluribus | 50 / 100 | 10,000 | `phh::Amount` = `i32` |
| engine | 1 / 2 | 200 | `pokerkit::Chips` = `i16` |

Both games are 100bb with a half-blind small, so the conversion is a pure unit change at 50× coarser
granularity. It stays a conversion because a six-way all-in pot is 60,000 chips, which overflows
`i16`, and the engine's blinds are compile-time constants. Two consequences shape the API:

- **`replay` settles in `Halves`** (`i64` half-chips), because a two-way split of
  an odd pot lands on a half chip and PHH logs it as `10112.5`. Eight Pluribus
  hands do exactly that.
- **`walk` reads all-in off the log, not off the divide.** A shove of 8,975 chips
  divides to 179.5 engine chips; truncating leaves a phantom half chip behind and the
  hand never terminates. `Node::is_shove` settles the question before any rounding.

## Sizing convention

`Node::pot_fraction` and `Node::bb_units` measure raises the way `kicker`
measures them, which is not the way a poker player would:

- `Action::Raise(chips)` is an **increment from the actor's current stake**,
  denominated against `Game::pot()` **before** the action. A raise facing a bet
  therefore includes the call in its numerator and excludes it from its
  denominator.
- `Edge::Open(n)` puts in `n` big blinds, so the preflop opening row is measured
  in big blinds put in now — 2.1bb from UTG and 1.6bb from the small blind can
  be the same `cbr 210`.

The numbers have to describe the anchors that `Raise::translate` picks between.

## The 6-max → 2-max reduction

A hand reduces to our tree when two players see the flop and they are not the two blinds: blind
against blind has the postflop action order inverted. The reduction drops the dead money of a folded
blind, and `Reduction` carries the flop pot so a caller can absorb the difference in the preflop.
[`project.md`](src/doc/project.md) gives the argument and the counts.

## Running it

```bash
cargo run --release -p phh-cli -- conform      # settlement + turn order + engine structure
cargo run --release -p phh-cli -- calibrate    # observed bet sizes vs. the raise grid
cargo run --release -p phh-cli -- calibrate --player Pluribus
cargo run --release -p phh-cli -- agree --player Pluribus   # did we choose the same? (asks --api)
cargo run --release -p phh-cli -- duel  --player Pluribus   # what was it worth? (needs $DB_URL, or --api)
```

`--data` (or `$PHH_DATA`) points at the corpus. `--others` inverts `--player`, which is the control.

`agree` queries a running backend over HTTP, one request per decision. `--api`
(or `$PHH_API`) names the backend and defaults to `https://robopoker.io`. `duel`
hydrates the blueprint from `$DB_URL` instead: it makes on the order of a million
policy lookups and cannot afford a round trip in front of each one. `duel --api
<url>` asks a backend anyway, which is slower per lookup but needs no credentials.
Pick the bot with `--bot` (`blueprint`, `blueprint+dirac`, `search`, or
`search+dirac`). A searching bot re-solves the subgame at every rollout
decision, which is only affordable alongside a small `--limit`.

To exercise the rollout machinery without any credentials, duel the corpus against a strategy that
always checks or calls. Folds and shoves must score large positive deltas and checks exactly zero;
anything else is a bug in the plumbing.

```bash
PHH_DATA=… cargo run --release -p phh --example rollout
```
