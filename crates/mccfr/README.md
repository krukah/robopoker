# mccfr

Game-agnostic Monte Carlo CFR. The No-Limit Hold'em side lives in [`nlhe`](../nlhe), and the sessions that train a blueprint in [`forge`](../forge).

## Flagship Solver Configuration

The production NLHE solver is `Flagship` (`crates/nlhe/src/cfr/flagship.rs`):

```rust
pub type Flagship<H = kicker::Myopic> = Tabular<
    NlheEncoder<H>,   // H: what the infoset key keeps of earlier streets
    LinearRegret,     // Linear CFR = DCFR(1,1,1), the variant used by Pluribus
    LinearWeight,     // Linear weighting of the average strategy
    PluribusSampling, // Probabilistic pruning with exploration
    128,              // trees per batch
>;
```

Each schedule is a type parameter:

| Parameter | Choices | A `subgame` solve uses |
|---|---|---|
| `R: RegretSchedule` | `LinearRegret`, `DiscountedRegret` (DCFR α=1.5, β=0.5), `FlooredRegret` (CFR+), `SummedRegret` (vanilla), `AsymmetricRegret` (only negative regret decays) | `LinearRegret`. It has to be `Additive` (linear or summed), so that `Profile::action_value` can read a mean off it |
| `W: WeightSchedule` | `ConstantWeight`, `LinearWeight`, `QuadraticWeight`, `ExponentialWeight` | `LinearWeight` |
| `S: SamplingScheme` | `ExternalSampling`, `TargetedSampling`, `PrunableSampling`, `PluribusSampling`; `VanillaSampling` grows the whole tree, for exploitability only | `ExternalSampling` |
| `B`, trees per batch | any | `SubgameHyperParams::batch`, 32 by default |

A regret discount counts the info set's own visits, and a weight counts epochs. Trees reach most hold'em info sets rarely, so a discount counted in epochs would nearly never apply: on Leduc, at one tree a batch, linear regret then ends at 0.205 antes a hand instead of 0.131, no better than none.

## Implement this, get everything

[`assets/type-map.html`](assets/type-map.html) is an interactive map of every type below: open it in a browser and click a node for its associated items, required and provided methods, and implementors. Update its `NODES` and `VIEWS` tables when a trait in it changes.

Every capability past a game's own definition is a blanket or generic impl. There are three entry points, depending on what you are adding.

In both diagrams: **amber** you implement · **slate** you pick · **blue** storage traits · **green, dashed** blanket impls you get free · **teal** structs the framework supplies · **rose** `subgame`. Rounded boxes are traits, square boxes are types, the hexagon is an adapter trait whose behavior comes from its blankets. A solid arrow means _names_ or _implements_, a dotted arrow a blanket impl, a thick arrow _holds_. Arrows point from an ingredient to what it builds.

```mermaid
flowchart TB
  subgraph tree["tree construction"]
    direction TB
    T("CfrTurn"):::yours
    E("CfrEdge"):::yours
    G("CfrGame<br/><i>type T · type E</i>"):::yours
  end
  subgraph info["information"]
    direction TB
    Y("CfrSecret"):::yours
    X("CfrPublic<br/><i>type G</i>"):::yours
    I("CfrInfo<br/><i>type X · type Y</i>"):::yours
  end
  Enc("N: Encoding<br/><i>type F · public · secret</i>"):::yours
  subgraph pick["you pick"]
    direction LR
    R("R: RegretSchedule"):::policy
    W("W: WeightSchedule"):::policy
    S("S: SamplingScheme"):::policy
  end
  Tab["Tabular#lt;N, R, W, S, B#gt;"]:::generic
  Book["Book#lt;N::F#gt;"]:::generic
  Data{{"Store"}}:::access
  Access("Profile · Storage · Clock"):::access
  Math("Flow · Equilibrium · Solution"):::free
  Solver("Solver"):::access
  T -->|"type T"| G
  E -->|"type E"| G
  G -->|"type G"| X
  X -->|"type X"| I
  Y -->|"type Y"| I
  I -->|"type F"| Enc
  Enc --> Tab
  pick --> Tab
  Book ==> Tab
  Book --> Data
  Data -.-> Access
  Access -.-> Math
  Tab --> Solver
  Math --> Solver
  classDef yours fill:#fde68a,stroke:#b45309,color:#1c1300
  classDef policy fill:#e2e8f0,stroke:#475569,color:#0f172a
  classDef access fill:#bfdbfe,stroke:#1d4ed8,color:#0b1b3a
  classDef free fill:#bbf7d0,stroke:#15803d,color:#052e16,stroke-dasharray:4 3
  classDef generic fill:#a5f3fc,stroke:#0e7490,color:#082f36
```

### A new game

