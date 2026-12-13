overrides: cognition.contagion_cost=0.0
parasitic-memes: 100 seeds (1..=100), horizon 8000, survival threshold 0.05

| ablation | coop leads | aggr leads | tie | collapse | coop share (95% Wilson) | mean gap | mean alive |
|---|---|---|---|---|---|---|---|
| none | 61 | 39 | 0 | 0 | 0.610 [0.512, 0.700] | 0.229±0.164 (n=100) | 81.800±1.596 (n=100) |
| vertical-only | 23 | 3 | 74 | 0 | 0.885 [0.710, 0.960] | 0.014±0.007 (n=100) | 115.180±1.655 (n=100) |

| ablation | kind | >0 carriers | survived | fixed | first extinction (steps) | censored seeds | horiz | trans |
|---|---|---|---|---|---|---|---|---|
| none | coop | 80 | 75 | 16 | 3022.057±680.841 (n=35) | 65 | 0.780±0.020 (n=80) | 0.721±0.023 (n=80) |
| none | aggr | 64 | 57 | 13 | 3206.066±496.157 (n=61) | 39 | 0.802±0.030 (n=64) | 0.705±0.028 (n=64) |
| vertical-only | coop | 23 | 13 | 0 | 5085.545±359.316 (n=77) | 23 | 0.000±0.000 (n=23) | 0.421±0.024 (n=23) |
| vertical-only | aggr | 3 | 1 | 0 | 3716.083±277.156 (n=97) | 3 | 0.000±0.000 (n=3) | 0.433±0.062 (n=3) |

| ablation | shares / 1k | meme shares / 1k | attacks / 1k | meme attacks / 1k | mutation rate |
|---|---|---|---|---|---|
| none | 2.631±0.141 (n=100) | 0.768±0.114 (n=100) | 3.242±0.135 (n=100) | 0.550±0.081 (n=100) | 0.050±0.000 (n=100) |
| vertical-only | 2.812±0.096 (n=100) | 0.219±0.032 (n=100) | 3.888±0.131 (n=100) | 0.508±0.037 (n=100) | 0.050±0.000 (n=32) |

| ablation | starting kind | founders | censored founders | lifespan (steps) | offspring / founder | spreads / founder |
|---|---|---|---|---|---|---|
| none | coop | 3623 | 0 | 405.902±7.731 (n=100) | 1.599±0.055 (n=100) | 10.311±0.362 (n=100) |
| none | aggr | 3558 | 0 | 403.960±8.380 (n=100) | 1.630±0.054 (n=100) | 10.063±0.372 (n=100) |
| vertical-only | coop | 3623 | 0 | 412.839±8.979 (n=100) | 1.742±0.053 (n=100) | 0.000±0.000 (n=100) |
| vertical-only | aggr | 3558 | 0 | 393.967±8.134 (n=100) | 1.601±0.048 (n=100) | 0.000±0.000 (n=100) |

| left | right | decided pairs | paired coop share difference (left − right) |
|---|---|---|---|
| none | vertical-only | 26 | -0.308±0.237 (n=26) |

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

overrides: cognition.contagion_cost=0.01
parasitic-memes: 100 seeds (1..=100), horizon 8000, survival threshold 0.05

| ablation | coop leads | aggr leads | tie | collapse | coop share (95% Wilson) | mean gap | mean alive |
|---|---|---|---|---|---|---|---|
| none | 57 | 43 | 0 | 0 | 0.570 [0.472, 0.663] | 0.100±0.164 (n=100) | 72.340±1.372 (n=100) |
| vertical-only | 15 | 3 | 82 | 0 | 0.833 [0.608, 0.942] | 0.009±0.006 (n=100) | 114.430±1.579 (n=100) |

| ablation | kind | >0 carriers | survived | fixed | first extinction (steps) | censored seeds | horiz | trans |
|---|---|---|---|---|---|---|---|---|
| none | coop | 75 | 73 | 19 | 3195.072±659.216 (n=42) | 58 | 0.786±0.023 (n=75) | 0.703±0.024 (n=75) |
| none | aggr | 71 | 67 | 12 | 3107.510±551.128 (n=53) | 47 | 0.792±0.027 (n=71) | 0.701±0.026 (n=71) |
| vertical-only | coop | 15 | 8 | 0 | 4604.294±321.610 (n=85) | 15 | 0.000±0.000 (n=15) | 0.450±0.026 (n=15) |
| vertical-only | aggr | 4 | 0 | 0 | 3486.875±250.201 (n=96) | 4 | 0.000±0.000 (n=4) | 0.474±0.048 (n=4) |

| ablation | shares / 1k | meme shares / 1k | attacks / 1k | meme attacks / 1k | mutation rate |
|---|---|---|---|---|---|
| none | 2.476±0.126 (n=100) | 0.721±0.124 (n=100) | 3.200±0.133 (n=100) | 0.547±0.087 (n=100) | 0.050±0.000 (n=100) |
| vertical-only | 2.830±0.089 (n=100) | 0.173±0.017 (n=100) | 3.557±0.132 (n=100) | 0.463±0.038 (n=100) | 0.050±0.000 (n=18) |

