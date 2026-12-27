# pokerkit

Type aliases, traits and constants every other crate shares, the `hyperparams!` singleton macro, and the action translation that maps any bet size onto a finite grid.

## Configuration axes

Three axes name the database tables a run reads and writes. Each is a process-global `OnceLock`, set once at startup.

| Axis | Chooses | Values |
|---|---|---|
| `Version` | the clustering | `V1` |
| `Regime` | the bet-sizing grid | `Pluribus`, `Slumbot`, `Taper`, `Narrow` |
| `Lookback` | how much of the earlier streets an info set remembers | `Street`, `Initiative`, `Summary`, `Full` |

`Translation` is a fourth `OnceLock`, and names no table.

## Action translation

```mermaid
flowchart LR
  raw["Raw bet size"] --> scalar["Scalar&lt;A&gt; (axis-tagged f64)"]
  lattice["Lattice&lt;A, P&gt; (sorted anchors + payloads)"] --> bracket
  scalar --> bracket["bracket -> Bracket(lo, hi)"]
  bracket -->|clamped| clamp["extreme anchor"]
  bracket -->|inside| ph["pharmonic p = (B-x)(1+A) / (B-A)(1+x)"]
  ph -->|Harmonic - sample| anchor["Anchor"]
  ph -->|Phargmax - p &gt;= 0.5| anchor
  scalar -->|Snap - L1 nearest| anchor
  clamp --> anchor
  anchor --> payload["payload P"]
```

An observed size becomes a `Scalar<A>`, typed by its axis (big blinds or pot fraction), and is located in a `Lattice<A, P>`: strictly ascending anchors, each with a payload `P`. `Snap` takes the L1-nearest anchor. `Harmonic` and `Phargmax` weigh the two neighbours by the pseudo-harmonic mapping of Ganzfried & Sandholm (2013): `Harmonic` samples, `Phargmax` takes the likelier.

A raise within `GRID_TOLERANCE` of a grid size is on the grid and reads as that
size under every policy. Only a raise further off is translated for a lookup, or
nested by a solve ([`nesting`](../nesting)).
