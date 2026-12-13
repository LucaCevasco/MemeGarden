cooperation-vs-selfish-low: 200 seeds (1..=200), horizon 1000, survival threshold 0.05

| ablation | coop leads | aggr leads | tie | collapse | coop share (95% Wilson) | mean gap | mean alive |
|---|---|---|---|---|---|---|---|
| none | 131 | 66 | 3 | 0 | 0.665 [0.596, 0.727] | 0.194±0.077 (n=200) | 75.025±1.638 (n=200) |
| placebo | 111 | 89 | 0 | 0 | 0.555 [0.486, 0.622] | 0.089±0.084 (n=200) | 76.035±1.562 (n=200) |
| equal-cost | 101 | 97 | 2 | 0 | 0.510 [0.441, 0.579] | 0.048±0.084 (n=200) | 73.835±1.579 (n=200) |
| placebo+equal-cost | 96 | 101 | 3 | 0 | 0.487 [0.418, 0.557] | 0.004±0.088 (n=200) | 76.280±1.659 (n=200) |
| vertical-only | 128 | 61 | 11 | 0 | 0.677 [0.608, 0.740] | 0.051±0.016 (n=200) | 98.375±1.150 (n=200) |
| equal-cost+vertical-only | 105 | 90 | 5 | 0 | 0.538 [0.468, 0.607] | 0.006±0.018 (n=200) | 97.925±1.177 (n=200) |
| placebo+equal-cost+vertical-only | 108 | 86 | 6 | 0 | 0.557 [0.486, 0.625] | 0.017±0.014 (n=200) | 99.770±1.115 (n=200) |

| ablation | kind | >0 carriers | survived | fixed | first extinction (steps) | censored seeds | horiz | trans |
|---|---|---|---|---|---|---|---|---|
| none | coop | 194 | 191 | 13 | 802.833±140.912 (n=6) | 194 | 0.578±0.026 (n=194) | 0.450±0.001 (n=194) |
| none | aggr | 178 | 172 | 2 | 679.261±99.401 (n=23) | 177 | 0.637±0.027 (n=178) | 0.450±0.001 (n=178) |
| placebo | coop | 190 | 188 | 10 | 820.500±65.473 (n=10) | 190 | 0.594±0.025 (n=190) | 0.450±0.001 (n=190) |
| placebo | aggr | 183 | 175 | 2 | 736.722±63.243 (n=18) | 182 | 0.644±0.026 (n=183) | 0.451±0.001 (n=183) |
| equal-cost | coop | 186 | 182 | 7 | 685.714±118.515 (n=14) | 186 | 0.611±0.026 (n=186) | 0.450±0.000 (n=186) |
| equal-cost | aggr | 188 | 180 | 5 | 733.333±131.131 (n=12) | 188 | 0.611±0.029 (n=188) | 0.451±0.001 (n=188) |
| placebo+equal-cost | coop | 180 | 175 | 10 | 739.600±67.293 (n=20) | 180 | 0.615±0.027 (n=180) | 0.450±0.001 (n=180) |
| placebo+equal-cost | aggr | 183 | 177 | 10 | 724.235±91.298 (n=17) | 183 | 0.618±0.028 (n=183) | 0.451±0.001 (n=183) |
| vertical-only | coop | 200 | 193 | 0 | n/a | 200 | 0.000±0.000 (n=200) | 0.450±0.000 (n=200) |
| vertical-only | aggr | 199 | 167 | 0 | 976.000 (n=1, CI n/a) | 199 | 0.000±0.000 (n=199) | 0.450±0.000 (n=199) |
| equal-cost+vertical-only | coop | 199 | 189 | 0 | 800.000 (n=1, CI n/a) | 199 | 0.000±0.000 (n=199) | 0.450±0.000 (n=199) |
| equal-cost+vertical-only | aggr | 200 | 185 | 0 | n/a | 200 | 0.000±0.000 (n=200) | 0.450±0.000 (n=200) |
| placebo+equal-cost+vertical-only | coop | 200 | 192 | 0 | n/a | 200 | 0.000±0.000 (n=200) | 0.450±0.000 (n=200) |
| placebo+equal-cost+vertical-only | aggr | 200 | 181 | 0 | n/a | 200 | 0.000±0.000 (n=200) | 0.450±0.000 (n=200) |

