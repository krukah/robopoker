# daybook

The PostgreSQL layer: the `Schema`, `Row` and `Streamable` traits for bulk I/O, and the name of every table.

## `float4` panic (read before writing any SQL)

**Always cast the outermost SQL expression to `float4` when the Rust target is `f32`.** PostgreSQL silently promotes `float4` → `float8` in arithmetic with integers and other types, and the `tokio-postgres` deserializer panics at runtime on a type mismatch.

```sql
-- ❌ SUM(baseline)::float4 / NULLIF(COUNT(*), 0)   → division re-promotes to float8
-- ✅ (SUM(baseline) / NULLIF(COUNT(*), 0))::float4 → cast the final expression
```

## Table versioning

A table name depends on what the table derives from. Pick the macro in `src/tables/names.rs`:

```mermaid
flowchart TD
  U["What does the table derive from?"]
  U -->|"nothing, or a score"| T["table!<br/><i>no suffix</i><br/>actions · hands · players · rooms<br/>sessions · users · benchmark · litmus"]
  U -->|"clustering"| V["versioned!<br/><i>_version</i><br/>abstraction · isomorphism · street<br/>transitions · metric · mechinterp"]
  U -->|"a trained strategy"| R["regime!<br/><i>_regime[_lookback]_version</i><br/>blueprint · epoch · snapshot<br/>staging · fingerprint"]
```

`V1` is the only version, so the tables of a default run are `blueprint_pluribus_summary_v1` and `abstraction_v1`. The lookback suffix (`--lookback`, see [`nlhe/README.md`](../nlhe/README.md)) is empty for `street`, and `_initiative`, `_summary` (the default) or `_full` otherwise. A six-max build (the `sixmax` feature of `pokerkit`) puts `_6max` before the regime.

`regime!` always carries the version too. A strategy row is keyed by an InfoId, which embeds bucket ids of the active version, so two versions in one table would corrupt each other.

### Scoreboard exception (`benchmark`, `litmus`)

These two tables in `src/leaderboard/` score a trained strategy, and still use `table!`. Their rows are scalar measurements that carry their own `regime`, `version` and `fingerprint` columns, and never join a blueprint by InfoId. One shared table lets `Scoreboard::leaderboard` rank every configuration without a `UNION` over suffixed tables. `fingerprint` is a hash of the `kicker::Shape` (`Regimen::digest`), so it pins each score to the exact game tree that produced it. Read them with `bin/scoreboard`, or `scoreboard` (`brd`) in `convert`.

## Regime fingerprint

The table name does not change when a regime constant does (bet sizes, `STACK`, `MAX_RAISE_REPEATS`, …). Two trainers that share a name but disagree on `PLURIBUS_INDICES` would accumulate regret on the same rows with different action meanings.

So the `fingerprint` table holds one row, the rendered `kicker::Shape` of every such constant. `trainer --fast` and `--slow` compare it with the live one at startup:

- **No row**: the first run. The trainer records the fingerprint.
- **Match**: continue.
- **Mismatch**: `panic!` with a `+ live / - stored` diff that names the changed constants.

The backend makes the same comparison (`Fingerprint::report`), but only logs the diff and keeps serving.

**To resolve a mismatch**, revert the constant, bump `Version`, or run `trainer --regime <regime> --version <version> --reset`, which recreates the blueprint table and empties epoch, snapshot and fingerprint.

**When you add a regime constant**, add it to `Shape::common` in `crates/kicker/src/betting/regime/shape.rs`, or to the regime's own `Regimen::sizing` beside it. The check cannot see a constant you forget.

## Adding a version

Clustering is deterministic (hashed seeds), so a new version only means something with new k-means parameters.

1. Add the variant to the enum in `crates/pokerkit/src/runtime/version.rs`, with its `Display`, `suffix()` and `clustering_suffix()` arms. Clap derives the CLI parse.
2. Change the `KMEANS_*_CLUSTER_COUNT` constants in `crates/pokerkit/src/consts.rs`.
3. Rebuild and deploy the trainer. `trainer --regime <regime> --version <vN> --fast` clusters into the `_<vN>` tables, then trains.

`Layer` takes K as a const generic, so one binary has one set of K. To run two versions from one binary, move `Street::k()` to runtime dispatch.

## Schema reference

Only the live-game tables (`users`, `sessions`, `rooms`, `hands`, `players`, `actions`) declare `REFERENCES` foreign keys. The other links are logical: encoded integers (`abs`, `obs`, `present`) or string tags (`regime`, `version`, `fingerprint`). The names below are base names, without the suffix.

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
        float8 weight
        float8 regret
        real payoff
        bigint visits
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
        bigint choices
        int context
        float8 weight
        float8 regret
        real payoff
        bigint visits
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

What the columns do not say:

| Table | Written by | Notes |
|---|---|---|
| `users` | `bouncer` | `hashword` is Argon2; each bot has a row |
| `sessions` | `bouncer` | deleted with its user |
| `rooms` | `parlor`, `bout` | `stakes` is the big blind (2); rooms of older benchmark sessions hold the stack depth |
| `hands` | `parlor`, `bout` | one completed hand |
| `players` | `parlor`, `bout` | `user_id` is NULL for an anonymous player; `visibility` is 0 hidden, 1 shown, 2 mucked; deleted with its hand |
| `actions` | `parlor`, `bout` | `elapsed_ms` is the decision time; deleted with its hand |
| `street` | `forge` | 4 rows, derived from the clustering |
| `abstraction` | `forge` | 782 rows, derived from the clustering |
| `isomorphism` | `lloyd` | canonical hand → bucket, ~138M rows |
| `transitions` | `lloyd` | bucket → next-street bucket, with mass `dx`; at most 135K rows |
| `metric` | `lloyd` | EMD between two buckets of a street; `tri` is the triangular index of the pair; ~79K rows |
| `mechinterp` | `bin/mechinterp` | one gloss per bucket, from the `rosetta` crate |
| `blueprint` | `forge`, `nlhe` | unique on `(past, present, choices, context, edge)`; `context` packs the live seats and whose turn it is, and is 0 heads-up |
| `epoch` | `forge` | one row, `key='current'` |
| `snapshot` | `forge` | one row per flush; `exploit` is a sum-regret proxy |
| `staging` | `forge` | `UNLOGGED` copy of `blueprint` for `COPY`, merged and dropped at each flush |
| `benchmark` | `bout` | append-only, one row per run, opponent and variant; `bb` is bb/100, `conf` a 95% half-width, `aivat` the opponent's own luck-adjusted score or NULL |
| `litmus` | `bin/litmus` | append-only, one row per catalog run |

The score columns are `FLOAT8`, which avoids the `float4` panic.
