overrides: scarcity.level="low"
no-memes: 200 seeds (1..=200), horizon 1000, survival threshold 0.05

| ablation | coop leads | aggr leads | tie | collapse | coop share (95% Wilson) | mean gap | mean alive |
|---|---|---|---|---|---|---|---|
| none | 0 | 0 | 200 | 0 | n/a | 0.000±0.000 (n=200) | 103.795±1.241 (n=200) |

| ablation | kind | >0 carriers | survived | fixed | first extinction (steps) | censored seeds | horiz | trans |
|---|---|---|---|---|---|---|---|---|
| none | coop | 0 | 0 | 0 | n/a | 0 | n/a | n/a |
| none | aggr | 0 | 0 | 0 | n/a | 0 | n/a | n/a |

| ablation | shares / 1k | meme shares / 1k | attacks / 1k | meme attacks / 1k | mutation rate |
|---|---|---|---|---|---|
| none | 3.380±0.088 (n=200) | 0.000±0.000 (n=200) | 4.343±0.136 (n=200) | 0.000±0.000 (n=200) | n/a |

| ablation | starting kind | founders | censored founders | lifespan (steps) | offspring / founder | spreads / founder |
|---|---|---|---|---|---|---|
| none | coop | 0 | 0 | n/a | n/a | n/a |
| none | aggr | 0 | 0 | n/a | n/a | n/a |

How to read this:
- Leads compare final carrier counts, not survival. Tie includes both absent; collapse means nobody alive.
- Coop share = coop leads / all leads. Gap = coop − aggr prevalence, excluding collapses.
- Presence, survival and fixation count seeds out of all seeds. Survival needs a carrier and final prevalence ≥ threshold; fixed means every living agent carries it, with at least one alive.
- First extinction averages the first zero after seeding, even if the kind returns. Initially absent kinds are excluded; no loss by horizon is right-censored, not an extinction.
- Horiz = horizontal fraction of final carriers; trans = mean transmissibility of final copies. Mutation rate averages all final copies. Missing kinds/copies are excluded.
- Shares and attacks count executed events per 1,000 agent-steps (sum of agents alive at each step start). Meme columns count the subset selected by a meme proposal.
- Fitness groups founders by starting kind, even if it changes later. Within each seed divide by all founders of that kind; omit empty cohorts. Lifespan is capped at horizon (living founders censored). Each child counts for both parents; spreads count successful horizontal transfers of any kind from those founders, including imitation.
- Paired differences average coop lead indicators (1 or 0) subtracted within seed, only where both runs had a lead.
- ± = approximate 95% normal half-width across equally weighted seeds (n); n/a = undefined. Intervals are not adjusted for multiple comparisons.
- Placebo removes meme strength; equal-cost equalizes starter upkeep; vertical-only blocks horizontal spread.

overrides: scarcity.level="mid"
no-memes: 200 seeds (1..=200), horizon 1000, survival threshold 0.05

| ablation | coop leads | aggr leads | tie | collapse | coop share (95% Wilson) | mean gap | mean alive |
|---|---|---|---|---|---|---|---|
| none | 0 | 0 | 200 | 0 | n/a | 0.000±0.000 (n=200) | 31.210±0.817 (n=200) |

| ablation | kind | >0 carriers | survived | fixed | first extinction (steps) | censored seeds | horiz | trans |
|---|---|---|---|---|---|---|---|---|
| none | coop | 0 | 0 | 0 | n/a | 0 | n/a | n/a |
| none | aggr | 0 | 0 | 0 | n/a | 0 | n/a | n/a |

| ablation | shares / 1k | meme shares / 1k | attacks / 1k | meme attacks / 1k | mutation rate |
|---|---|---|---|---|---|
| none | 1.823±0.054 (n=200) | 0.000±0.000 (n=200) | 2.524±0.091 (n=200) | 0.000±0.000 (n=200) | n/a |

| ablation | starting kind | founders | censored founders | lifespan (steps) | offspring / founder | spreads / founder |
|---|---|---|---|---|---|---|
| none | coop | 0 | 0 | n/a | n/a | n/a |
| none | aggr | 0 | 0 | n/a | n/a | n/a |