Implement these. Solving a subgame takes a few more, listed in [`subgame`](../subgame/README.md#what-a-new-game-implements).

| Trait                                    | On                                               | Required items                                        |
| ---------------------------------------- | ------------------------------------------------ | ----------------------------------------------------- |
| `CfrTurn` (+ `From<usize>`)              | your turn type                                   | `chance`, `terminal`, `players`                       |
| `CfrEdge` (+ `monge::Support`)           | your edge type                                   | none (`default_regret` optional)                      |
| `CfrGame`                                | your game state                                  | `type T`, `type E`, `turn`, `apply`, `payoff` (`deals` for a game with chance nodes) |
| `Rooted`                                 | your game state                                  | `root` (`exploitability_root` optional)                |
| `CfrPublic`                              | the public half of an info set                   | `type G`, `menu`                                      |
| `CfrSecret` (+ `monge::Support`)         | the private half                                 | none (a marker)                                       |
| `CfrInfo`                                | the info set, or use the stock `Composite<X, Y>` | `type X`, `type Y`, `public`, `secret`, `join`        |
| `CfrSpec` + `Encoding`                 | your encoder                                     | `type F = YourInfo`, `public`, `secret`               |
| `Suppose` (optional)                     | your encoder (and `PartialEq` on the game)       | `type Hand`, `type Line`, `candidates`, `bucket`, `suppose` |

Then the solver is a construction, written where it is used:

```rust
let solver = Tabular::<MyEncoder, LinearRegret, LinearWeight, ExternalSampling, 1>::default().solve(trees);
let profile: &Book<MyInfo> = solver.profile();
```

Every info type plays itself (`impl<I: CfrInfo> CfrSpec for I`), so `InfoOf`, `GameOf`, `EdgeOf` and `TurnOf` read through it. `Tabular` is a `Grower` (`tree`, `exploitability`) and a `Solver` (`solve`, `step`, `batch`), and `subgame::Trained::from(&solver)` is the base source of any `subgame` solve over what it learned.

### A new storage backend for tabular regrets

Implement `CfrSpec` and `Store` (five accessors: `encounters_ref`, `encounters_mut`, `epochs_ref`, `epochs_mut`, `store_metrics`). Blanket impls give `Profile`, `Storage` and `Clock`, then all the math above. `Book<F>` is this, for an in-memory map.

### A profile that is not a map

Implement `CfrSpec`, `Profile` and `Clock` directly (add `Storage` to train it). The math traits follow the same way. This is how the subgame `Overlay<V>`, nlhe's database-backed `LazyBlueprint`, and neural's `DeepProfile` plug in.

## Trait Hierarchy

Three layers: an **info type** names the game's types once, **players** declare which info type they play, and the **CFR math** comes free as blanket impls over the storage traits.

### 1. The info type is the root

Each concrete type is named in exactly one place: the game names its turn and edge, the public half names the game, and the info type names its public half. Every alias is a route down from the info type: `GameOf<X>` is `InfoOf<X>::X::G`, and `EdgeOf` / `TurnOf` read through the game. Pin the info type to fix everything, or label one edge on the route (`F: CfrInfo<X: CfrPublic<G = MyGame>>`) to fix the game and everything below it. No equality points back up the route, because rustc rewrites a bound left to right and never solves one backwards.

Generic structures take the smallest symbol that determines what they hold:

| Parameter    | Structures                                                                                     |
| ------------ | ---------------------------------------------------------------------------------------------- |
| `F: CfrInfo` | `Tree<F>`, `Node<'_, F>`, `InfoSet<F>`, `Decisions<F>`, `Batch<F>`, `TreeBuilder<'_, N, P, S>` |
| `G: CfrGame` | `Leaf<G>`, `Branches<G>`, `Prefix<G>` / `Replay<G>` / `Story<G>`, `DescentOf<G>`               |
| `E: CfrEdge` | `Over<E, K>`, `Decision<E>`                                                                    |

### 2. Players and the math they get

Encoders, profiles and solvers implement `CfrSpec` with one line (`type F = MyInfo;`) and read the rest back through `InfoOf<X>`, `GameOf<X>`, `EdgeOf<X>`, `TurnOf<X>`. Two players agree on a game with one equality: `P: Profile<F = N::F>`.

```mermaid
flowchart TB
  Book["Book#lt;F#gt;"]:::generic
  Custom["LazyBlueprint · DeepProfile"]:::yours
  Overlay["Overlay#lt;V#gt;"]:::sub
  subgraph storage["storage · generic over F"]
    direction TB
    Data{{"Store<br/><i>five accessors</i>"}}:::access
    Ref("Profile<br/><i>read accumulators</i>"):::access
    Time("Clock<br/><i>walker · epoch</i>"):::access
    Mut("Storage<br/><i>write accumulators</i>"):::access
  end
  subgraph math["math · free"]
    direction TB
    Equilibrium("Equilibrium<br/><i>average · exploitability</i>"):::free
    Flow("Flow<br/><i>regret match · reach · EV</i>"):::free
    Sol("Solution<br/><i>Flow + Storage</i>"):::free
  end
  Book --> Data
  Data -.-> Ref
  Data -.-> Time
  Data -.-> Mut
  Custom --> Ref
  Custom --> Time
  Overlay --> Ref
  Overlay --> Time
  Overlay --> Mut
  Ref -.-> Equilibrium
  Ref -.-> Flow
  Time -.-> Flow
  Flow -.-> Sol
  Mut -.-> Sol
  classDef access fill:#bfdbfe,stroke:#1d4ed8,color:#0b1b3a
  classDef free fill:#bbf7d0,stroke:#15803d,color:#052e16,stroke-dasharray:4 3
  classDef generic fill:#a5f3fc,stroke:#0e7490,color:#082f36
  classDef sub fill:#fbcfe8,stroke:#be185d,color:#3b0420
  classDef yours fill:#fde68a,stroke:#b45309,color:#1c1300
```

| Trait         | Kind                             | Provides                                                                                      |
| ------------- | -------------------------------- | --------------------------------------------------------------------------------------------- |
| `CfrSpec`     | implement                        | the info type `F`                                                                             |
| `Encoding`  | implement                        | `public` (state and past edges, nearest first) and `secret` (state and player): the two halves of an info set |
| `Profile`     | implement                        | `cum_weight`, `cum_regret`, `sum_regret`, `cum_payoff`, `cum_visits`, epoch `t`               |
| `Storage`     | implement                        | `absorb`, which folds a batch of updates in                                                   |
| `Clock`     | implement, on top of `Profile`   | `increment`; `walker` defaults to `t % players`; sampling hyperparameters                     |
| `Store`     | implement                        | one map + epoch; blanket-provides `Profile`, `Storage`, `Clock`. `Book<F>` is the stock one |
| `Equilibrium` | blanket over `Profile`           | `averaged_policy`, `exploitability`, best response                                            |
| `Flow`     | blanket over `Profile + Clock` | regret matching, reach, `dfs`, regret and policy vectors                                      |
| `AsyncProfile` | blanket over `Solution`, with the `async` feature | the same math, awaited. `forge`'s database `Worker` implements it directly |
| `Solution` | blanket over `Flow + Storage` | the bound `Solver` needs                                                                      |
| `Grower`     | implement                        | `type N`, `type P: Flow`, `type S`, `encoder`, `profile`, `root`; provides `tree`, `exploitability` |
| `Solver`      | implement (or use `Tabular`)     | over `Grower<P: Solution>`: the batch → regret → update loop                              |

### 3. One iteration

`Solver::step` grows `B` trees against one frozen strategy, folds them in together, and advances the epoch once:

```mermaid
flowchart LR
  Build["TreeBuilder<br/>sample game tree"] --> Reg["regret matching<br/>iterated_strategy"]
  Reg --> Walk["walk · counterfactual<br/>values + reach"]
  Walk --> Acc["accumulate<br/>cum_regret · cum_weight<br/><i>per batch, infosets in parallel</i>"]
  Acc --> Inc["increment epoch"]
  Inc -->|next batch| Build
  Acc -.->|periodic| CP[("checkpoint<br/>blueprint → daybook")]
```

Accumulators on `Profile`:

- **`cum_weight`**: accumulated weighted strategy, normalized into the average policy
- **`cum_regret`**: accumulated counterfactual regret, regret-matched into the current policy
- **`cum_payoff`**: running mean of the infoset's value, read at depth-limited frontiers

Strategies derived from them:

- **`iterated_strategy`** (`Profile`): the current iteration's strategy by regret matching
- **`averaged_strategy`** (`Profile`): the historical average, which approximates Nash
- **`sampling_strategy`** (`Flow`): the exploration-adjusted distribution the sampler draws from

### 4. The pure game and its two quotients

`Rules` is the pure game: exact moves, deterministic transitions. An `Approximation` quotients its edges (`coarsen`, with `refine` as the section, though two edges may refine to one move: see `Choice::aliases`) and an `Encoding` quotients its nodes into information sets, in two halves: `public` reads the state and the path, `secret` reads the state for one player, and `encode` is their `CfrInfo::join`. `coarsen` and `public` take the path's abstract edges nearest first, the order a `Node` walks upward, so history lives in the tree, not the state. A game whose edges are already lossless (Kuhn, Leduc, RPS) is its own pure game; NLHE pairs `NlheRules` with `NlheGrid`.

```mermaid
flowchart LR
  M["exact moves<br/>Rules::Move"] -- "Approximation::coarsen" --> E["abstract path<br/>EdgeOf"]
  E -- "Encoding::encode" --> I["information set<br/>InfoOf"]
```

## Solver Hyperparameters (`src/hyperparams/`)

`SamplingHyperParams`, `PruningHyperParams` and `TrainingHyperParams` each have a `Default` and are process-global: `init` sets one once, `get` reads it. Initial regret is the game's `CfrEdge::default_regret`; NLHE's comes from `kicker::BiasHyperParams`.

## Telemetry

The per-tree and per-infoset histograms record one batch in `Solver::SAMPLE_EVERY` (17): recording every batch serialized the rayon workers on the histogram locks. [`vitals`](../vitals/README.md#cost-of-a-metric) has the cost arithmetic.

`mccfr_infoset_size` has no labels on purpose. It is a smoke detector: it tells you that a pathological tail showed up, not which dimension drives it. When it spikes, query the database.
