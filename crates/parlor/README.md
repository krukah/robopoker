# parlor

The coordinator for live poker sessions. It deals hands, collects decisions from the players,
runs showdowns, and saves hand histories. Each player runs in its own Tokio task and talks to the
engine only through channels, so a slow human never blocks the table.

```mermaid
flowchart LR
    Room["Room<br/>imperative shell"] -->|drives loop| Engine["Engine of Phase<br/>typestate core"]
    Engine -->|owns| Live["LiveGame<br/>rules + state"]
    Engine -->|"unicast Event::Decision"| A0["Actor, seat 0"]
    Engine -->|"unicast Event::Decision"| A1["Actor, seat 1"]
    A0 -->|"seat + Event::Action, return channel"| Engine
    A1 -->|"seat + Event::Action, return channel"| Engine
    A0 --> P0["any Player"]
    A1 --> P1["any Player"]
    Engine -->|"Snapshot JSON over wire"| UI["Spectator / client UI"]
    Room -->|"records: Hand, Participant, Play"| DB[("PostgreSQL<br/>via HistoryRepository")]
```

The `Engine` moves through the phases `Seating → Dealing → Showdown → (Dealing | Finished)`. Each
phase is a zero-sized type, so an illegal transition does not compile.

One choice node runs as follows. The `Witness` is the acting seat's perfect-recall view.

```mermaid
sequenceDiagram
    participant E as Engine
    participant A as Actor
    participant P as Player
    E->>A: Decision with Witness
    A->>P: decide from recall
    Note over A: a newer Decision restarts the player
    P-->>A: chosen Action
    A->>E: return seat and Action
    Note over E: validate, else re-poll or apply passive on timeout
    E->>E: apply action and push snapshots
```

## Players

| `Player` | What it does |
|---|---|
| `Agent` | Plays any `pokerkit::Bot` from an in-memory blueprint: `blueprint`, `blueprint+dirac`, `search` (the default) or `search+dirac`. [`players.md`](src/players/doc/players.md) shows how it decides. |
| `Responder` | Plays the best response to a known blueprint. Only `bin/exploit` seats it. |
| `Fish` | Plays a random legal action, never all-in. |
| `Human` | Asks at a terminal prompt (`cli` feature). The web player is in `crates/portal/src/hosting/client.rs`. |

`Players::hydrate_blueprint` loads the blueprint for the `--lookback` flag and returns it as
`&'static dyn Model`, which hides the key type.
