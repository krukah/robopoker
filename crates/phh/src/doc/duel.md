Tier 3: what a logged decision was worth, against what ours was worth.

Agreement ([`crate::Agreement`]) is not strength: the log records what happened after Pluribus's
action, so the moment our bot deviates there is no continuation to score. A duel generates one. At
each logged decision it plays the hand out twice with our own strategy driving **both** seats, once
behind the action the log took and once behind the action we would have taken.

[`Duel::delta`] is the difference, in big blinds: **how much substituting the logged decision for
ours gains against our own strategy.** Both branches run through the identical rollout, so whatever
our value function gets wrong largely cancels out of the difference.

# What the sign measures

δ does not compare two players. It asks one question about one strategy: **is there a better move
here than the one we make, against ourselves?**

A converged blueprint best-responds to itself. Every action in its support has equal value against
it and every action outside is worse, so every substitution gives δ ≤ 0. **δ > 0 is a positive
measurement that we are not converged at that node: the log found a profitable deviation against
us.** That makes [`Ledger`] a local best response with the log's real decisions as the probe set,
and [`Ledger::delta`] **a lower bound on our own exploitability**, in big blinds per decision. Lower
is better. The bound is only ever loose in the safe direction, since a probe set of a few thousand
human-chosen actions cannot find every leak.

For scale, a strategy that always checks or calls reads **+0.6188 bb/decision** on this corpus
(`cargo run -p phh --example rollout`).

Read [`Ledger::t`] first: a sign inside two standard errors is noise. The residual bias runs in our
favor, because the log's action was chosen against five human professionals and our bot plays the
continuation. So δ ≈ 0 is weaker evidence of soundness than δ > 0 is of a leak.

# Where the cards come from

The corpus deals every player's hole cards face-up, so a [`World`] samples *only* the streets the
log never reached. Using the real cards is not cheating: no strategy in the rollout ever sees them,
and they enter only at settlement. Both branches share them, and the rollout's random stream, so a
world where the branches agree contributes exactly zero. These common random numbers make the
difference of two noisy means far tighter than either mean.