| ablation | starting kind | founders | censored founders | lifespan (steps) | offspring / founder | spreads / founder |
|---|---|---|---|---|---|---|
| none | coop | 3623 | 0 | 390.845±8.065 (n=100) | 1.553±0.055 (n=100) | 9.636±0.341 (n=100) |
| none | aggr | 3558 | 0 | 396.722±7.692 (n=100) | 1.601±0.048 (n=100) | 9.703±0.322 (n=100) |
| vertical-only | coop | 3623 | 0 | 408.881±7.722 (n=100) | 1.733±0.049 (n=100) | 0.000±0.000 (n=100) |
| vertical-only | aggr | 3558 | 0 | 396.987±7.545 (n=100) | 1.582±0.050 (n=100) | 0.000±0.000 (n=100) |

| left | right | decided pairs | paired coop share difference (left − right) |
|---|---|---|---|
| none | vertical-only | 18 | -0.278±0.347 (n=18) |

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

overrides: cognition.contagion_cost=0.02
parasitic-memes: 100 seeds (1..=100), horizon 8000, survival threshold 0.05

| ablation | coop leads | aggr leads | tie | collapse | coop share (95% Wilson) | mean gap | mean alive |
|---|---|---|---|---|---|---|---|
| none | 64 | 36 | 0 | 0 | 0.640 [0.542, 0.727] | 0.284±0.155 (n=100) | 66.250±1.602 (n=100) |
| vertical-only | 10 | 1 | 89 | 0 | 0.909 [0.623, 0.984] | 0.004±0.004 (n=100) | 115.970±1.522 (n=100) |

| ablation | kind | >0 carriers | survived | fixed | first extinction (steps) | censored seeds | horiz | trans |
|---|---|---|---|---|---|---|---|---|
| none | coop | 85 | 81 | 22 | 3066.382±638.917 (n=34) | 66 | 0.763±0.022 (n=85) | 0.682±0.021 (n=85) |
| none | aggr | 63 | 58 | 11 | 2848.515±471.726 (n=66) | 34 | 0.778±0.029 (n=63) | 0.663±0.025 (n=63) |
| vertical-only | coop | 10 | 3 | 0 | 4735.111±328.675 (n=90) | 10 | 0.000±0.000 (n=10) | 0.446±0.031 (n=10) |
| vertical-only | aggr | 1 | 1 | 0 | 3262.010±225.650 (n=99) | 1 | 0.000 (n=1, CI n/a) | 0.367 (n=1, CI n/a) |

| ablation | shares / 1k | meme shares / 1k | attacks / 1k | meme attacks / 1k | mutation rate |
|---|---|---|---|---|---|
| none | 2.420±0.134 (n=100) | 0.733±0.119 (n=100) | 3.043±0.148 (n=100) | 0.531±0.075 (n=100) | 0.050±0.000 (n=100) |
| vertical-only | 2.829±0.095 (n=100) | 0.164±0.018 (n=100) | 3.648±0.133 (n=100) | 0.441±0.032 (n=100) | 0.050±0.000 (n=12) |

| ablation | starting kind | founders | censored founders | lifespan (steps) | offspring / founder | spreads / founder |
|---|---|---|---|---|---|---|
| none | coop | 3623 | 0 | 387.529±8.065 (n=100) | 1.550±0.049 (n=100) | 9.172±0.312 (n=100) |
| none | aggr | 3558 | 0 | 392.659±8.427 (n=100) | 1.576±0.049 (n=100) | 9.533±0.325 (n=100) |
| vertical-only | coop | 3623 | 0 | 405.258±9.486 (n=100) | 1.716±0.062 (n=100) | 0.000±0.000 (n=100) |
| vertical-only | aggr | 3558 | 0 | 383.529±7.870 (n=100) | 1.537±0.050 (n=100) | 0.000±0.000 (n=100) |

| left | right | decided pairs | paired coop share difference (left − right) |
|---|---|---|---|
| none | vertical-only | 11 | 0.000±0.264 (n=11) |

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

overrides: cognition.contagion_cost=0.05
parasitic-memes: 100 seeds (1..=100), horizon 8000, survival threshold 0.05

| ablation | coop leads | aggr leads | tie | collapse | coop share (95% Wilson) | mean gap | mean alive |
|---|---|---|---|---|---|---|---|
| none | 52 | 48 | 0 | 0 | 0.520 [0.423, 0.615] | 0.048±0.178 (n=100) | 53.350±1.479 (n=100) |
| vertical-only | 2 | 0 | 98 | 0 | 1.000 [0.342, 1.000] | 0.001±0.001 (n=100) | 113.540±1.483 (n=100) |

