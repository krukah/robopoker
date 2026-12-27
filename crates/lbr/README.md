# lbr

Local best response: how much a blueprint loses to a player who knows it.

A best response needs the whole tree, and hold'em's is too big to build. One worked out inside the blueprint's abstraction misses whatever the abstraction hides. A local best response needs one decision at a time, holds real cards and may bet any size. What it wins is a lower bound on what a best response would.

```mermaid
flowchart LR
    B[("blueprint")] -->|"mccfr::Suppose,<br/>hand by hand"| R["the others' ranges"]
    R -->|"Sighted::deal"| D["every deal they could hold"]
    E["an edge, on the menu or off it"] --> V["value"]
    D --> V
    V -->|"Source::payoff,<br/>best of D ways to go on"| W["what the edge wins"]
    W -->|"the most"| A["respond"]
```

[`LocalResponse`](src/local_response.rs) takes what a [`subgame`](../subgame/README.md#how-the-parts-compose) solve takes: a source, here one that is `Sighted`, an `Entry` and the players' ranges. A solve lets the others adapt. This holds them to the blueprint, so there is nothing to iterate.

The price of an edge is a `Source::payoff` with the horizon right after it. The others go on as the blueprint does, which is every game's first continuation, and the hero in whichever of its `D` wins most. The hero decides again at its next turn, so where prices are exact it wins at least what the best of the `D` would.

Over [`nesting`](../nesting) the hero can also bet off the grid, and the others answer the bet they take it for.

## What it shows

Leduc is small enough to work out the best response too (`crates/leduc/src/cfr/tests/local.rs`). Trained for 2^16 trees, in antes per hand, as the mean over seats:

| Blueprint | Best response inside the abstraction | Local best response | Best response |
|---|---|---|---|
| tells all three ranks apart | 0.14 | 0.12 | 0.14 |
| takes a queen for a king | 0.13 | 0.83 | 0.84 |

Both blueprints look equally close to equilibrium from inside. One of them loses six times as much.

## On hold'em

`nlhe::NlheEncoder::respond` takes the response at any decision. It tries every edge of the grid, and off it the raises that double from the smallest up to all-in. `parlor::Responder` is the seat that plays it, and `bout::Mirror` the match: every deal is played from both seats, so that its cards favour neither player.

```bash
# what the blueprint loses to a response from the turn on
cargo run --release --bin exploit -- --regime pluribus --version v1 --from turn
```

Any `--from` street gives a lower bound, so the best is whichever takes the most. Lisý & Bowling took the most from the turn on, since a big bet early leaves less to learn from. Against a `--bot` that searches or sharpens, the response still reads the blueprint, which is then not what it faces, so the bound is loose. A result below zero bounds nothing.

## References

- Lisý & Bowling (2017). *Equilibrium Approximation Quality of Current No-Limit Poker Bots.* AAAI Workshop on Computer Poker and Imperfect Information Games.