| ablation | shares / 1k | meme shares / 1k | attacks / 1k | meme attacks / 1k | mutation rate |
|---|---|---|---|---|---|
| none | 4.770±0.153 (n=200) | 1.992±0.136 (n=200) | 4.991±0.140 (n=200) | 1.233±0.079 (n=200) | 0.050±0.000 (n=200) |
| placebo | 2.975±0.079 (n=200) | 0.000±0.000 (n=200) | 3.851±0.116 (n=200) | 0.000±0.000 (n=200) | 0.050±0.000 (n=200) |
| equal-cost | 4.484±0.133 (n=200) | 1.716±0.115 (n=200) | 5.073±0.137 (n=200) | 1.303±0.079 (n=200) | 0.050±0.000 (n=200) |
| placebo+equal-cost | 2.974±0.071 (n=200) | 0.000±0.000 (n=200) | 3.906±0.118 (n=200) | 0.000±0.000 (n=200) | 0.050±0.000 (n=200) |
| vertical-only | 3.695±0.085 (n=200) | 0.590±0.033 (n=200) | 6.054±0.127 (n=200) | 1.997±0.061 (n=200) | 0.050±0.000 (n=200) |
| equal-cost+vertical-only | 3.701±0.082 (n=200) | 0.531±0.030 (n=200) | 6.242±0.138 (n=200) | 2.171±0.059 (n=200) | 0.050±0.000 (n=200) |
| placebo+equal-cost+vertical-only | 3.279±0.086 (n=200) | 0.000±0.000 (n=200) | 4.202±0.132 (n=200) | 0.000±0.000 (n=200) | 0.050±0.000 (n=200) |

| ablation | starting kind | founders | censored founders | lifespan (steps) | offspring / founder | spreads / founder |
|---|---|---|---|---|---|---|
| none | coop | 7222 | 0 | 411.403±5.735 (n=200) | 1.647±0.036 (n=200) | 4.635±0.143 (n=200) |
| none | aggr | 7072 | 0 | 399.958±6.314 (n=200) | 1.587±0.035 (n=200) | 4.548±0.143 (n=200) |
| placebo | coop | 7222 | 0 | 402.241±5.813 (n=200) | 1.697±0.040 (n=200) | 4.729±0.131 (n=200) |
| placebo | aggr | 7072 | 0 | 397.385±5.650 (n=200) | 1.636±0.037 (n=200) | 4.779±0.138 (n=200) |
| equal-cost | coop | 7222 | 0 | 406.597±5.967 (n=200) | 1.625±0.038 (n=200) | 4.645±0.127 (n=200) |
| equal-cost | aggr | 7072 | 0 | 406.608±5.749 (n=200) | 1.646±0.038 (n=200) | 4.659±0.136 (n=200) |
| placebo+equal-cost | coop | 7222 | 0 | 408.310±6.167 (n=200) | 1.710±0.038 (n=200) | 4.753±0.143 (n=200) |
| placebo+equal-cost | aggr | 7072 | 0 | 401.581±6.148 (n=200) | 1.641±0.036 (n=200) | 4.752±0.128 (n=200) |
| vertical-only | coop | 7222 | 0 | 391.574±5.834 (n=200) | 1.609±0.038 (n=200) | 0.000±0.000 (n=200) |
| vertical-only | aggr | 7072 | 0 | 372.278±5.716 (n=200) | 1.432±0.039 (n=200) | 0.000±0.000 (n=200) |
| equal-cost+vertical-only | coop | 7222 | 0 | 381.565±5.923 (n=200) | 1.584±0.034 (n=200) | 0.000±0.000 (n=200) |
| equal-cost+vertical-only | aggr | 7072 | 0 | 381.374±5.546 (n=200) | 1.509±0.039 (n=200) | 0.000±0.000 (n=200) |
| placebo+equal-cost+vertical-only | coop | 7222 | 0 | 393.001±5.555 (n=200) | 1.603±0.038 (n=200) | 0.000±0.000 (n=200) |
| placebo+equal-cost+vertical-only | aggr | 7072 | 0 | 393.058±5.693 (n=200) | 1.599±0.036 (n=200) | 0.000±0.000 (n=200) |

