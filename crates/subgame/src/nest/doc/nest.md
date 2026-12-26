Off-tree action nesting (Modicum-style) — generic wrapper family.

When an opponent takes an action outside the training abstraction (an
off-tree bet size), the nesting solver augments the menu at that one node
with the literal action and re-solves the subgame. These wrappers carry the
off-tree action through the CFR framework without touching the base game's
canonical edge type (which typically bit-packs and can't hold the payload).

Generic over any [`Augmentable`] game. That trait is the *entire*
domain-specific surface: [`Augmentable::augment`] applies the off-tree action
to the base game, and [`Augmentable::standin`] names the grid edge the
blueprint reads it as. Everything else is game-agnostic and unit-tested here
on a toy game (no blueprint/DB). Only the line that takes the off-tree action
is solved: a villain who declines it reaches a frontier ([`NestStage`]).

```mermaid
flowchart TD
  AUG["Augmentable::augment(off) -> Self<br/>the game-specific seam"]
  NG["NestGame&lt;G&gt;"] -->|"apply(Off) delegates to"| AUG
  NG -->|CfrGame| E["NestEdge = Game(E) | Off(G::Off)"]
  NI["NestInfo = Composite(NestPublic, secret)"] -->|public| NP["NestPublic = Game | Entry(_, Off) | Augmented"]
  NP -->|Entry.choices| SPLICE["canonical ∪ {Off(off)}"]
```

The concrete `Nlhe` side is just `impl Augmentable for NlheGame` (a few
lines) plus `NlheSolver::adapt_nested`.
