Benchmark harness for playing the blueprint against external poker APIs.

A client crate supplies only [`Rival`]: its transport, its wire vocabulary, and the translation
into our [`Witness`](kicker::Witness). This crate owns everything else.

| Module | Type | Role |
|---|---|---|
| [`rival`] | [`Rival`] | the one trait a client implements |
| [`outcome`] | [`Outcome`] | one hand's bb, plus the opponent's AIVAT if it reports one |
| [`stats`] | [`Stats`] | mean / spread / 95% interval, per 100 hands |
| [`mode`] | [`Mode`] | fixed sample vs. run-until-stopped, and the pacing each implies |
| [`lineup`] | [`Lineup`] | the `--variants` grammar, including `*N` session counts |
| [`throttle`] | [`Throttle`] | global in-flight cap on one service |
| [`recorder`] | [`Recorder`] | hand-history rows for one session |
| [`benchmark`] | [`Benchmark`] | the hand loop, the statistics, the scoreboard row |
| [`runtime`] | [`Runtime`] | one container: hydrate once, fan out sessions |
| [`mirror`] | [`Mirror`] | a match between two players in this process, each deal from both seats |