| left | right | decided pairs | paired coop share difference (left − right) |
|---|---|---|---|
| none | placebo | 197 | 0.112±0.097 (n=197) |
| none | equal-cost | 195 | 0.159±0.086 (n=195) |
| none | placebo+equal-cost | 194 | 0.180±0.096 (n=194) |
| none | vertical-only | 186 | -0.022±0.092 (n=186) |
| none | equal-cost+vertical-only | 192 | 0.125±0.100 (n=192) |
| none | placebo+equal-cost+vertical-only | 191 | 0.126±0.093 (n=191) |
| placebo | equal-cost | 198 | 0.045±0.099 (n=198) |
| placebo | placebo+equal-cost | 197 | 0.066±0.099 (n=197) |
| placebo | vertical-only | 189 | -0.122±0.093 (n=189) |
| placebo | equal-cost+vertical-only | 195 | 0.010±0.098 (n=195) |
| placebo | placebo+equal-cost+vertical-only | 194 | -0.000±0.097 (n=194) |
| equal-cost | placebo+equal-cost | 195 | 0.015±0.097 (n=195) |
| equal-cost | vertical-only | 187 | -0.171±0.099 (n=187) |
| equal-cost | equal-cost+vertical-only | 193 | -0.021±0.102 (n=193) |
| equal-cost | placebo+equal-cost+vertical-only | 192 | -0.036±0.097 (n=192) |
| placebo+equal-cost | vertical-only | 186 | -0.204±0.092 (n=186) |
| placebo+equal-cost | equal-cost+vertical-only | 192 | -0.052±0.090 (n=192) |
| placebo+equal-cost | placebo+equal-cost+vertical-only | 191 | -0.073±0.095 (n=191) |
| vertical-only | equal-cost+vertical-only | 184 | 0.130±0.089 (n=184) |
| vertical-only | placebo+equal-cost+vertical-only | 184 | 0.136±0.094 (n=184) |
| equal-cost+vertical-only | placebo+equal-cost+vertical-only | 189 | -0.005±0.099 (n=189) |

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

cooperation-vs-selfish-mid: 200 seeds (1..=200), horizon 1000, survival threshold 0.05

| ablation | coop leads | aggr leads | tie | collapse | coop share (95% Wilson) | mean gap | mean alive |
|---|---|---|---|---|---|---|---|
| none | 112 | 83 | 5 | 0 | 0.574 [0.504, 0.642] | 0.122±0.084 (n=200) | 23.345±0.821 (n=200) |
| placebo | 109 | 86 | 5 | 0 | 0.559 [0.489, 0.627] | 0.114±0.089 (n=200) | 23.920±0.846 (n=200) |
| equal-cost | 112 | 82 | 6 | 0 | 0.577 [0.507, 0.645] | 0.037±0.089 (n=200) | 22.795±0.796 (n=200) |
| placebo+equal-cost | 110 | 86 | 4 | 0 | 0.561 [0.491, 0.629] | 0.065±0.090 (n=200) | 23.840±0.849 (n=200) |
| vertical-only | 109 | 78 | 13 | 0 | 0.583 [0.511, 0.651] | 0.029±0.025 (n=200) | 28.660±0.871 (n=200) |
| equal-cost+vertical-only | 94 | 91 | 15 | 0 | 0.508 [0.437, 0.579] | 0.011±0.026 (n=200) | 28.290±0.836 (n=200) |
| placebo+equal-cost+vertical-only | 96 | 89 | 15 | 0 | 0.519 [0.447, 0.590] | 0.008±0.026 (n=200) | 29.580±0.814 (n=200) |

