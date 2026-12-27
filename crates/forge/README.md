# forge

The training pipeline: it clusters hands into buckets, trains the blueprint, and streams both to PostgreSQL.

```mermaid
flowchart TD
  T["bin/trainer --regime … --version …"]
  T -->|"--status"| S["print the state"]
  T -->|"--recluster · --reset · --forget"| X["drop or empty tables"]
  T -->|"--cluster"| P1["PreTraining::run<br/>cluster the streets still missing"]
  T -->|"--fast · --slow"| P1
  P1 -->|"--fast"| F["FastSession<br/>in memory, one machine"]
  P1 -->|"--slow"| W["SlowSession<br/>one Worker per CPU"]
  T -->|"--deep"| D["DeepSession<br/>neural, no database"]
  P1 --> DB[("PostgreSQL")]
  F --> DB
  W --> DB
```

## Usage

`trainer` takes exactly one mode. Every mode but `--deep` needs `DB_URL`.

```bash
# Check current state
cargo run --bin trainer -- --regime pluribus --version v1 --status

# Run clustering only
cargo run --bin trainer -- --regime pluribus --version v1 --cluster

# Train in memory (clusters first if needed)
cargo run --release --bin trainer -- --regime pluribus --version v1 --fast

# Train straight against Postgres (clusters first if needed; only with --lookback street)
cargo run --release --bin trainer -- --regime pluribus --version v1 --lookback street --slow

# Drop the clustering tables, so the next run rebuilds them
cargo run --bin trainer -- --regime pluribus --version v1 --recluster

# Drop and recreate the blueprint table; empty epoch, snapshot and fingerprint
cargo run --bin trainer -- --regime pluribus --version v1 --reset

# Empty the hand history tables
cargo run --bin trainer -- --regime pluribus --version v1 --forget

# Deep CFR on NLHE (FullInfo + NlheEmbedder); no database. Saves the strategy net to DIR
# (default ./nets) every `TrainingHyperParams` flush interval and on stop
cargo run --release --bin trainer -- --regime pluribus --version v1 --deep [DIR]
```

`Q` + Enter, SIGTERM, or the end of `TRAIN_DURATION` (`2h`, `30m`, `1d`) finishes the current batch, saves, and stops.

## Clustering

`PreTraining::run` works backwards from the river, because the buckets of a street are clusters over the buckets of the next one. It clusters only the streets that the `isomorphism` table does not hold yet, so a stopped run resumes at the first missing street.

```mermaid
flowchart LR
  River["RIVER<br/>equity percent, no k-means"] -->|lookup| Turn["TURN<br/>TurnLayer"]
  Turn -->|lookup + metric| Flop["FLOP<br/>FlopLayer"]
  Flop -->|lookup + metric| Preflop["PREFLOP<br/>PrefLayer, 1:1"]
```

Each street streams its artifacts by binary `COPY` through the `Streamable` trait: `Lookup` to `isomorphism`, `Metric` to `metric`, and `Future` to `transitions` (the river has only a lookup). `PreTraining` then builds the indexes and derives the `abstraction` and `street` tables. Sizes, distances, bounds and cost per street are in [`lloyd/README.md`](../lloyd/README.md).

## Training

Both sessions implement `Trainer`, whose `train` loop runs `step`, `checkpoint` and `flush` until the stop signal, then `sync`.

```mermaid
flowchart LR
  subgraph FAST["--fast"]
    F1["step<br/>128 trees across rayon"] --> F2["flush every 30 min<br/>and at the end"]
    F2 --> F3["stage → COPY → merge<br/>→ stamp epoch → snapshot"]
  end
  subgraph SLOW["--slow"]
    S1["step<br/>one tree per worker"] --> S2["each worker writes<br/>straight to Postgres"]
  end
```

- **Fast** is bound by memory and runs on one machine. `Launch` picks the key type `H` that `--lookback` names. `TrainingHyperParams` sets the flush interval.
- **Slow** is bound by I/O, and several machines can share one database.

The tables are in [`daybook/README.md`](../daybook/README.md#schema-reference).

## Trajectory

With `TRAJECTORY_DIR` set, fast training also writes every save to `<epoch>.parquet` in that directory: the whole profile, every column of the blueprint table plus `epoch`. Postgres keeps only the latest values, so these files are the training history. One save of the 12.5M-row summary blueprint comes to roughly 100–200 MB.

Query the folder with [DuckDB](https://duckdb.org). It skips files whose `epoch` falls outside the filter.

```sql
-- every row's change between two saves
WITH t AS (FROM read_parquet('.local/trajectory/*.parquet'))
SELECT edge, b.regret - a.regret AS regret, b.weight - a.weight AS weight, b.visits - a.visits AS visits
FROM t a JOIN t b USING (past, present, choices, context, edge)
WHERE a.epoch = $old AND b.epoch = $new;

-- how far the current policy moved per info set: total variation of regret matching
WITH t AS (
  SELECT epoch, past, present, choices, context, edge,
         coalesce(greatest(regret, 0) / nullif(sum(greatest(regret, 0)) OVER info, 0), 1 / count(*) OVER info) AS policy
  FROM read_parquet('.local/trajectory/*.parquet')
  WHERE epoch IN ($old, $new)
  WINDOW info AS (PARTITION BY epoch, past, present, choices, context)
)
SELECT avg(tv) AS tv, avg((tv > 0)::int) AS moved FROM (
  SELECT sum(abs(b.policy - a.policy)) / 2 AS tv
  FROM t a JOIN t b USING (past, present, choices, context, edge)
  WHERE a.epoch = $old AND b.epoch = $new
  GROUP BY past, present, choices, context
);
```

Regret and weight carry the schedule's discounting, so a raw delta mixes decay with learning. Policy distances don't depend on that scaling.
