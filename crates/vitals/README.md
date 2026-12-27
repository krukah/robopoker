# vitals

OpenTelemetry and tracing setup, and the metric registry, for every robopoker binary.

```mermaid
flowchart LR
  R["metrics.rs registry"] --> O["OTLP exporter"]
  O --> BK["any OTLP-compatible backend"]
```

## Adding a metric

Register every OTLP handle in `src/metrics.rs`, never at a call site. One registry stops a typo from making a new series, and gives one place to audit. A histogram with values outside the OTLP default range `[0..10000]` needs explicit boundaries in `TelemetryGuard::histogram_views()` (`src/telemetry_guard.rs`).

## Cost of a metric

One histogram observation costs roughly **100–500 ns** (no labels, explicit buckets).

- **K-means** is free to record in full. Const generics bound every loop (K=256 flop and turn clusters, 32 iterations): ~K records × ~100 ns is tens of µs per iteration, against hours of EMD work.
- **MCCFR** is not. `mccfr_infoset_size` emits one record per filtered infoset per tree: ~200K per batch of 128 trees, or ~20–100 ms, and a batch takes less than a second. So the per-tree and per-infoset histograms record one batch in `Solver::SAMPLE_EVERY` (17).

Before you add one, check that const generics bound its loop. If not, estimate its cost per batch: anything that grows with the points, the clusters, or `batch_size` × infosets needs an audit.