| ablation | kind | >0 carriers | survived | fixed | first extinction (steps) | censored seeds | horiz | trans |
|---|---|---|---|---|---|---|---|---|
| none | coop | 187 | 187 | 19 | 743.462±103.442 (n=13) | 187 | 0.530±0.029 (n=187) | 0.451±0.001 (n=187) |
| none | aggr | 177 | 175 | 12 | 709.000±83.714 (n=23) | 177 | 0.595±0.035 (n=177) | 0.450±0.001 (n=177) |
| placebo | coop | 183 | 180 | 21 | 813.118±69.413 (n=17) | 183 | 0.516±0.034 (n=183) | 0.450±0.000 (n=183) |
| placebo | aggr | 171 | 166 | 13 | 714.966±71.777 (n=29) | 171 | 0.604±0.035 (n=171) | 0.450±0.001 (n=171) |
| equal-cost | coop | 177 | 173 | 17 | 712.130±87.164 (n=23) | 177 | 0.553±0.033 (n=177) | 0.450±0.001 (n=177) |
| equal-cost | aggr | 182 | 179 | 22 | 760.611±78.935 (n=18) | 182 | 0.558±0.034 (n=182) | 0.450±0.000 (n=182) |
| placebo+equal-cost | coop | 178 | 174 | 26 | 758.045±66.635 (n=22) | 178 | 0.557±0.033 (n=178) | 0.450±0.000 (n=178) |
| placebo+equal-cost | aggr | 174 | 174 | 19 | 761.615±70.565 (n=26) | 174 | 0.548±0.035 (n=174) | 0.450±0.000 (n=174) |
| vertical-only | coop | 194 | 174 | 0 | 817.167±25.707 (n=6) | 194 | 0.000±0.000 (n=194) | 0.450±0.000 (n=194) |
| vertical-only | aggr | 183 | 163 | 0 | 839.294±31.072 (n=17) | 183 | 0.000±0.000 (n=183) | 0.450±0.000 (n=183) |
| equal-cost+vertical-only | coop | 185 | 167 | 0 | 865.733±38.358 (n=15) | 185 | 0.000±0.000 (n=185) | 0.450±0.000 (n=185) |
| equal-cost+vertical-only | aggr | 183 | 158 | 0 | 810.941±53.691 (n=17) | 183 | 0.000±0.000 (n=183) | 0.450±0.001 (n=183) |
| placebo+equal-cost+vertical-only | coop | 190 | 168 | 0 | 838.800±27.595 (n=10) | 190 | 0.000±0.000 (n=190) | 0.450±0.000 (n=190) |
| placebo+equal-cost+vertical-only | aggr | 177 | 154 | 0 | 829.478±21.467 (n=23) | 177 | 0.000±0.000 (n=177) | 0.450±0.000 (n=177) |

| ablation | shares / 1k | meme shares / 1k | attacks / 1k | meme attacks / 1k | mutation rate |
|---|---|---|---|---|---|
| none | 2.894±0.083 (n=200) | 1.282±0.063 (n=200) | 3.033±0.101 (n=200) | 0.767±0.048 (n=200) | 0.050±0.000 (n=200) |
| placebo | 1.691±0.053 (n=200) | 0.000±0.000 (n=200) | 2.377±0.091 (n=200) | 0.000±0.000 (n=200) | 0.050±0.000 (n=200) |
| equal-cost | 2.789±0.082 (n=200) | 1.169±0.068 (n=200) | 3.124±0.099 (n=200) | 0.769±0.044 (n=200) | 0.050±0.000 (n=200) |
| placebo+equal-cost | 1.641±0.051 (n=200) | 0.000±0.000 (n=200) | 2.394±0.094 (n=200) | 0.000±0.000 (n=200) | 0.050±0.000 (n=200) |
| vertical-only | 2.058±0.061 (n=200) | 0.341±0.021 (n=200) | 3.658±0.103 (n=200) | 1.195±0.040 (n=200) | 0.050±0.000 (n=200) |
| equal-cost+vertical-only | 2.078±0.060 (n=200) | 0.338±0.023 (n=200) | 3.671±0.105 (n=200) | 1.245±0.041 (n=200) | 0.050±0.000 (n=199) |
| placebo+equal-cost+vertical-only | 1.761±0.060 (n=200) | 0.000±0.000 (n=200) | 2.431±0.095 (n=200) | 0.000±0.000 (n=200) | 0.050±0.000 (n=199) |

