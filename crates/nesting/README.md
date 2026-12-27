# nesting

Off-tree action nesting: a [`subgame`](../subgame) solve over menus that gained the actions really taken.

A blueprint is trained on a few bet sizes. When a player picks another one, there are two ways to go on:

> **Translation bends the bet to fit the tree. Nesting bends the tree to fit the bet.**

```mermaid
flowchart TD
    V["villain to act"] --> C["check"]
    V --> H["bet ½ pot"]
    V ==> N["bet 0.73 pot<br/>what it really bet"]
    V --> O["bet pot"]
    C --> C2["hero to act"]
    H --> H2["hero to act"]
    O --> O2["hero to act"]
    N ==> Hero["hero to act:<br/>the decision"]
    classDef new fill:#cfe7cf,stroke:#3a7a3a,stroke-width:2px;
    class N,Hero new;
```

The villain mixes over its whole menu, so its range for the odd bet comes out of the solve. What it could have done instead is solved too, since that is what the odd bet has to beat.

## How it works

[`Nest`](src/source.rs) wraps any [`Source`](../subgame/README.md#how-the-parts-compose) whose game is [`Augmentable`](src/augmentable.rs): `augment` plays the off-tree action, `standin` names the edge a blueprint reads it as, and `near` says when it is too close to that edge to offer both.

`Nest` holds the line that was really played, from the start of the hand to the decision. A node whose path has followed that line so far is offered the line's next action, if no edge of the blueprint's comes to the same state. It joins the menu, or if it is `near` its stand-in, takes that edge's place. The solve so reaches the decision in the very state the hand is in. A line may leave the tree more than once, at any depth, and each action is on offer only where it was taken.

```mermaid
flowchart LR
  P["path to a node"] --> Q{"the line so far?"}
  Q -->|"yes, and no edge comes<br/>to its next action"| M["menu + that action,<br/>less its stand-in if near"]
  Q -->|"no"| B["menu"]
  T["Twin"] -->|"real"| R["the chips in play<br/>menus and payoffs"]
  T -->|"told"| L["the stand-in played instead<br/>blueprint lookups"]
```

| Type | Role |
|---|---|
| [`NestEdge`](src/edge.rs) | a game's own edge, or an off-tree action. The base edge type, which often packs into a few bits, never holds it |
| [`NestGame`](src/game.rs) | a `subgame::Twin` that can take either. `NestGame::entry` is the way in |
| [`NestPublic`](src/public.rs) | what a node is keyed by: the action on offer, how many were taken before, and the twin |
| [`NestLens`](src/lens.rs) | reads a nested info set as the blueprint knows it |

The `Twin` steps the real hand beside the one the blueprint should be told of. Its menus are ones the blueprint trained on, where the real stacks may leave others. The two part once it is someone else's turn in one of them, and lookups then read the real one.

A line that never left the tree adds nothing to any menu, so one stack serves both cases.

## Reference

Brown & Sandholm (2017). *Safe and Nested Subgame Solving for Imperfect-Information Games.* NeurIPS.
