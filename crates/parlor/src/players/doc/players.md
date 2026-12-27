The players that sit at a table.

An [`Agent`] is any [`Bot`](pokerkit::Bot) with a blueprint to play from. The bot's two choices are
the only two branches in how it decides:

```mermaid
flowchart LR
  R(["Witness"]) --> Q{"search?"}
  Q -->|"no, or preflop"| L["Model::policy<br/>look it up"]
  Q -->|yes| S["Model::solve<br/>re-solve it"]
  S -.->|"no tree reached<br/>the decision"| L
  S <-->|"what every hand<br/>would have done"| N[("Notes")]
  L --> D{"dirac?"}
  S --> D
  D -->|no| M["sample"]
  D -->|yes| A["likeliest action"]
```

A solve starts where the street did, so that everyone's bets since are choices of the solve. A bet the
grid lacks is on the menu where it was made, at its real size. That holds under every
[`Translation`](pokerkit::Translation), which only says how *lookups* read such a bet.

A bot that searches does not play its blueprint, so it cannot range itself by it. [`Notes`] keep what
each solve of the hand would have done with every hand, and the next solve starts from them. The other
players are ranged by the blueprint. [`Agent::policy`] reads the notes and takes none, so a caller
that never asks for a decision gets the blueprint's ranges throughout.

[`Model`] is a blueprint with its key type hidden, so an [`Agent`] is one plain struct under every
`--lookback`.

[`Responder`] is no bot of ours. It reads a blueprint and plays whatever wins the most off it, off
the grid included. [`Model::responder`] seats it.