| ablation | starting kind | founders | censored founders | lifespan (steps) | offspring / founder | spreads / founder |
|---|---|---|---|---|---|---|
| none | coop | 7222 | 0 | 262.378±5.732 (n=200) | 0.472±0.021 (n=200) | 2.227±0.061 (n=200) |
| none | aggr | 7072 | 0 | 259.696±5.532 (n=200) | 0.470±0.022 (n=200) | 2.172±0.064 (n=200) |
| placebo | coop | 7222 | 0 | 272.007±5.600 (n=200) | 0.497±0.024 (n=200) | 2.295±0.060 (n=200) |
| placebo | aggr | 7072 | 0 | 257.985±5.565 (n=200) | 0.470±0.024 (n=200) | 2.158±0.067 (n=200) |
| equal-cost | coop | 7222 | 0 | 258.360±5.444 (n=200) | 0.449±0.021 (n=200) | 2.200±0.059 (n=200) |
| equal-cost | aggr | 7072 | 0 | 263.082±5.925 (n=200) | 0.482±0.024 (n=200) | 2.218±0.061 (n=200) |
| placebo+equal-cost | coop | 7222 | 0 | 265.398±5.792 (n=200) | 0.493±0.022 (n=200) | 2.243±0.067 (n=200) |
| placebo+equal-cost | aggr | 7072 | 0 | 266.775±5.521 (n=200) | 0.494±0.022 (n=200) | 2.243±0.067 (n=200) |
| vertical-only | coop | 7222 | 0 | 256.434±5.593 (n=200) | 0.461±0.023 (n=200) | 0.000±0.000 (n=200) |
| vertical-only | aggr | 7072 | 0 | 235.171±5.118 (n=200) | 0.397±0.019 (n=200) | 0.000±0.000 (n=200) |
| equal-cost+vertical-only | coop | 7222 | 0 | 246.825±5.172 (n=200) | 0.416±0.020 (n=200) | 0.000±0.000 (n=200) |
| equal-cost+vertical-only | aggr | 7072 | 0 | 247.379±5.215 (n=200) | 0.423±0.020 (n=200) | 0.000±0.000 (n=200) |
| placebo+equal-cost+vertical-only | coop | 7222 | 0 | 258.295±5.931 (n=200) | 0.448±0.023 (n=200) | 0.000±0.000 (n=200) |
| placebo+equal-cost+vertical-only | aggr | 7072 | 0 | 249.202±5.785 (n=200) | 0.418±0.023 (n=200) | 0.000±0.000 (n=200) |

