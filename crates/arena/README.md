# arena

`arena` turns stored hand histories into performance estimates. It replays each hand through the
game engine, then applies the card half of **AIVAT**: a trained blueprint is the control variate
that takes the luck of the turn and river out of a result. AIVAT covers heads-up hands only.

```mermaid
flowchart TD
    DB[("PostgreSQL<br/>hands / players / actions")]
    DB -->|"EvaluationRepository::eval_bundle"| BUNDLE["HandRecord + Participants + Plays"]
    BUNDLE --> REP["Replay::replay"]
    REP -->|rebuild the Witness| RECAP["Recap, per-hand result"]
    RECAP -->|"Metrics::summarize"| SUM["Summary<br/>raw win-rate, stddev"]
    BUNDLE --> AIVAT["Aivat::evaluate"]
    BP[("blueprint + isomorphism tables")] -->|eval_chance_correction| AIVAT
    AIVAT -->|per hand| RES["adjusted result"]
    SUM --> DELTA["Aivat::summarize"]
    RES --> DELTA
    DELTA --> OUT["AivatDelta<br/>adjusted winnings,<br/>reduction factor, p-value"]
```

Each deal of the turn or river supplies a correction term:

```mermaid
flowchart LR
    C["chance node, turn / river"] -->|"every card that could come"| AVG["average baseline"]
    C -->|"the card that came"| OBS["observed baseline"]
    BP[("V(I) of the next player to act")] --> AVG
    BP --> OBS
    AVG -->|"average minus observed"| ACC[("sum of corrections")]
    OBS --> ACC
    ACC -->|"adjusted = raw + corrections"| RES["adjusted result"]
```

A correction averages to zero over the deal whoever is playing, so the estimate is unbiased for a bot and a person alike.

Three sources of luck stay in the result:

- **Which action a mixed strategy drew.** AIVAT's action terms need a value for each action. The blueprint stores one value for the whole information set (`mccfr::Encounter`), so there is nothing to compare. They would also need the player's true policy, which only the plain `blueprint` bot has on file.
- **The hole cards and the flop.** The flop alone has 17,296 deals.
- **A runout after an all-in**, where nobody acts again.
