Tier 2: does our blueprint choose what Pluribus chose?

Agreement with Pluribus is not correctness: Pluribus is not a Nash equilibrium
and was playing a different game. A *low* agreement rate on a spot type is a
lead worth pulling; a high one is weak evidence of nothing being badly wrong.

- **Agreement** — how often our argmax matches. It throws away the distribution.
- **Perplexity** — `exp` of the mean negative log-likelihood of Pluribus's
  actual action under our distribution. Reads as *"our blueprint was
  effectively choosing uniformly among this many actions"*. A policy that
  hedges correctly beats one that guesses right half the time and assigns zero
  the rest.

Neither means anything without a floor to compare against, so [`Agreement`]
carries two: [`Agreement::naive`], the score from always predicting the
single most common action, and [`Agreement::spread`], the mean size of the
choice set. A blueprint that cannot beat `naive` has told us nothing.