| left | right | decided pairs | paired coop share difference (left − right) |
|---|---|---|---|
| none | placebo | 190 | 0.011±0.098 (n=190) |
| none | equal-cost | 189 | -0.000±0.102 (n=189) |
| none | placebo+equal-cost | 191 | 0.016±0.099 (n=191) |
| none | vertical-only | 182 | -0.000±0.104 (n=182) |
| none | equal-cost+vertical-only | 180 | 0.061±0.100 (n=180) |
| none | placebo+equal-cost+vertical-only | 180 | 0.056±0.100 (n=180) |
| placebo | equal-cost | 189 | -0.021±0.099 (n=189) |
| placebo | placebo+equal-cost | 191 | -0.000±0.094 (n=191) |
| placebo | vertical-only | 182 | -0.033±0.099 (n=182) |
| placebo | equal-cost+vertical-only | 182 | 0.038±0.099 (n=182) |
| placebo | placebo+equal-cost+vertical-only | 180 | 0.033±0.108 (n=180) |
| equal-cost | placebo+equal-cost | 190 | 0.021±0.098 (n=190) |
| equal-cost | vertical-only | 181 | 0.006±0.105 (n=181) |
| equal-cost | equal-cost+vertical-only | 180 | 0.078±0.104 (n=180) |
| equal-cost | placebo+equal-cost+vertical-only | 180 | 0.028±0.101 (n=180) |
| placebo+equal-cost | vertical-only | 183 | -0.005±0.102 (n=183) |
| placebo+equal-cost | equal-cost+vertical-only | 182 | 0.066±0.106 (n=182) |
| placebo+equal-cost | placebo+equal-cost+vertical-only | 182 | 0.027±0.105 (n=182) |
| vertical-only | equal-cost+vertical-only | 174 | 0.080±0.095 (n=174) |
| vertical-only | placebo+equal-cost+vertical-only | 173 | 0.058±0.104 (n=173) |
| equal-cost+vertical-only | placebo+equal-cost+vertical-only | 172 | -0.006±0.100 (n=172) |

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

cooperation-vs-selfish-high: 200 seeds (1..=200), horizon 1000, survival threshold 0.05

| ablation | coop leads | aggr leads | tie | collapse | coop share (95% Wilson) | mean gap | mean alive |
|---|---|---|---|---|---|---|---|
| none | 34 | 23 | 4 | 139 | 0.596 [0.467, 0.714] | 0.175±0.235 (n=61) | 0.485±0.127 (n=200) |
| placebo | 33 | 25 | 1 | 141 | 0.569 [0.441, 0.688] | 0.124±0.251 (n=59) | 0.475±0.119 (n=200) |
| equal-cost | 27 | 23 | 2 | 148 | 0.540 [0.404, 0.670] | 0.083±0.267 (n=52) | 0.425±0.119 (n=200) |
| placebo+equal-cost | 23 | 21 | 2 | 154 | 0.523 [0.379, 0.662] | 0.054±0.283 (n=46) | 0.365±0.119 (n=200) |
| vertical-only | 17 | 7 | 38 | 138 | 0.708 [0.508, 0.851] | 0.155±0.131 (n=62) | 0.450±0.108 (n=200) |
| equal-cost+vertical-only | 16 | 13 | 46 | 125 | 0.552 [0.375, 0.716] | 0.031±0.124 (n=75) | 0.665±0.159 (n=200) |
| placebo+equal-cost+vertical-only | 17 | 20 | 36 | 127 | 0.459 [0.310, 0.616] | -0.061±0.137 (n=73) | 0.585±0.131 (n=200) |

