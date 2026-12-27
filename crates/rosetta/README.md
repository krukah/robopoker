# rosetta

Mechanistic interpretability for the learned abstraction.

[`lloyd`](../lloyd) leaves 512 anonymous k-means centroids, 256 flop buckets and 256 turn buckets, over next-street equity distributions. Nothing about `F::5a` says whether it holds top pair on a dry board or a naked flush draw. This crate gives each bucket a **name** and a **description**, derived from a sample of its own members, and stores them in `mechinterp_v1`.

Preflop buckets (the 169 starting hands) and river buckets (equity bands) are not learned, but run through the same pipeline so that every abstraction has a name. 782 rows total.

## Pipeline

```mermaid
flowchart LR
  ISO[("isomorphism_v1<br/>obs · abs · position")]
  ABS[("abstraction_v1<br/>transitions_v1")]
  OBS["Observation<br/>(128 per bucket)"]
  CEN["Census<br/>population · share · equity μ σ"]
  PRO["Profile<br/>feature → frequency"]
  GLO["Gloss<br/>name + description"]
  OUT[("mechinterp_v1<br/>abs · name · description")]
  ISO -->|"Lexicon::sample<br/>(abs, position) index seek"| OBS
  ABS -->|"Lexicon::census<br/>one grouped scan"| CEN
  OBS -->|"Feature::of"| PRO
  CEN --> PRO
  PRO -->|"Gloss::from"| GLO
  GLO -->|"Glossary — unique names"| OUT
```

```bash
cargo run --release -p mechinterp -- --streets all                 # about a minute, upserts 782 rows
cargo run --release -p mechinterp -- --streets flop --dry --long   # print names and descriptions, write nothing
```

`--streets` defaults to `flop,turn`, and `--samples` to 128 per bucket. Re-run after any re-cluster. The table is `versioned!`, so a new `Version` writes a fresh table and the old glossary stays with the clustering it described.

A `Census` holds the numbers k-means clustered on: the bucket's mass over next-street buckets, weighted by their equity. μ is the bucket's equity, σ how much of the hand's value is still undecided. A `Profile` adds the card-level structure the clustering never saw directly: top pair, a flush draw, a monotone board.

Sampling is an index seek on the dense per-bucket `position` that `lloyd` writes (`idx_isomorphism_v1_abs_pos`), never a scan of the 123M-row river table. The census is one grouped pass over the 54k-row `transitions_v1`. A sampled hand costs one `Strength` evaluation, about 100 ns, plus bit manipulation.

## Naming rules

A name is one class, at most two qualifiers, and the equity band. The thresholds are constants on `Class` and `Gloss`:

| Term | Rule |
|---|---|
| class | The modal made-hand class at ≥ 55%. Failing that, `some pair` when the one-pair classes together clear 55%, or `two pair or better` when the strong classes do, or `one pair or better` when the two families together clear 65%. Failing all that, the modal class at ≥ 40%, and finally `mixed holdings`. |
| kicker | The modal kicker, at ≥ 50% *of paired members*, and only when the class is a pair. |
| high card | `ace high` / `king high` / `queen high` / `jack high` / `overcards`, at ≥ 40%, ranked by lift, and only when at least 40% of the bucket missed. |
| draw | The draw furthest above the street's own rate, among those at ≥ 40%. |
| texture | The board feature furthest above the street's own rate, at ≥ 50% inside the bucket and ≥ 15 points above the street. |
| equity | `· 52%±13` (μ±σ) on the flop and turn, `· 52%` on the river. |

A preflop bucket is a single hand, so its name is that hand's notation (`AKs`). Names that still collide inside a street get their bucket id appended.

`mixed holdings` means the bucket has no dominant structure, which is a lead for a kicker-collapse or stuck-bucket investigation. At `v1` no bucket reaches it.

### Lift, not frequency

Raw frequency names the base rate. Nearly every flop is two-tone and nearly every river board has three ranks inside a five-span. So [`Baseline`](src/baseline.rs) holds the street's own population-weighted feature rates, and qualifiers are chosen by **lift**: how far the bucket sits above its street. Three examples from `v1`:

| Bucket | By frequency | By lift |
|---|---|---|
| `F::4e` | full house, **rainbow board** (95%, base 40%) | full house, **trips board** (95%, base 0.2%) |
| `T::b8` | trips, **two-tone board** (84%, base 70%) | trips, **paired board** (70%, base 33%) |
| `F::4d` | two pair, **connected board** (91%) | two pair, **monotone board** (98%, base 8%) |

Each description also carries a `Distinctive:` clause: the features the bucket runs most above its street, in points.

## Vocabulary

`Feature` is a closed vocabulary of card-level predicates in five groups: made hands (exactly one holds), kicker quality, draws, hero shape, board texture. Each is a pure function of the cards.

- **A pair on the board is not hero's pair.** `Strength` reports the best five cards; the classifier checks whether hero actually holds the paired rank before calling it a pair, and on the river checks whether hero improves on the board at all (`plays the board`).
- **Draws are street-sensitive.** Four to a flush is a draw on the flop and the turn and nothing at all on the river, where every card is out. Straight draws count only the completing ranks hero adds *beyond* what the board already offers, so a board-only open-ender is not credited to hero.
- **An overpair is not overcards.** `overcards` means two live unpaired cards above the board; a pocket pair over the board is a made hand and is named as one. Same for the high-card family: a hand that paired anything is named by its pair.
- **A trips board is its own texture.** It is also a paired board, and both fire — lift decides which one gets said, and on a `222` flop it is never "rainbow".

## Reading it back

| Surface | How |
|---|---|
| Analysis UI (closed-source) | The name captions the bucket's line in the Equity panel, with the description on hover. Fed by `/topology/gloss`. |
| CLI | `convert> mch F::09`, or `mch AsKh~Kd7c2s` to go through the observation. |
| Library | `Lexicon::lookup(abs)` / `Lexicon::glossary(street)` from any crate holding a `Client`. |

The HTTP route takes `{wrt}` and answers `{abs, name, description}` with `abs` in display form (`"F::09"`). It answers **404 when a bucket has no gloss**, which means the pass has not been run against the live clustering. The analysis UI then renders nothing.
