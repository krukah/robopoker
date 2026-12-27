# lloyd

Hierarchical k-means clustering with Earth Mover's Distance for poker hand abstraction
(river → turn → flop → preflop).

## Architecture

```mermaid
flowchart LR
  Obs["isomorphic<br/>observations (deuce)"] --> Hist["equity<br/>histograms"]
  Hist --> KM["k-means<br/><i>elkan</i>"]
  KM --> EMD["EMD metric<br/><i>Sinkhorn, on monge's traits</i>"]
  EMD --> Abs["Abstraction<br/>buckets"]
  Abs --> DB[("daybook<br/>Postgres")]
  KM -.->|buckets of the street just clustered| Hist
```

Each street clusters over distributions of the *next* street's buckets, so the river goes first.

## Self-cost cache

`transport/sinkhorn.rs` keeps a per-thread cache of `OT_ε(μ, μ)` self-costs, keyed by histogram content
hash + street.

`OT_ε(h, h)` is a pure function of `(h, T, ground_metric)`, so the cache is
correct only under three invariants. Break one and it serves stale values:

1. `SinkhornHyperParams::DEFAULT` is `const`, so `T` never changes within
   a process.
2. Each `Metric` is filled where it is built (`Metric::set` only runs inside
   `Metric::from` and `Metric::from_street`) and never mutated after.
3. All `Metric` instances for the same `Street` within a process yield
   identical `raw_distance(x, y)`: they derive from the same DB rows
   or the same deterministic clustering output.

The cache clears when it overflows. `SELF_COST_CACHE_LIMIT` (2^18 entries per thread)
holds a flop run's per-thread working set: `N/threads ≈ 80k` points on 16
threads, plus `K × E ≈ 8k` centroid states.

## Clustering cost

Almost all the time goes to histogram distances. `Metric::emd` picks one by the street whose buckets the histograms count, which is the street after the one being clustered:

| Street | N | K | Distance between histograms | Bounds | Iterations |
| --- | --- | --- | --- | --- | --- |
| River | 123,156,254 | 101 | none: the buckets are equity percents | | 0 |
| Turn | 13,960,050 | 256 | `Equity::variation`, a CDF difference over the 101 river buckets | `Hamerly<K>` | 32 |
| Flop | 1,286,792 | 256 | `Sinkhorn::divergence` over the turn buckets | `Bounds<K>` | 32 |
| Preflop | 169 | 169 | `Sinkhorn::divergence` over the flop buckets | `Bounds<K>` | 0 |

- **N** counts isomorphic hands (`Street::n_isomorphisms`), **K** buckets (`Street::k`).
- Iterations are `KmeansHyperParams::DEFAULT`. Preflop keeps each hand as its own bucket and still computes its metric.
- One Sinkhorn iteration takes about `2·|supp μ|·|supp ν|` exponentials. A flop hand's support is at most its 47 turn cards; a centroid's can reach K. `SinkhornHyperParams::DEFAULT` allows 128 iterations and stops once the potentials move less than 0.0005.

### Elkan phases

```mermaid
flowchart TD
  P1["PHASE 1 · pairwise centroid distances<br/>K·(K − 1) distances"]
  P2["PHASE 2 · point-centroid bounds (triangle-inequality pruned)<br/>skip points the bounds settle; else distance vs candidate centroids<br/>at most N·K distances"]
  P3["PHASE 3 · centroid updates<br/>absorb each point into its centroid, then K drift distances"]
  P1 --> P2 --> P3
```

The bounds in phase 2 are a type parameter of `Layer` (`elkan::Prune`), chosen per street in `forge`:

| Street | Bounds | Memory | Distance calls per iteration (K = 256, random turn points) |
|---|---|---|---|
| Flop | `Bounds<K>` (Elkan: one lower bound per centroid) | N·K·4 B ≈ 1.3 GB | ~1–5% of N·K |
| Turn | `Hamerly<K>` (one lower bound per point) | N·16 B ≈ 220 MB | ~80–95% of N·K |

Elkan on the turn would need ~14.5 GB to prune a 1-D distance that already costs only ~1 min per full pass, so the turn trades ~25 min of iteration for that memory. Both schemes land every point on the same nearest centroid.

### Memory layout

`Bins<N>` is a dense count per bucket plus a running weight, on the stack: density is one array index and one divide. `Histogram` is an enum over the four streets' `Bins`, so every value takes the largest variant's size, about `16 + 8·256` = 2,064 B whatever its street. `Layer` holds all its points contiguously in `Box<[Histogram; N]>`: about 2.7 GB on the flop and 29 GB on the turn.