| ablation | kind | >0 carriers | survived | fixed | first extinction (steps) | censored seeds | horiz | trans |
|---|---|---|---|---|---|---|---|---|
| none | coop | 68 | 64 | 24 | 2808.216±556.391 (n=51) | 49 | 0.692±0.038 (n=68) | 0.600±0.020 (n=68) |
| none | aggr | 62 | 60 | 22 | 3011.875±617.073 (n=48) | 52 | 0.697±0.031 (n=62) | 0.609±0.025 (n=62) |
| vertical-only | coop | 2 | 1 | 0 | 3945.674±285.311 (n=98) | 2 | 0.000±0.000 (n=2) | 0.394±0.033 (n=2) |
| vertical-only | aggr | 0 | 0 | 0 | 2808.310±194.426 (n=100) | 0 | n/a | n/a |

| ablation | shares / 1k | meme shares / 1k | attacks / 1k | meme attacks / 1k | mutation rate |
|---|---|---|---|---|---|
| none | 2.074±0.121 (n=100) | 0.618±0.102 (n=100) | 2.937±0.134 (n=100) | 0.518±0.081 (n=100) | 0.050±0.000 (n=100) |
| vertical-only | 2.760±0.090 (n=100) | 0.132±0.014 (n=100) | 3.504±0.127 (n=100) | 0.362±0.024 (n=100) | 0.050±0.000 (n=2) |

| ablation | starting kind | founders | censored founders | lifespan (steps) | offspring / founder | spreads / founder |
|---|---|---|---|---|---|---|
| none | coop | 3623 | 0 | 371.825±7.377 (n=100) | 1.428±0.048 (n=100) | 8.142±0.269 (n=100) |
| none | aggr | 3558 | 0 | 377.504±8.137 (n=100) | 1.418±0.049 (n=100) | 8.360±0.284 (n=100) |
| vertical-only | coop | 3623 | 0 | 396.294±8.407 (n=100) | 1.614±0.055 (n=100) | 0.000±0.000 (n=100) |
| vertical-only | aggr | 3558 | 0 | 365.815±7.383 (n=100) | 1.421±0.047 (n=100) | 0.000±0.000 (n=100) |

| left | right | decided pairs | paired coop share difference (left − right) |
|---|---|---|---|
| none | vertical-only | 2 | -0.500±0.980 (n=2) |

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

overrides: cognition.contagion_cost=0.2
parasitic-memes: 100 seeds (1..=100), horizon 8000, survival threshold 0.05

| ablation | coop leads | aggr leads | tie | collapse | coop share (95% Wilson) | mean gap | mean alive |
|---|---|---|---|---|---|---|---|
| none | 26 | 23 | 0 | 51 | 0.531 [0.394, 0.663] | 0.005±0.259 (n=49) | 7.700±1.904 (n=100) |
| vertical-only | 0 | 0 | 100 | 0 | n/a | 0.000±0.000 (n=100) | 114.980±1.534 (n=100) |

| ablation | kind | >0 carriers | survived | fixed | first extinction (steps) | censored seeds | horiz | trans |
|---|---|---|---|---|---|---|---|---|
| none | coop | 29 | 29 | 14 | 3346.368±467.012 (n=76) | 24 | 0.508±0.093 (n=29) | 0.490±0.022 (n=29) |
| none | aggr | 30 | 30 | 13 | 3005.481±450.121 (n=81) | 19 | 0.513±0.085 (n=30) | 0.490±0.023 (n=30) |
| vertical-only | coop | 0 | 0 | 0 | 1986.210±117.333 (n=100) | 0 | n/a | n/a |
| vertical-only | aggr | 0 | 0 | 0 | 1648.820±86.770 (n=100) | 0 | n/a | n/a |

| ablation | shares / 1k | meme shares / 1k | attacks / 1k | meme attacks / 1k | mutation rate |
|---|---|---|---|---|---|
| none | 2.039±0.116 (n=100) | 0.795±0.087 (n=100) | 2.616±0.146 (n=100) | 0.575±0.080 (n=100) | 0.050±0.000 (n=49) |
| vertical-only | 2.678±0.096 (n=100) | 0.048±0.004 (n=100) | 3.348±0.130 (n=100) | 0.189±0.010 (n=100) | n/a |

| ablation | starting kind | founders | censored founders | lifespan (steps) | offspring / founder | spreads / founder |
|---|---|---|---|---|---|---|
| none | coop | 3623 | 0 | 313.564±7.286 (n=100) | 1.101±0.048 (n=100) | 5.512±0.174 (n=100) |
| none | aggr | 3558 | 0 | 311.459±7.507 (n=100) | 1.111±0.051 (n=100) | 5.572±0.171 (n=100) |
| vertical-only | coop | 3623 | 0 | 323.946±7.873 (n=100) | 1.234±0.049 (n=100) | 0.000±0.000 (n=100) |
| vertical-only | aggr | 3558 | 0 | 309.564±6.722 (n=100) | 1.103±0.042 (n=100) | 0.000±0.000 (n=100) |

| left | right | decided pairs | paired coop share difference (left − right) |
|---|---|---|---|
| none | vertical-only | 0 | n/a |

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

