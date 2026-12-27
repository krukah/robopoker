Poker Hand History (PHH) parsing, chip-exact replay, and the 6-max → 2-max
reduction used to evaluate a heads-up blueprint against multiway logs. The
defaults point at the 10,000 Pluribus hands published with Brown & Sandholm
(2019); nothing else here is specific to them.

A file parses to a [`Record`]. [`Replay::replay`] turns that into an [`Outcome`],
and a [`Shape`] says how the hand relates to our heads-up tree. Four consumers
read the result:

- **conformance** — does [`Replay::replay`] reproduce every logged `finishing_stacks`?
  An independent reference implementation of multiway settlement.
- **calibration** — do the observed bet sizes land on our raise grid?
  Reads [`Node`] and needs no blueprint.
- **agreement** ([`Agreement`]) — does our blueprint choose what Pluribus
  chose, on the hands that are heads-up in our tree's sense? One [`Oracle`]
  query per logged decision.
- **value** ([`Ledger`]) — what was Pluribus's decision worth against our
  blueprint, next to what ours was worth?

Agreement is similarity; value is the closest thing to strength this corpus
can support.