| ablation | kind | >0 carriers | survived | fixed | first extinction (steps) | censored seeds | horiz | trans |
|---|---|---|---|---|---|---|---|---|
| none | coop | 37 | 37 | 32 | 695.025±32.769 (n=163) | 37 | 0.323±0.140 (n=37) | 0.451±0.002 (n=37) |
| none | aggr | 26 | 26 | 22 | 625.167±38.579 (n=174) | 26 | 0.340±0.178 (n=26) | 0.450±0.000 (n=26) |
| placebo | coop | 34 | 34 | 32 | 682.548±33.124 (n=166) | 34 | 0.311±0.133 (n=34) | 0.450±0.000 (n=34) |
| placebo | aggr | 26 | 26 | 25 | 615.069±38.143 (n=174) | 26 | 0.279±0.156 (n=26) | 0.450±0.000 (n=26) |
| equal-cost | coop | 29 | 29 | 27 | 675.579±32.706 (n=171) | 29 | 0.198±0.140 (n=29) | 0.451±0.002 (n=29) |
| equal-cost | aggr | 25 | 25 | 22 | 638.817±37.554 (n=175) | 25 | 0.296±0.169 (n=25) | 0.450±0.001 (n=25) |
| placebo+equal-cost | coop | 26 | 26 | 23 | 641.684±36.889 (n=174) | 26 | 0.154±0.141 (n=26) | 0.450±0.000 (n=26) |
| placebo+equal-cost | aggr | 23 | 23 | 20 | 636.588±35.926 (n=177) | 23 | 0.221±0.146 (n=23) | 0.449±0.002 (n=23) |
| vertical-only | coop | 18 | 18 | 13 | 573.571±40.904 (n=182) | 18 | 0.000±0.000 (n=18) | 0.450±0.000 (n=18) |
| vertical-only | aggr | 8 | 8 | 4 | 487.333±42.193 (n=192) | 8 | 0.000±0.000 (n=8) | 0.450±0.000 (n=8) |
| equal-cost+vertical-only | coop | 17 | 17 | 11 | 498.634±40.708 (n=183) | 17 | 0.000±0.000 (n=17) | 0.450±0.000 (n=17) |
| equal-cost+vertical-only | aggr | 14 | 14 | 9 | 502.140±41.249 (n=186) | 14 | 0.000±0.000 (n=14) | 0.450±0.000 (n=14) |
| placebo+equal-cost+vertical-only | coop | 18 | 18 | 8 | 555.654±41.709 (n=182) | 18 | 0.000±0.000 (n=18) | 0.450±0.000 (n=18) |
| placebo+equal-cost+vertical-only | aggr | 21 | 21 | 14 | 566.827±41.293 (n=179) | 21 | 0.000±0.000 (n=21) | 0.450±0.000 (n=21) |

| ablation | shares / 1k | meme shares / 1k | attacks / 1k | meme attacks / 1k | mutation rate |
|---|---|---|---|---|---|
| none | 1.948±0.087 (n=200) | 0.868±0.054 (n=200) | 3.231±0.114 (n=200) | 0.719±0.042 (n=200) | 0.050±0.000 (n=59) |
| placebo | 1.167±0.063 (n=200) | 0.000±0.000 (n=200) | 2.604±0.107 (n=200) | 0.000±0.000 (n=200) | 0.050±0.000 (n=59) |
| equal-cost | 1.882±0.081 (n=200) | 0.816±0.053 (n=200) | 3.100±0.128 (n=200) | 0.779±0.049 (n=200) | 0.050±0.000 (n=52) |
| placebo+equal-cost | 1.185±0.062 (n=200) | 0.000±0.000 (n=200) | 2.455±0.112 (n=200) | 0.000±0.000 (n=200) | 0.050±0.000 (n=46) |
| vertical-only | 1.329±0.064 (n=200) | 0.207±0.022 (n=200) | 3.509±0.128 (n=200) | 1.135±0.060 (n=200) | 0.050±0.000 (n=25) |
| equal-cost+vertical-only | 1.304±0.066 (n=200) | 0.221±0.022 (n=200) | 3.335±0.123 (n=200) | 1.145±0.058 (n=200) | 0.050±0.000 (n=29) |
| placebo+equal-cost+vertical-only | 1.125±0.057 (n=200) | 0.000±0.000 (n=200) | 2.297±0.102 (n=200) | 0.000±0.000 (n=200) | 0.050±0.000 (n=38) |

