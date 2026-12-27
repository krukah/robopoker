# neural

Deep CFR over the game-agnostic [`mccfr`](../mccfr) framework: two function approximators replace the regret and strategy tables, and the CFR math stays the same.

> Brown, N., Lerer, A., Gross, S., & Sandholm, T. (2019). **Deep Counterfactual Regret Minimization.** _NeurIPS 2019_. [arXiv:1811.00164](https://arxiv.org/abs/1811.00164)

## Architecture

```mermaid
flowchart LR
  V["RegretNet<br/>V(I,a|θ_p)"] --> D["DeepProfile<br/><i>Profile + Clock</i>"]
  Pi["StrategyNet<br/>Π(I,a|φ)"] --> D
  D --> T["DeepSolver<br/>K external-sampling trees"]
  T -->|"walker: r̃ = v(I,a) − V(I)"| MV[("M_V,p<br/>Reservoir")]
  T -->|"opponent: σᵗ(I)"| MP[("M_Π<br/>Reservoir")]
  MV -->|"fit_regret: every epoch, warm"| V
  MP -->|"fit_strategy: once, at the end"| Pi
```

One epoch reads frozen networks throughout, and only then observes and refits:

```mermaid
sequenceDiagram
  participant S as DeepSolver
  participant P as DeepProfile
  participant N as RegretNet + StrategyNet
  loop each epoch t, one walker p
    S->>P: K traversals
    P->>N: est_regret (memoized per infoset)
    Note over S: TrainingBatch: regret rows at p, strategy rows at opponents
    S->>N: see_regret(p, …) · see_strategy(…)
    S->>N: fit_regret(p), from p's last weights
    Note over P: net_mut clears the memos
  end
  S->>N: fit_strategy(), once
```

| Module | Holds |
|---|---|
| `network/` | `RegretNet` and `StrategyNet`, the approximator traits, and `MockNet`, a tabular implementation of both |
| `memory/` | `Reservoir` (Algorithm R), `Sample`, a row of (infoset, iteration `t`, per-edge target), and `Memories`, the three reservoirs a two-player network keeps |
| `profile.rs` | `DeepProfile<N>`, a `mccfr::Profile` and `mccfr::Clock` over any `N: RegretNet + StrategyNet` |
| `memo.rs` | `Memo`, a sharded read-through cache, and `Predictions<N>`, one per network, so each infoset costs one forward pass per network change |
| `solver.rs` | `DeepSolver`, the training loop. Like `mccfr::Solver`, it extends `mccfr::Grower` |
| `batch.rs` | `TrainingBatch`, the rows captured from each traversal and held until every one has finished |
| `cfr.rs` | `DeepCfr<N, P, S>`, a `DeepSolver` for any encoder `N`, network pair `P`, and sampling scheme `S` |
| `hyperparams.rs` | `DeepHyperParams`, every knob |
| `embedding/` | `Embedder`, a game's only way into a real net: an infoset as `Features`, each edge as an `index` among the net's outputs, and the player whose network answers. A type whose parts are each a `Block` of the input row gets its features by chaining them |
| `candle/` | `CfrNet<X, A, B>`, the real networks, below |

## How it maps onto `mccfr`

| Tabular MCCFR                           | Deep CFR here                                                        |
| --------------------------------------- | -------------------------------------------------------------------- |
| `cum_regret(I, a)` lookup               | `RegretNet::est_regret(I)`                                           |
| regret matching floored at `ε`          | `RegretNet::matched`: when no advantage is positive, play the argmax |
| `averaged_strategy` from `cum_weight`   | `StrategyNet::est_strategy(I)`                                       |
| `Solver::apply` → `R::gain`, `W::learn` | `see_regret` / `see_strategy` → reservoir                            |
| regret discounting (`LinearRegret`)     | loss weighted by `t` (`Sample::weight`)                              |
| tabular `Solver`                        | `DeepSolver`                                                         |

`DeepProfile` implements `Profile` and `Clock`. So `Flow` (reach, `dfs`, regret vectors), `Equilibrium` (exploitability, best response), and every `SamplingScheme` run on networks with no new code.

## Usage

```rust
use kuhn::*;
use mccfr::*;
use neural::*;

let solver = DeepCfr::<KuhnEncoder, MockNet<KuhnInfo>, ExternalSampling>::default()
    .solve(1 << 10);
println!("{}", solver.exploitability());
```

A real network needs only an `Embedder` for the game:

```rust
let solver = DeepCfr::<KuhnEncoder, CfrNet<MyEmbedder>, ExternalSampling>::default()
    .solve(1 << 10);
```

Any other backend implements `RegretNet` and `StrategyNet` on one type and passes it as `P`.

## `CfrNet`

`CfrNet` keeps one advantage net per player, refit on that player's memory every time they walk, and one strategy net fit once at the end. The game enters only through `Embedder`, the device only through `Backend`, the layers only through `Architecture`, and the readout only through `Head`.

[`assets/networks.html`](assets/networks.html) draws these networks: open it in a browser to follow one forward pass for the Kuhn or RPS embedder, see which net answers in each epoch, and walk through one fit. Update it when `CfrNet`, an `Embedder`, or `DeepHyperParams` changes.

```mermaid
flowchart TB
  Net["CfrNet‹X, A, B›"] --> Mem[("Memories<br/>M_V,p per player · M_Π")]
  Net --> Tr["Trainer‹X, B›"]
  Net -->|"advantages: one per player"| Adv["AdvantageNet‹A›<br/>= Fitted‹A, Regret›"]
  Net -->|"strategies: one, at the end"| Str["StrategicNet‹A›<br/>= Fitted‹A, Policy›"]
  Tr --> X["X: Embedder<br/>features · turn · index"]
  Tr --> B["B: Backend<br/>owns the Device"]
  Adv --> A["A: Architecture<br/>default MLP"]
  Str --> A
  Adv --> H["H: Head<br/>Regret: raw · Policy: masked softmax"]
  Str --> H
  P{{"DeepHyperParams::get()"}} -.->|"capacity"| Mem
  P -.->|"steps · batch · rate"| Tr
  P -.->|"width · depth"| A
```

A prediction is one forward pass. The embedder gives every edge a fixed output `index`, so the number of outputs never depends on the infoset; the `Mask` marks the outputs this infoset can play.

```mermaid
flowchart LR
  I["infoset I"] -->|"Embedder::features"| x["Features · 1 × inputs"]
  x -->|"Architecture::forward"| z["logits · 1 × outputs"]
  I -->|"menu, at Embedder::index"| m["Mask · 1 × outputs"]
  z --> h["Head::activate"]
  m --> h
  h -->|"read at each legal output"| o["Over‹Edge, H›"]
```

`CfrNet::save` writes the fitted strategy net to `strategy.safetensors` in a directory, and `CfrNet::load` reads it back into a net with empty memories. The shape comes from the embedder and `DeepHyperParams`, so load under the same settings that saved. Advantage nets refit from memory every epoch, so they are not saved.

A fit continues from the net's last weights under `DeepHyperParams::warm` (the default), or builds into a fresh `VarMap` as the paper does. It then runs AdamW on uniform minibatches toward the paper's `t`-weighted squared error over legal outputs. Weights divide by the memory's mean `t`, not the batch's, so repeated rows keep their weight. Advantage nets fit every epoch on `steps` / `batch` / `rate`; the strategy net fits once, so it gets its own, larger budget (`with_strategy_fitting`). The rate decays linearly to zero over each fit. An advantage fit then solves its readout exactly: the last layer's weighted least squares over every row, as `Normal` equations summed per minibatch and solved by the `Backend`'s `Algebra` (Cholesky in faer on `CPU`). The ridge pulls toward the trained readout, so directions the features never span keep it. The solution serves predictions only; the next warm fit continues from AdamW's own readout. The strategy net's softmax has no closed form, so it keeps the AdamW readout.

Warm fits matter. A fresh fit leaves the sign of a near-zero regret to optimizer noise: on Kuhn, `Q|Open Bet` is dominated but its average regret sits just below zero, and fresh 300-step fits kept it at ~20% (`Q|Open Check` 0.78-0.80) even at 1,000 steps. Warm fits at rate 1e-3 hold it.

So does an exact readout. Regret matching divides by `Σ r⁺`, and late in training regrets shrink to ~0.02 while AdamW's fit error holds near 0.01, set by its rate rather than its gradient noise, so bigger batches do not help. On RPS that flipped some edge's sign on 24% of fits, and Linear CFR weights those late fits most. Decay alone cut the RPS gap from ~0.016 to 0.008-0.010; the solved readout matches `MockNet`'s advantages to four decimals.

Keep the solution out of the weights. Written back, it is tuned to the features exactly, so the next fit's first full-rate steps move the features and the readout amplifies the move. Over thousands of fits that merged Kuhn's `J|Open` and `Q|Open` features, and `Q|Open Check` strayed to ~0.87 in four of five runs.

```mermaid
flowchart LR
  V["last weights, or a fresh VarMap"] -->|"Architecture::build"| F["Fitted‹A, H›"]
  R[("Reservoir‹Sample›")] -->|"uniform minibatch"| T["MiniBatch<br/>Features · Target · Mask · t / mean t"]
  F --> L["Σ t · Σ_a mask · (activate(f(x)) − y)²"]
  T --> L
  L -->|"AdamW step, steps times"| F
```

## Validation

`cargo test -p robopoker-neural` checks Deep CFR against known solutions, the same `kuhn::KuhnNash` and `roshambo::RpsNash` the tabular tests use:

| Test                                    | Network     | Bar                                                                                                      |
| --------------------------------------- | ----------- | -------------------------------------------------------------------------------------------------------- |
| `tests::cfr::kuhn_matches_nash`         | `MockNet`   | exploitability under 0.015 and every pure Kuhn target within 0.03, after 4,096 epochs                    |
| `tests::cfr::rps_matches_nash`          | `MockNet`   | within 0.005 of R 0.4, P 0.4, S 0.2, after 4,096 epochs                                                  |
| `candle::tests::rps_matches_nash`       | `CfrNet`    | the `MockNet` bar (ignored; release). Passes: 0.0043                                                     |
| `candle::tests::kuhn_matches_nash`      | `CfrNet`    | the `MockNet` bar (ignored; release). Passes: exploitability 0.0044-0.0089                               |

`MockNet` is the perfect-network reference: each fit is the exact minimizer of the paper's loss over its memory, so with unbounded memory it reproduces sampled Linear CFR. Where `MockNet` passes and `CfrNet` misses, the gap is function approximation, not the Deep CFR loop. Exploitability alone is too weak a bar: near-indifferent actions cost little to get wrong, so a profile 0.02 exploitable can still miss an equilibrium frequency by 0.1. The Kuhn tests therefore check the pure targets too.
