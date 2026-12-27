# kicker

No-Limit Texas Hold'em as a functional state machine, over [`deuce`](../deuce) (cards, hand evaluation) and [`pokerkit`](../pokerkit) (chips, constants, regimes).

## Architecture

A `Game` is the *memoryless present*: stacks, pot, board and seats. Applying an `Action` returns a new `Game`, and every state resolves to a `Turn`.

```mermaid
flowchart LR
    Root["Game::root()<br/>blinds posted"] --> Turn{"turn()"}
    Turn -->|"Choice(p)"| Legal["legal() → available Actions<br/>fold / check / call / raise / shove"]
    Turn -->|Chance| Draw["reveal() → Action::Draw"]
    Turn -->|Terminal| Settle["settlements()"]
    Legal -->|apply| Next["new Game"]
    Draw -->|apply| Next
    Next --> Turn
    Settle --> Showdown["Showdown.settle()"]
    Showdown --> PnL["Settlement + PnL<br/>side pots, split pots"]
    Settle -.->|next hand| Root
```

An `Action` holds exact chips. For strategy lookup it maps to an abstract `Edge`, so the shape of the tree does not depend on stack depth. Raises discretize onto a `Grid`, chosen per street and depth: `Edge::Open(n)` for preflop opens in big blinds, `Edge::Raise(Odds)` for pot-relative bets. A `Path` packs a sequence of `Edge`s into `u64` words, one heads-up and four multiway, as part of an info-set key.

```mermaid
flowchart TD
    Action["Action<br/>exact chips"] <-->|"translate / actionize"| Edge["Edge<br/>abstract transition"]
    Grid["Grid<br/>raises per street, depth"] -->|edges| Edge
    Edge -->|Raise| Odds["Odds fraction"]
    Edge -->|collect| Path["Path<br/>packed edges"]
    Game["Game<br/>memoryless"] -->|geometry| SPRbucket["SPR bucket<br/>stack-to-pot ratio"]
    Witness["Witness<br/>perfect recall, hero cards only"] -->|root + replay| Game
    Perfect["Perfect<br/>both players' cards"] -->|root + replay| Game
    Witness -.->|Recall trait| Perfect
```

`GameN<P>` is generic over player count (`Game` / `HeadsUp` = 2, `FunTable` = 6, `NitTable` = 10). `Game` forgets history, so the `Recall` trait replays an action log from a post-blind root: `Witness` knows only the hero's cards (inference), `Perfect` knows both hands (training). `Dealt` is the cards of a whole hand before any of it is played, and gives each seat its `Witness` after any line.

## Layout

```mermaid
flowchart LR
    lib["kicker"] --> table["table/<br/>Game, Seat, State, Turn, PositionName, SPR"]
    lib --> betting["betting/<br/>Action, Edge, Odds, Raise, BiasHyperParams"]
    betting --> regime["regime/<br/>Regimen, Shape, Digest, Grid, axes"]
    lib --> info["info/<br/>Abstraction, Field, Live, Path, Subgame"]
    info --> hindsight["hindsight/<br/>Hindsight, Myopic, Initiative, Gist, Verbatim"]
    lib --> history["history/<br/>Recall, Witness, Perfect, Dealt, Arrangement, Stride"]
    lib --> settle["settle/<br/>Showdown, Settlement, PnL"]
    lib --> room["room/<br/>LiveGame, Snapshot, ServerMessage, Phase"]
    lib --> rollout["rollout/<br/>Hands, Session, Perpetual"]
    lib --> dto["dto/<br/>gameplay, strategy, topology, training"]
    lib --> error["error/<br/>ParseError, PlayError"]
```
