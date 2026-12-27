# exact

Lossless hands for a [`subgame`](../subgame) solve: concrete cards, each dealt by its own reach.

A blueprint knows a hand by its bucket. Dealing a bucket means drawing hands until one lands in it, and most miss. `Exact` deals the hands themselves, and still reads the blueprint at the bucket.

```mermaid
flowchart LR
    R["each player's range<br/>over concrete hands"] --> X["Exact&lt;N, G&gt;"]
    C["the public cards"] -->|"every hand sighted<br/>once, up front"| X
    X -->|"deals by reach"| T["the solve's trees"]
    X -->|"G::Key"| K["what learns apart"]
    X -->|"the bucket"| B[("blueprint")]
```

[`Exact`](src/source.rs) wraps any [`Source`](../subgame/README.md#how-the-parts-compose) that is also `subgame::Sighted`. The sights are for one set of public cards, so a solve over it stops at the next deal.

[`Grain`](src/grain.rs) says what the solve learns separately:

| Grain | Key of a hand | Use |
|---|---|---|
| `ByBucket` | its blueprint bucket | live play: hands in a bucket pool what they learn |
| `ByHand` | the hand, up to suit symmetry | long solves, and pricing short ones |

`Exact::hands` and `SubgameSolver::strategy` are what the next entry of a `mccfr::Diary` is made from.
