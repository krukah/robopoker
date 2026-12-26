# daybook

PostgreSQL pipeline with `Schema`, `Row`, `Streamable` traits for bulk I/O.

Table naming keys off the `(Version × Regime)` training universe — three classes, three macros:

```mermaid
flowchart TD
  U["(Version × Regime)<br/>training universe"]
  U --> T["table!<br/><i>no suffix</i><br/>actions · hands · players · rooms<br/>sessions · users · benchmark · litmus"]
  U --> V["versioned!<br/><i>suffix _version</i><br/>abstraction · isomorphism · street<br/>transitions · metric · mechinterp"]
  U --> R["regime!<br/><i>suffix _regime_version</i><br/>blueprint · epoch · fingerprint<br/>snapshot · staging"]
```

Full column reference + ER diagram of every table is in [**Schema reference**](#schema-reference) below.

## PostgreSQL Type Safety

**Always explicitly cast SQL expressions to `float4` when Rust expects `f32`.** PostgreSQL silently promotes `float4` to `float8` (double precision) in arithmetic with integers or other types. The `tokio-postgres` deserializer will panic at runtime if the SQL result type doesn't match the Rust type exactly.

```sql
-- ❌ BAD: SUM(float4) / COUNT(bigint) → float8, panics when Rust expects Option<f32>
SELECT SUM(baseline)::float4 / NULLIF(COUNT(*), 0)

-- ✅ GOOD: Cast the final expression
SELECT (SUM(baseline) / NULLIF(COUNT(*), 0))::float4
```

Common pitfalls:

- `AVG(float4)` → returns `float8`
- `float4 / integer` → returns `float8`
- `SUM(float4)::float4 / COUNT(*)` → the division re-promotes to `float8`
- Always cast the **outermost expression**, not intermediate subexpressions

## Database Table Versioning

The `(Version × Regime)` Cartesian product is the "training universe". Tables fall into three classes based on what they depend on. Pick the right macro in `crates/daybook/src/tables/names.rs`:

| Class                               | Macro        | Suffix                | Tables                                                          |
| ----------------------------------- | ------------ | --------------------- | --------------------------------------------------------------- |
| Shared (game obs / auth)            | `table!`     | none                  | `actions`, `hands`, `players`, `rooms`, `sessions`, `users`     |
| Versioned (abstraction-derived)     | `versioned!` | `_<version>`          | `abstraction`, `isomorphism`, `street`, `transitions`, `metric`, `mechinterp` |
| Training-derived (regime × version) | `regime!`    | `_<regime>[_<lookback>]_<version>` | `blueprint`, `epoch`, `snapshot`, `staging`, `fingerprint` |

The lookback suffix (`--lookback`, see `crates/nlhe/README.md`) is empty for the default `street`, so existing table names are unchanged.

**Note**: `regime!` always suffixes both regime and version (and `_6max` first under the `sixmax` feature). There's no regime-only-without-version macro because every regime-dependent table is a strategy keyed by InfoIds, and InfoIds embed abstraction IDs from the active version. Regime-only suffixing would let two versions corrupt each other's strategy data.

`V1` is the sole live version: training-derived tables are `blueprint_pluribus_v1`, `epoch_pluribus_v1`, etc.; clustering tables are `abstraction_v1`, `metric_v1`, etc. A future version bump forks all of these cleanly under a new suffix.

**Rule**: any new table that derives from clustering output → `versioned!`. Any new table that derives from a trained strategy → `regime!`. Raw game observations → `table!`.

### Scoreboard exception (`benchmark`, `litmus`)

The `benchmark` (Slumbot bb/100) and `litmus` (structural pass/fail) tables in `src/leaderboard/` derive from a trained strategy but deliberately use `table!`, **not** `regime!`. The `regime!` rationale — that InfoId-keyed rows share a byte representation across versions and would corrupt each other — does not apply: these rows are scalar *measurements about* a strategy, each carrying its own `regime` / `version` / `fingerprint` as explicit columns, and are never joined to a blueprint by InfoId. A single shared table is what makes "rank every fingerprint" one query (see `Scoreboard::leaderboard`) instead of a `UNION` over discovered regime-suffixed tables. The `fingerprint` column (`kicker::Regimen::digest`, a hash of the regime's `Shape`) is finer than `(regime, version)` and pins each score to the exact game tree that produced it. Score columns are `DOUBLE PRECISION` to avoid the `float4` panic. Surfaced by `bin/scoreboard` and the `convert` `scoreboard`/`brd` command.

## Regime fingerprint

The `(Regime × Version)` pair is the table-naming key, but it's too coarse to detect drift in regime-affecting **constants** (bet-sizing arrays, `STACK`, `MAX_RAISE_REPEATS`, …) — those silently change `Edge::Raise` semantics while leaving the byte representation identical. Two trainers that share `(Pluribus, V1)` but disagree on `RAISES` will accumulate regret on the same blueprint rows with different action meanings.

The `fingerprint_<regime>_<version>` table holds a single row with a textual fingerprint of every regime-affecting constant (the active `kicker::Regimen::config()`, a `Shape`). Trainer `Fast`/`Slow` startup compares the live fingerprint against the stored one:

- **No row** → first run; fingerprint is recorded.
- **Match** → continue.
- **Mismatch** → `panic!` with a `+ live / - stored` diff naming the changed constants.

**To resolve a mismatch:** revert the constant change, bump `Version` (forks tables cleanly), or run `trainer --reset` (drops and recreates blueprint, truncates epoch + snapshot + fingerprint; the next training run re-fingerprints). The backend runs the same comparison at startup but only logs the diff.

**When you add a new regime-affecting constant**, add it to `Shape::common()` in `crates/kicker/src/betting/regime/shape.rs`, or to the regime's own `Regimen::sizing()` in `regimen.rs`. Anything you forget is silent drift that the runtime check won't catch.

**Adding a future `Version`** (when bumping K-means params):

1. Add the variant to the enum in `crates/pokerkit/src/runtime/version.rs`; update `Display`, `suffix()`, and `clustering_suffix()` matches (clap derives the CLI parse)
2. Bump `KMEANS_*_CLUSTER_COUNT` constants in `crates/pokerkit/src/consts.rs` (clustering is deterministic via hashed seeds — same params give identical clusters, so a new version is only meaningful with new params)
3. Recompile the trainer
4. `trainer --version <vN> --fast` auto-clusters fresh into `_<vN>`-suffixed tables, then trains
5. **Caveat**: `Layer<K, N, B>` is const-generic, so one binary has one set of K. To run two versions concurrently from the same binary, refactor `Street::k()` to runtime dispatch.

## Schema reference

Every table, its columns, and relationships. Only the live-game cluster
(`users`/`sessions`/`rooms`/`hands`/`players`/`actions`) declares real
`REFERENCES` foreign keys; the abstraction, training, and scoreboard links are
*logical* — keyed by encoded integers (`abs`/`obs`/`present`) or string tags
(`regime`/`version`/`fingerprint`), not DB-enforced. Names below are **base
names**; real names carry the suffix from the table above.

```mermaid
erDiagram
    USERS {
        uuid id PK
        varchar username UK
        varchar email UK
        text hashword
    }
    SESSIONS {
        uuid id PK
        uuid user_id FK
        bytea token_hash
        timestamptz expires_at
        bool revoked
    }
    ROOMS {
        uuid id PK
        smallint stakes
    }
    HANDS {
        uuid id PK
        uuid room_id FK
        bigint board
        smallint pot
        smallint dealer
    }
    PLAYERS {
        uuid hand_id PK, FK
        smallint seat PK
        uuid user_id FK
        bigint hole
        smallint stack
        smallint visibility
        smallint pnl
    }
    ACTIONS {
        uuid hand_id PK, FK
        smallint seq PK
        uuid player_id FK
        int encoded
        int elapsed_ms
    }
    STREET {
        smallint street
        int nobs
        int nabs
    }
    ABSTRACTION {
        smallint abs
        smallint street
        int population
        real equity
    }
    ISOMORPHISM {
        bigint obs
        smallint abs
        real equity
        int position
    }
    TRANSITIONS {
        smallint prev
        smallint next
        real dx
    }
    METRIC {
        int tri
        real dx
        smallint street
    }
    MECHINTERP {
        smallint abs PK
        text name
        text description
    }
    BLUEPRINT {
        bigint edge
        bytea past
        smallint present
        bigint choices
        int context
        real weight
        real regret
        real payoff
        int visits
    }
    EPOCH {
        text key PK
        bigint value
    }
    SNAPSHOT {
        bigserial id PK
        bigint epoch
        bigint infos
        bigint nodes
        real exploit
        bigint elapsed
        bigint stamped
    }
    STAGING {
        bigint edge
        bytea past
        smallint present
    }
    FINGERPRINT {
        text config PK
        timestamptz set_at
    }
    BENCHMARK {
        bigserial id PK
        text regime
        text version
        text fingerprint
        text opponent
        text variant
        bigint epoch
        bigint hands
        float8 bb
        float8 conf
        float8 stddev
        float8 aivat
        float8 aivat_conf
        bigint stamped
    }
    LITMUS {
        bigserial id PK
        text regime
        text version
        text fingerprint
        bigint epoch
        bigint pass
        bigint fail
        bigint skip
        bigint error
        bigint stamped
    }

    USERS ||--o{ SESSIONS : owns
    USERS ||--o{ PLAYERS : "identifies (nullable)"
    USERS ||--o{ ACTIONS : "acts as (nullable)"
    ROOMS ||--o{ HANDS : hosts
    HANDS ||--o{ PLAYERS : seats
    HANDS ||--o{ ACTIONS : records
    STREET ||--o{ ABSTRACTION : partitions
    ABSTRACTION ||--o{ ISOMORPHISM : buckets
    ABSTRACTION ||--o{ TRANSITIONS : "prev bucket"
    ABSTRACTION ||--o{ TRANSITIONS : "next bucket"
    ABSTRACTION ||--o{ METRIC : "pairwise EMD"
    ABSTRACTION ||--|| MECHINTERP : "named by"
    ABSTRACTION ||--o{ BLUEPRINT : "present bucket (logical)"
    EPOCH ||--o{ SNAPSHOT : checkpoints
    FINGERPRINT ||--|| BLUEPRINT : guards
    STAGING ||--|| BLUEPRINT : "flushed into"
    BLUEPRINT ||--o{ BENCHMARK : "scored, by fingerprint"
    BLUEPRINT ||--o{ LITMUS : "scored, by fingerprint"
```

### Live game data (`table!` — shared)

Real foreign keys, `ON DELETE CASCADE` where noted. Written by `bouncer` (auth) and `parlor` (gameplay).

- **`users`** — accounts. `id` UUID PK; `username`/`email` unique; `hashword` (Argon2).
- **`sessions`** — JWT sessions. `user_id` → `users(id)` CASCADE; `token_hash`, `expires_at`, `revoked`.
- **`rooms`** — a table/room. `stakes` = big-blind size.
- **`hands`** — one completed hand. `room_id` → `rooms(id)`; `board`/`dealer`/`pot` encoded.
- **`players`** — per-hand seat occupancy. PK `(hand_id, seat)`; `user_id` → `users(id)` (NULL for bots); `hole`, `stack`, `visibility` (0=hidden/1=shown/2=mucked), `pnl`.
- **`actions`** — per-hand move log. PK `(hand_id, seq)`; `player_id` → `users(id)`; `encoded` action, `elapsed_ms` decision time.

### Abstraction pipeline (`versioned!` → `_v1`)

Deterministic products of hierarchical K-means + Sinkhorn; rebuilt per clustering version, keyed by encoded IDs (no declared FKs). Written by `lloyd`, driven by `forge`.

- **`street`** — 4-row metadata (obs/abs counts per street).
- **`abstraction`** — cluster buckets. `abs` id, `street`, `population`, `equity`.
- **`isomorphism`** — canonical-hand → bucket map. `obs` → `abs`; `equity`, `position`.
- **`transitions`** — next-street bucket flow. `prev`→`next` with mass `dx`.
- **`metric`** — pairwise EMD between buckets, `tri` = triangular-index-encoded pair.
- **`mechinterp`** — one derived gloss per bucket: `abs` PK, `name`, `description`. Written by `bin/mechinterp` via the `rosetta` crate, which samples each bucket's members and reads their card features. Versioned because a bucket id only means something inside the clustering that produced it.

### Training artifacts (`regime!` → `_pluribus_v1`)

Depend on both clustering and bet-sizing regime. Written by `forge` (trainer) and `nlhe` (profile serialization).

- **`blueprint`** — the MCCFR strategy. Unique key `(past, present, choices, context, edge)`; `past` is `BIGINT` or `BYTEA` by path width; `weight`/`regret`/`payoff`/`visits`. (No `geometry`/SPR column — the InfoSet key carries no SPR bucket.)
- **`epoch`** — single-row training counter (`key='current'`).
- **`snapshot`** — append-only per-flush training log: `epoch`, `infos`, `nodes`, `exploit` (sum-regret proxy), `elapsed`, `stamped`.
- **`staging`** — ephemeral `UNLOGGED` COPY buffer, `(LIKE blueprint)`, merged then dropped each flush.
- **`fingerprint`** — single-row guard holding `Regimen::config()`; trainer panics on drift.

### Scoreboard (`table!` — shared)

Cross-fingerprint success metrics — see [Scoreboard exception](#scoreboard-exception-benchmark-litmus) above for the naming rationale, and `src/leaderboard/`. Surfaced by `bin/scoreboard` and the `convert` `scoreboard`/`brd` command.

- **`benchmark`** — one row per benchmark run, per `opponent` × `variant`: `bb` (bb/100), `conf` (95% CI half-width), `stddev`, optional `aivat`/`aivat_conf`, `hands`, blueprint `epoch`. `FLOAT8` to avoid the `float4` deserializer panic.
- **`litmus`** — one row per litmus catalog run: `pass`/`fail`/`skip`/`error` counts, blueprint `epoch`.

Both are append-only; `fingerprint` is `Regimen::digest` (finer than `(regime, version)`) pinning each score to the exact game tree that produced it.
