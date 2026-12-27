# subgame

Real-time subgame solving: re-solve the hand from where it stands, and borrow a frozen blueprint for everything else.

It builds on the game-agnostic CFR framework in [`mccfr`](../mccfr). Nothing here, or beneath it, knows about poker, and nothing here counts to two players.

## The idea

```mermaid
flowchart LR
    Now(["the decision to make"]) --> Solve["solve a small game<br/>around it, with CFR"]
    BP[("frozen blueprint")] -. "ranges · first strategy · value past the horizon" .-> Solve
    Solve --> Play["play what it learned"]
```

This is *unsafe* search, as Pluribus does it. Every player is dealt from a range, and the solve trusts those ranges. They come from `mccfr::Suppose`: for every hand a player could have, how likely it was to make each of the player's decisions. The blueprint's average policy says so, except where the hero took a decision from an earlier solve, which `mccfr::Diary` holds.

Three questions are left open, and each has one part that answers it. The two optional parts are crates of their own, so neither can know of the other, or this crate of either:

| Question | Part | Answer |
|---|---|---|
| What is the hand worth where the solve stops? | [`SubgameSolver`](src/solver.rs), here | every player picks one of `D` continuations |
| Which actions exist? | `Nest`, in [`nesting`](../nesting) | the blueprint's menus, and the off-tree actions really taken |
| Which hands can each player hold? | `Exact`, in [`exact`](../exact) | concrete ones, each dealt by its own reach |

## How the parts compose

A [`Source`](src/source.rs) is what a solve is built over: an encoding to key by, a blueprint to start from, and a price for the horizon. `Trained` is the base source, a blueprint and the encoder it was trained with. A wrapper such as `Nest` or `Exact` owns a source and is one. `SubgameSolver` takes the finished stack.

```mermaid
flowchart LR
    T["Trained&lt;N, P&gt;<br/>encoder + blueprint"] --> N["Nest&lt;_&gt;<br/>off-tree actions"]
    N --> E["Exact&lt;_, G&gt;<br/>concrete hands"]
    E --> S["SubgameSolver&lt;_, D&gt;<br/>horizon + CFR loop"]
    S --> H["Harvested<br/>policy · value · regret"]
```

```rust
let source = Nest::new(Trained::new(&encoder, &blueprint), &entry);
let solver = Exact::<_, ByBucket>::new(source, &entry.root(), ranges)
    .enter::<4>(entry, Seed::from(7))
    .solve(trees);
let learned = solver.harvest(solver.source().sight(hand));
```

A solve needs neither wrapper: Kuhn and RPS solve over `Trained` alone. `Nest` does need `Exact` over it, or another wrapper that can deal a chosen hand, because the two states a nested game carries must hold the same cards.

Each wrapper reads the blueprint through a [`Lens`](src/lens.rs), which says which of the blueprint's info sets and edges a wrapped one stands for. Every solve's profile is one type, `Overlay<View<…>>`: its own accumulators over the blueprint as the lenses show it.

`Entry` is the way in. It holds what was played before the solve starts, and the line from there to the decision the solve is for. Start at the round, not at the decision: a player whose bet came before the solve cannot answer for it, so the solve learns to beat one fixed range, and is easy to exploit. The hero trains the hand it really holds half the time, and at each of the others' decisions on the line, at least half the draws follow what was really played, with sampling corrected for it. `harvest` is `None` if no tree reached the decision.

`Seed` holds all the randomness. Two solves from one seed agree after as many steps.

`SubgameHyperParams` sets the time per decision and the trees grown per step.

## `depth/`: where the solve stops

One value for the state at the horizon would hide that players can still adapt past it. Each player instead picks one of `D` continuation strategies, at once and in secret, and the blueprint prices the picks.

```mermaid
flowchart LR
    Play["the hand, up to the horizon"] -->|"each other player picks"| Led["Led(n)"]
    Led -->|"Source::payoff,<br/>once per reply"| Staked["Staked(Payoffs)"]
    Staked -->|"the walker picks"| Settled["Settled(value)"]
```

The walker picks last. The others' picks are sampled by then, so only the walker's `D` replies are priced, whatever the number of players.

The horizon is the next deal, or `through(n)` deals further on. `Source::REACH` says how many deals a stack's encoding holds good across. It is 0 under `Exact`, which sights every hand once for the cards on the table, and unlimited otherwise.

## What a new game implements

These go on the encoder, except `Augmentable`, which goes on the game state.

| Trait | For | Required items |
|---|---|---|
| [`Frontier`](src/depth/frontier/frontier.rs) | any solve: says what each continuation plays, and prices the horizon | `PICKS`, `payoff` |
| `Redeal` | a solve over the blueprint's own secrets | `redeal` |
| `Sighted` | `exact` and [`lbr`](../lbr). It lives here because every wrapper has to pass it on | `Hand`, `Fine`, `hands`, `sight`, `held`, `deal` |
| `nesting::Augmentable` | `nesting` | `Off`, `augment`, `standin`, `near` |

## References

- Brown & Sandholm (2019). *Superhuman AI for multiplayer poker.* Science, 365(6456), 885–890.
- Brown, Sandholm & Amos (2018). *Depth-Limited Solving for Imperfect-Information Games.* NeurIPS.
