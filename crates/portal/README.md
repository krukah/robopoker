# portal

The one actix-web server: the analysis API (`topology`, `strategy`, `gameplay`,
`training`, `litmus`) and live game hosting (`hosting`).

```mermaid
flowchart LR
  C["client · HTTP / WS"] --> P{{"portal<br/>actix-web"}}
  P -->|"/auth/*"| B["bouncer<br/>JWT · Argon2"]
  P -->|"/room/*"| R["parlor<br/>live games"]
  P -->|"/strategy · /topology<br/>/gameplay · /training · /litmus"| A["analysis APIs"]
  R --> N["nlhe · subgame"]
  A --> L[("daybook<br/>Postgres")]
  B --> L
```

## Run

```bash
# The server (needs DB_URL)
BIND_ADDR=0.0.0.0:8888 cargo run --bin backend -- --regime pluribus --version v1

curl http://localhost:8888/health
# A cacheable lookup, as the client sends it
curl -G --data-urlencode 'q={"street":"P"}' http://localhost:8888/topology/exp-wrt-str
```

`SKIP_BLUEPRINT=1` starts the server without loading the blueprint into memory. The analysis API
works; no bot can take a seat.

## Routes

| Scope | Routes |
|---|---|
| `/health` | GET |
| `/auth` | POST `register`, `login`, `logout`; GET `me` |
| `/room` | POST `start`, `leave/{room_id}`; GET `enter/{room_id}` (WebSocket) |
| `/strategy` | `policy`, `blueprint`, `solve`, `range`, `signalled`; GET `grid-usage` |
| `/topology` | `exp-wrt-str`, `exp-wrt-obs`, `gloss`; POST `exp-wrt-abs`, `hst-wrt-abs`, `hst-wrt-obs`, `nbr-any-abs`, `nbr-obs-abs`, `nbr-abs-abs`, `nbr-kfn-abs`, `nbr-knn-abs`, `nbr-kgn-abs`, `replace-obs`, `distance` |
| `/gameplay` | POST `summary`, `aivat`, `hands`; GET `hand/{id}` |
| `/training` | GET `status`, `stats`, `street-stats`, `saturation`; POST `snapshots`, `cold`, `hot`, `convergence` |
| `/litmus` | POST `run`, `run/markdown`: run a posted scenario catalog against the blueprint |

A route with no method named answers both GET and POST.

## Edge caching

Cloudflare caches a lookup by its URL, and it never caches a POST. So the lookups
below also answer a GET, with the request as JSON in `?q=` (`grid-usage` takes no
request). Each is a pure function of its request. A 200 from one carries the
`Cache-Control` its `Shelf` names; an error carries none, so it is never cached.

| Shelf | Routes | Edge TTL |
|---|---|---|
| `Blueprint` | `/strategy/{policy,blueprint,range,signalled,solve,grid-usage}` | 1h, then stale for up to a day while it refetches (prod republishes hourly) |
| `Topology` | `/topology/{exp-wrt-str,exp-wrt-obs,gloss}` | 7d |

`exp-wrt-abs`, `replace-obs`, the histograms and the neighbour lookups draw a random hand in
SQL, so they stay POST-only and uncached: a cached draw would answer every "another hand" with
the same one. `/training/*` is live.