How to read this:
- Leads compare final carrier counts, not survival. Tie includes both absent; collapse means nobody alive.
- Coop share = coop leads / all leads. Gap = coop − aggr prevalence, excluding collapses.
- Presence, survival and fixation count seeds out of all seeds. Survival needs a carrier and final prevalence ≥ threshold; fixed means every living agent carries it, with at least one alive.
- First extinction averages the first zero after seeding, even if the kind returns. Initially absent kinds are excluded; no loss by horizon is right-censored, not an extinction.
- Horiz = horizontal fraction of final carriers; trans = mean transmissibility of final copies. Mutation rate averages all final copies. Missing kinds/copies are excluded.
- Shares and attacks count executed events per 1,000 agent-steps (sum of agents alive at each step start). Meme columns count the subset selected by a meme proposal.
- Fitness groups founders by starting kind, even if it changes later. Within each seed divide by all founders of that kind; omit empty cohorts. Lifespan is capped at horizon (living founders censored). Each child counts for both parents; spreads count successful horizontal transfers of any kind from those founders, including imitation.
- Paired differences average coop lead indicators (1 or 0) subtracted within seed, only where both runs had a lead.
- ± = approximate 95% normal half-width across equally weighted seeds (n); n/a = undefined. Intervals are not adjusted for multiple comparisons.
- Placebo removes meme strength; equal-cost equalizes starter upkeep; vertical-only blocks horizontal spread.

overrides: scarcity.level="high"
no-memes: 200 seeds (1..=200), horizon 1000, survival threshold 0.05

| ablation | coop leads | aggr leads | tie | collapse | coop share (95% Wilson) | mean gap | mean alive |
|---|---|---|---|---|---|---|---|
| none | 0 | 0 | 91 | 109 | n/a | 0.000±0.000 (n=91) | 0.845±0.167 (n=200) |

| ablation | kind | >0 carriers | survived | fixed | first extinction (steps) | censored seeds | horiz | trans |
|---|---|---|---|---|---|---|---|---|
| none | coop | 0 | 0 | 0 | n/a | 0 | n/a | n/a |
| none | aggr | 0 | 0 | 0 | n/a | 0 | n/a | n/a |

| ablation | shares / 1k | meme shares / 1k | attacks / 1k | meme attacks / 1k | mutation rate |
|---|---|---|---|---|---|
| none | 1.089±0.057 (n=200) | 0.000±0.000 (n=200) | 1.895±0.083 (n=200) | 0.000±0.000 (n=200) | n/a |

| ablation | starting kind | founders | censored founders | lifespan (steps) | offspring / founder | spreads / founder |
|---|---|---|---|---|---|---|
| none | coop | 0 | 0 | n/a | n/a | n/a |
| none | aggr | 0 | 0 | n/a | n/a | n/a |

How to read this:
- Leads compare final carrier counts, not survival. Tie includes both absent; collapse means nobody alive.
- Coop share = coop leads / all leads. Gap = coop − aggr prevalence, excluding collapses.
- Presence, survival and fixation count seeds out of all seeds. Survival needs a carrier and final prevalence ≥ threshold; fixed means every living agent carries it, with at least one alive.
- First extinction averages the first zero after seeding, even if the kind returns. Initially absent kinds are excluded; no loss by horizon is right-censored, not an extinction.
- Horiz = horizontal fraction of final carriers; trans = mean transmissibility of final copies. Mutation rate averages all final copies. Missing kinds/copies are excluded.
- Shares and attacks count executed events per 1,000 agent-steps (sum of agents alive at each step start). Meme columns count the subset selected by a meme proposal.
- Fitness groups founders by starting kind, even if it changes later. Within each seed divide by all founders of that kind; omit empty cohorts. Lifespan is capped at horizon (living founders censored). Each child counts for both parents; spreads count successful horizontal transfers of any kind from those founders, including imitation.
- Paired differences average coop lead indicators (1 or 0) subtracted within seed, only where both runs had a lead.
- ± = approximate 95% normal half-width across equally weighted seeds (n); n/a = undefined. Intervals are not adjusted for multiple comparisons.
- Placebo removes meme strength; equal-cost equalizes starter upkeep; vertical-only blocks horizontal spread.
