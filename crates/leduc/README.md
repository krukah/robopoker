# leduc

Leduc Hold'em solver for MCCFR framework validation

Part of the [robopoker](https://github.com/krukah/robopoker) workspace — see the top-level README for the full architecture and crate map.

## Rules

Standard Leduc hold'em (Southey et al. 2005), as OpenSpiel's `leduc_poker` plays it:

- Six cards, J, Q and K in two suits. Each player antes 1 and is dealt one hole card.
- Two betting rounds, with a public board card dealt between them. Player 0 acts first in both.
- A round allows two bets: a bet, then one raise. Bets are 2 in round 1 and 4 in round 2.
  - With no bet to face: check or bet (`Raise`).
  - Facing a bet: fold, call or raise.
  - Facing a raise: fold or call.
- At showdown a pair with the board wins, else the higher rank; equal ranks split.

A hand risks at most 13 chips (1 + 2·2 + 2·4). Ignoring suits, which are strategically
irrelevant, there are 288 information sets: 96 facing a bet, with three actions, and 192 with
two. `Spot` names a round's position by its actions so far (`Open`, `Check`, `Bet`,
`CheckBet`, `BetRaise`, `CheckBetRaise`).

`src/state/rules.rs` checks these counts, and the uniform profile's exact values: player 0's
value is −5/64 and the two best responses gain 1709/360 between them. Trained play approaches
the published game value for player 0 of about −0.0856.
