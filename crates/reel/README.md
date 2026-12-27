# reel

The Frame Function: it renders the tree of any `CfrGame` as a scripted, deterministic animation. An
authored hand is explored phase by phase, one trajectory per frame. The chosen line then freezes as
the site's Tree panel draws it (taken cell lit and ringed, siblings at 40%), and the next phase
appears. NLHE and Kuhn both ship, each in two orientations.

```mermaid
flowchart LR
  subgraph mccfr
    game["CfrGame (E, T)"]
  end
  subgraph gamedir ["game/"]
    scenic["Scenic: CfrGame<br/><i>demo · reveals · phase · badge · deed · glyph</i>"]
  end
  subgraph script ["script/"]
    scene["Scene&lt;G&gt;<br/><i>Demo → layers + stints</i>"]
    deed["Deed<br/><i>the paint vocabulary</i>"]
    tally["Tally<br/><i>the optional terminal column</i>"]
  end
  subgraph geometry ["geometry/"]
    slot["Slot<br/><i>tile-index newtype</i>"]
    orient["Orient<br/><i>Landscape | Portrait</i>"]
    lay["Lay<br/><i>(layer, slot) → Point/Rect</i>"]
  end
  subgraph motion ["motion/"]
    lcg["Lcg<br/><i>seeded, reproducible</i>"]
    probe["Probe<br/><i>line enumeration + gain</i>"]
    film["Film&lt;G: Scenic, P: Palette&gt;<br/><i>the Frame Function</i>"]
    span["Span&lt;'film, G, P&gt;<br/><i>per-phase lazy Iterator</i>"]
  end
  subgraph canvas ["canvas/"]
    frame["Frame = Vec&lt;Mark&gt;"]
    mark["Mark<br/><i>Block | Label | Trace | Slice | Disc</i>"]
  end
  subgraph color ["color/"]
    paint["Palette<br/><i>Paper · Ink (SVG) · Css (Leptos)</i>"]
  end
  game --> scenic
  scenic --> scene
  scenic --> tally --> scene
  scenic --> deed --> paint
  scene --> probe
  lcg --> probe
  slot --> probe
  probe --> span
  span --> film
  scene --> film
  orient --> lay
  lay --> film
  paint --> film
  film --> frame
  frame --> mark
  mark -->|"svg()"| out["flipbook SVG · frame SVGs, -light and -dark<br/>→ any rasterizer → GIF/PNG"]
```

## Module layout

Every directory re-exports flat, so the public API is `reel::*` regardless of depth. One type per file.

| Directory | Owns |
|---|---|
| `game/` | the mccfr seam — `Scenic`, `Atlas`, the NLHE and Kuhn impls |
| `game/chart/` | client-facing data over a game: `Range`, `Posterior`, `Verdict` |
| `script/` | the authored hand — `Demo`, `Step`, `Scene`, `Layer`, `Stint`, `Tally`, `Deed` |
| `geometry/` | (layer, slot) layout — `Lay`, `Orient`, `Brink`, `Slot` |
| `geometry/coord/` | coordinates — `Along`, `Cross`, `Axial`, `Point`, `Rect` |
| `motion/` | choreography on the reel clock — `Film`, `Span`, `Probe`, `Lcg`, `Easing` |
| `canvas/` | pure render data — `Frame`, `Mark`, `Anchor`, `Face`, `Token`, `Rune` |
| `color/` | the paint seam — `Palette`, `Paper`, `Ink`, `Css`, `Paint`, `Tint` |
| `panels/` | composed panels — `Panel`, `Ensemble`, `Trio`, `Curve`, `Dial`, `Sheet` |

## Rules

- **All layout happens in abstract (layer, slot) space.** `Orient` is a single axis swap, so the
  horizontal (`Landscape`) and vertical (`Portrait`) trees are two projections of one structure.
  Glyphs stay upright in both.
- **`Mark` is pure data.** This crate renders it to SVG strings, and the client's `FilmStrip` mounts
  it as Leptos views. Frame equality is structural, which powers the no-jitter dedup.
- **All game specifics enter through `Scenic`.** Its menus are the real legal actions along the demo
  line. `Deed` is the semantic action that the palette paints, so paint never sees an edge type.
- **`Layer::Board` and `Layer::Settle` open and close a phase**, each on a full-height lane of
  street material (pocket stock, felt, settlement parchment). `Layer::Choice` lives between them, on
  the tree's bare striped ground.
- **Choreography is authored.** Every "random" choice comes from a seeded `Lcg`.
  - A phase lasts at most `SPAN` frames. Probes grow one edge per frame and reset sharply.
  - No two consecutive edges of a line are identical. A fold or a call ends the line.
  - Consecutive probes open with different first actions while more than one is left.
  - The chosen line closes each phase and freezes in `fg`. Later phases stay hidden until reached.
  - Only the completed hand lingers (`LINGER`).
- **The settlement appears only in the closing frames.** A scene may close with a `Tally`: the seat that
  took the pot, how the hand ended, and the result tiles. `Demo::settled` attaches it, and only
  `close()` paints it, because an earlier one would spoil an outcome that the probes still explore.
  Kuhn ships without one. NLHE shows the pot, then the signed net after a fold, or hero's made hand
  after a showdown: a `Witness` never holds villain's cards, so no surface invents a winner.

## Registers

`Palette` is the paint seam. `color/css.rs` names the CSS variable of each slot, so the app's theme
owns the values. `color/paper.rs` and `color/ink.rs` hold concrete hex for the standalone assets: the
light and dark tokens of the krukah design system (krukah/design `tokens.json`).
`stripe` is the one exception: `Paper` and `Ink` tint alternate lanes, and the skin leaves them
transparent.

`Deed::Raise` grades the raise ink to the all-in ink over the pot ratio: `Paint::grade` in hex for
`Paper` and `Ink`, a `color-mix()` for `Css`. `regret` blends the fold ink toward the raise ink for a
gain and toward the call ink for a loss.

Type is one face at one weight: Fragment Mono for `Face::Text`, `Caps` (tracked 0.1em like the
tree's gutter) and `Data`, and the suit glyph for `Face::Pip`. An SVG viewed without Fragment Mono
installed falls back to the platform mono.

## Usage

```bash
cargo run -p reel          # → docs/assets/components/<name>-{light,dark}.svg
                           #   + docs/assets/_frames/<name>-{light,dark}/{NNNN,still}.svg
```

`<name>` is `tree_v1_connected`, `tree_v1_transposed`, `triplet`, `equity`, or a Kuhn twin
(`tree_kuhn`, `kuhn_tree_portrait`, `kuhn_triplet`, `kuhn_equity`).
