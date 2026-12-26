Player implementations for different game contexts.

The bot zoo is compositional: every axis is a [`Brain`] wrapper.
[`Blueprint`] is the leaf (in-memory lookup); [`Search<B>`] re-solves each
postflop decision; [`Nest<B>`] re-solves off-tree bets; [`Dirac<B>`] sharpens the
inner distribution to a Dirac delta. Stack in canonical order
(`Dirac<Nest<Search<Blueprint>>>`) and wrap with [`Agent<B>`] to get a `Player`.
[`Tag::zoo`] is the single runtime → comptime binding both slumbot and the
hosting server use.

```mermaid
flowchart LR
  B["Blueprint<br/>lookup"] --> S["Search<br/>re-solve at the decision"]
  S --> N["Nest<br/>+1 action at entry"]
  N --> D["Dirac<br/>argmax (output layer)"] --> Out(["action"])
```

- **`Dirac`** is a pure *output* transform (argmax the final policy), valid over
  everything, including `Dirac<Blueprint>`.
- **`Search`** runs `adapt_full`: both hands dealt from their ranges, every deal a
  frontier. Its bots carry the `depth+world` label.
- **`Nest`** is a re-solve *trigger + a menu edit*, so it needs a `Search` to attach
  to. [`Translation::Exact`](pokerkit::Translation) turns it on at runtime; it runs
  `adapt_nested` and hands anything on the grid to the brain inside it.

`depth` and `world` were once separate bots with half a search each. They lost to
the plain blueprint, so [`Variant::retired`](pokerkit::Variant::retired)
keeps only their names, for the hands they played.
