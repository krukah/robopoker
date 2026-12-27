# deuce

Cards, hand evaluation and suit isomorphism. Every type is a bijective integer encoding: a `Card` is one byte, a `Hand` a 64-bit set.

## Architecture

```mermaid
flowchart LR
  Rank["Rank<br/>2..A"] --> Card
  Suit["Suit<br/>clubs..spades"] --> Card
  Card["Card<br/>u8 in 0..52"] --> Hand["Hand<br/>u64 bitset"]
  Hand --> Hole["Hole<br/>2 cards"]
  Hand --> Board["Board<br/>0, 3, 4 or 5 cards"]
  Hole --> Obs["Observation<br/>pocket + public"]
  Board --> Obs
  Obs --> Iso["Isomorphism<br/>canonical form"]
  Hand --> Eval["Evaluator"]
  Eval --> Rnk["Ranking + Kickers"]
  Rnk --> Str["Strength<br/>comparable"]
```

Evaluation turns any 5-to-7 card `Hand` into a comparable `Strength`. Canonicalization maps an `Observation` to one representative of its class under the 24 suit permutations:

```mermaid
flowchart TD
  subgraph eval["Hand evaluation"]
    H["Hand"] --> E["Evaluator::find_ranking<br/>straight flush down to high card"]
    E --> R["Ranking"]
    E --> K["find_kickers → Kickers"]
    R --> S["Strength, Ord"]
    K --> S
    S --> EQ["Observation::equity<br/>showdown win rate"]
  end
  subgraph iso["Suit canonicalization"]
    O["Observation"] --> P["Permutation::from<br/>co-lexicographic suit sort"]
    P --> T["permute → canonical Observation"]
    T --> I["Isomorphism"]
  end
```

An `Observation` serializes to `i64`. `Isomorphism` reduces billions of river observations to ~123M classes. `HandIterator` (Gosper's hack) drives `ObservationIterator` and `IsomorphismIterator`, which enumerate a whole `Street` in constant space. The `shortdeck` feature switches to the 36-card deck.