| ablation | starting kind | founders | censored founders | lifespan (steps) | offspring / founder | spreads / founder |
|---|---|---|---|---|---|---|
| none | coop | 7222 | 0 | 102.008±2.607 (n=200) | 0.011±0.004 (n=200) | 1.212±0.031 (n=200) |
| none | aggr | 7072 | 0 | 99.732±2.710 (n=200) | 0.013±0.004 (n=200) | 1.107±0.029 (n=200) |
| placebo | coop | 7222 | 0 | 100.112±2.543 (n=200) | 0.009±0.003 (n=200) | 1.240±0.036 (n=200) |
| placebo | aggr | 7072 | 0 | 100.417±2.612 (n=200) | 0.009±0.003 (n=200) | 1.104±0.031 (n=200) |
| equal-cost | coop | 7222 | 0 | 99.130±2.681 (n=200) | 0.008±0.003 (n=200) | 1.170±0.033 (n=200) |
| equal-cost | aggr | 7072 | 0 | 99.603±2.788 (n=200) | 0.008±0.003 (n=200) | 1.144±0.032 (n=200) |
| placebo+equal-cost | coop | 7222 | 0 | 101.794±2.541 (n=200) | 0.008±0.003 (n=200) | 1.160±0.027 (n=200) |
| placebo+equal-cost | aggr | 7072 | 0 | 100.374±2.642 (n=200) | 0.008±0.003 (n=200) | 1.156±0.029 (n=200) |
| vertical-only | coop | 7222 | 0 | 100.928±2.782 (n=200) | 0.009±0.003 (n=200) | 0.000±0.000 (n=200) |
| vertical-only | aggr | 7072 | 0 | 91.442±2.125 (n=200) | 0.006±0.002 (n=200) | 0.000±0.000 (n=200) |
| equal-cost+vertical-only | coop | 7222 | 0 | 95.781±2.336 (n=200) | 0.008±0.003 (n=200) | 0.000±0.000 (n=200) |
| equal-cost+vertical-only | aggr | 7072 | 0 | 95.261±2.430 (n=200) | 0.010±0.003 (n=200) | 0.000±0.000 (n=200) |
| placebo+equal-cost+vertical-only | coop | 7222 | 0 | 99.403±2.436 (n=200) | 0.008±0.003 (n=200) | 0.000±0.000 (n=200) |
| placebo+equal-cost+vertical-only | aggr | 7072 | 0 | 100.894±2.517 (n=200) | 0.010±0.003 (n=200) | 0.000±0.000 (n=200) |

| left | right | decided pairs | paired coop share difference (left − right) |
|---|---|---|---|
| none | placebo | 20 | -0.150±0.294 (n=20) |
| none | equal-cost | 15 | 0.000±0.271 (n=15) |
| none | placebo+equal-cost | 13 | 0.154±0.435 (n=13) |
| none | vertical-only | 8 | 0.250±0.321 (n=8) |
| none | equal-cost+vertical-only | 11 | 0.182±0.239 (n=11) |
| none | placebo+equal-cost+vertical-only | 14 | 0.000±0.411 (n=14) |
| placebo | equal-cost | 15 | 0.200±0.342 (n=15) |
| placebo | placebo+equal-cost | 15 | -0.067±0.404 (n=15) |
| placebo | vertical-only | 10 | -0.100±0.352 (n=10) |
| placebo | equal-cost+vertical-only | 5 | 0.400±0.784 (n=5) |
| placebo | placebo+equal-cost+vertical-only | 10 | 0.500±0.327 (n=10) |
| equal-cost | placebo+equal-cost | 14 | 0.000±0.459 (n=14) |
| equal-cost | vertical-only | 8 | -0.125±0.578 (n=8) |
| equal-cost | equal-cost+vertical-only | 7 | 0.143±0.511 (n=7) |
| equal-cost | placebo+equal-cost+vertical-only | 10 | -0.100±0.196 (n=10) |
| placebo+equal-cost | vertical-only | 5 | -0.400±0.480 (n=5) |
| placebo+equal-cost | equal-cost+vertical-only | 11 | -0.182±0.239 (n=11) |
| placebo+equal-cost | placebo+equal-cost+vertical-only | 5 | -0.600±0.480 (n=5) |
| vertical-only | equal-cost+vertical-only | 5 | 0.000±0.620 (n=5) |
| vertical-only | placebo+equal-cost+vertical-only | 5 | 0.200±0.733 (n=5) |
| equal-cost+vertical-only | placebo+equal-cost+vertical-only | 5 | -0.400±0.784 (n=5) |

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

