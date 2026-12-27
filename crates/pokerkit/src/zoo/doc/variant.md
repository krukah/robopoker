Who plays for us.

A [`Bot`] is two independent choices, and its label spells them out. That label is its whole
identity: the CLI token, the metric label, the database username (`bot:<label>`) and, hashed, its
UUID. Nothing else names a bot.

| | samples | plays its likeliest action |
|---|---|---|
| **looks up** | `blueprint` | `blueprint+dirac` |
| **searches** | `search` | `search+dirac` |

[`Bot::default`] is `search`. [`Variant`] adds `fish`, which plays at random.

Hands are stored by UUID, so changing a label starts a new record. Do that when a bot's play
changes enough that its old hands no longer describe it.

This is plain data, so the browser client can use it. `parlor` turns it into a player.
