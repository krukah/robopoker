# bout

Benchmark harness for playing the robopoker blueprint against external poker APIs.

Every published bot speaks a different protocol, but the job is always the same: play hands,
record them, count the chips, and say how sure we are. `bout` owns that job. A client crate
supplies one trait, `Rival`: its transport, its wire vocabulary, and the translation into our
`Witness`.

| Crate | Opponent | Scores us with |
|---|---|---|
| [`spar`](../spar) | `slumbot.com` | raw chips |

`Mirror` is a match with no service on the other side. It plays two of our own
players in this process, each deal from both seats, and needs no database.
`bin/exploit` plays it between a bot and [the player who knows its
blueprint](../lbr/README.md#on-holdem).

The module map is in [`src/doc/bout.md`](src/doc/bout.md).

```mermaid
flowchart LR
  CLI[bin/slumbot] --> RT["Runtime&lt;R&gt;"]
  RT -->|hydrate once| BP[["&'static dyn Model"]]
  RT -->|task per variant × session| BM[Benchmark]
  BM -->|play one hand| RV{{"R: Rival"}}
  BM --> RC[Recorder] --> H[(hands)]
  BM --> ST[Stats] --> SB[(benchmark)]
  BP -.-> BM
```

## Adding an opponent

In this order:

1. **`pokerkit::Adversary`** — a variant with a `service()` token. That one
   string becomes the DB username (`bot:<service>`), the OTLP namespace
   (`rbp.<service>.*`), and the scoreboard's `opponent` column. The UUID derives
   from it, so it is frozen the moment a hand is recorded against it.
2. **`vitals`** — a `Bench::build(meter, "<service>")` line in `metrics.rs`, and a
   `signed_bb_view` line in `telemetry_guard.rs`. Then a match arm in `Benchmark::family`.
3. **A client crate** implementing `Rival`: `Auth`, `Error`, `ADVERSARY`, `STACK`,
   `fresh` to open a session, and one `play` that runs a hand to completion
   against a `Recorder`. Override `audit` too if the service scores us itself: the harness
   logs it after the run as a check on our own tally.
4. **A binary** wiring `Runtime::<YourSession>::new(auth, …).run()`.

## Invariants

- **`STACK` is our chip scale, not theirs.** Slumbot deals 200 BB, which is
  `STACK * 2 = 400` for us. The client's translate layer reconciles
  denominations; the harness only ever sees our chips and bb.
- **One session, one room, one transport.** Concurrent sessions must not share a
  `Recorder` — hand numbering is per-room. `Runtime` enforces this by
  constructing both per spawned task.
- **A failed hand replaces the whole `Rival`.** `fresh` is the reconnect path,
  not just the constructor. Don't add repair logic to a half-dead session; the
  harness throws it away and the client's next `play` re-establishes state.
- **Errors are counted, never swallowed.** A 48-hour run must survive a 5xx, but
  a translation bug that fails every hand has to be visible within a minute.
  Hence `rbp.<service>.errors` beside the warn log.
- **Pacing lives in `Mode`, not the loop.** `Fixed` sprints (throttle-bound,
  operator watching); `Continuous` paces off `<SERVICE>_DELAY_MS` and backs off
  exponentially, up to 300 seconds.

## Sessions vs. throttle

- **`--sessions N`** (or `*N` on a variant token) is *concurrency of play* — how
  many tokio tasks that variant gets. A blueprint lookup wants 1. A searching
  variant grows its batch of trees in parallel at every solver step, so its
  sessions share the same cores: more of them play more hands at once, with
  fewer iterations per decision.
- **`--throttle N`** is *concurrency of requests* — the global in-flight cap
  across every session. Set it at or above the total session count or sessions
  block on HTTP slots.
  Lower it, not the session count, if the service starts rate-limiting.
