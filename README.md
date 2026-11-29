# Meme Garden

<p align="center">
  <img src="docs/assets/meme-garden-demo.gif" alt="Meme Garden — live simulation" width="900" />
</p>

A controlled **memetic petri dish**. Little agents live on a grid. They eat, move, share food, attack each other, copy their neighbors, and reproduce. They also carry **ideas** — small symbolic memes — that spread between them, mutate as they spread, and shape how their carriers behave. The whole point is to watch ideas behave like life and ask whether one strategy beats another.

---

## Index

1. [The idea](#the-idea)
2. [Try it in a minute](#try-it-in-a-minute)
3. [What you can investigate](#what-you-can-investigate)
4. [The presets](#the-presets)
5. [Results: cooperative vs. aggressive memes](#the-question-we-want-to-answer-first)
6. [Results: memes that exploit their hosts](#do-memes-evolve-to-exploit-their-hosts)
7. [Experiments to run next](#experiments-to-run-next)
8. [Reading the screen](#reading-the-screen)
9. [What's in the box](#whats-in-the-box), [Quick start](#quick-start), [Architecture](#architecture), [Config reference](#config-reference), [Quick recipes](#quick-recipes)
10. [Tech spec](#tech-spec): the engineering deep-dive

---

## The idea

Pretend culture is biology. An "idea" is not flavor text — it's an **object** in the simulation, a tiny rule like *"when next to a hungry friend, share food."* That rule sits in an agent's inventory the way a gene sits in a cell. When the agent interacts with a neighbor, the rule can copy itself over to the neighbor with some probability. Sometimes it copies with a small change — a mutation. Sometimes two rules in the same agent combine into a new one. Over hundreds of ticks, the simulator gives you a frame-by-frame view of which rules spread, which die out, and which mutate into something unrecognizable.

The interesting part is that the rules **affect the host's behavior**. Carrying *"share with allies"* makes you more likely to give energy away. Carrying *"attack low-energy outsiders"* makes you more likely to predate on weaker strangers. Conflicting rules can't quietly coexist in the same agent — when a contradictory new meme arrives, the carrier either rejects it, gets converted, or fuses the two into a hybrid child. So the world is a tug-of-war: cooperators bleed energy by sharing, predators pay attack costs and risk retaliation, and the question of which kind of agent is fittest is *not* settled in advance — the simulator settles it for us, deterministically, given a seed.

We deliberately avoided giving agents natural language or LLM-generated thoughts. Memes are bounded symbolic structures — finite enums plus a few numbers — so the simulation is fast, debuggable, and reproducible to the byte. That matters: if you want to take conclusions out of this, you need to be able to re-run an experiment and get the same answer.

---

## Try it in a minute

In a browser (the simulation runs on your machine, in the page):

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.21.14 --locked
scripts/web.sh          # open http://127.0.0.1:8765
```

In a terminal:

```sh
cargo run --release -p meme-garden-cli -- run --preset cooperation-vs-selfish-low --seed 3
```

Press `?` for an explanation of what you are looking at, `tab` or click to follow one agent, and `space` to pause. [Reading the screen](#reading-the-screen) explains every panel.

---

## What you can investigate

Meme Garden is a laboratory for one family of questions: **when an idea changes how its carrier behaves, what decides whether that idea spreads?** An idea can win because it helps its host survive and have children, because it jumps between neighbors well, because it is cheap to carry, or by luck. The simulator lets you separate those causes.

You have three kinds of tools.

**Levers you can turn.** Every one is a config key, and `meme-garden sweep --set section.key=value` changes it for a whole experiment.

| Lever | Keys | What it changes |
|---|---|---|
| Scarcity | `scarcity.level`, `food.*` | How hard it is to stay alive |
| Who starts with which idea | `[[memes.seed]]` | Which memes compete, and how common each is at the start |
| How ideas travel | `transmission.base_rate`, `social_copying_bias_*`, `prestige_boost` | How easily neighbors copy each other |
| Strain competition | `transmission.superinfection` | Whether a new variant of a meme can replace an old one in the same head |
| How ideas change | `mutation.*` | How often and how much memes mutate, including their contagiousness and mutation rate |
| What ideas cost | `cognition.contagion_cost`, starter `cognitive_cost` | How much energy carrying a meme drains |
| The payoff of each behavior | `sharing.*`, `attack.*` | Whether sharing creates value, and how risky attacking is |
| Space | `world.width`, `world.height`, `agents.count` | How crowded the world is, which controls who meets whom |

**Controls that remove one cause at a time.** `sweep` runs the same experiment under ablations. `placebo` keeps memes spreading but strips their behavior, `equal-cost` gives every meme the same upkeep, and `vertical-only` lets memes pass only from parent to child. The difference between two columns is the effect of the cause you removed. `placebo+equal-cost` is the null model, where the label alone should decide nothing.

**Measurements.** Every run records each meme's acquisition channel (caught from a neighbor or inherited from a parent), its contagiousness over time, hybrids, and every share, attack, birth, death, and mutation. `sweep` turns many seeds into win-rates with 95% intervals. `analyze` summarizes one run. `events.jsonl` holds everything for your own analysis.

One rule matters more than the rest. **A single run is one draw.** Use the TUI to understand what happens and `sweep` over many seeds to claim why.

---

## The presets

A preset is a ready-made experiment in `configs/presets/`. `meme-garden list-presets` lists them, and `--preset <name>` runs one in any command.

| Preset | The question it asks | What differs from the others | Horizon |
|---|---|---|---|
| `cooperation-vs-selfish-low` | Can a cooperative meme beat an aggressive one when food is plentiful? | Food at 100% | 1000 ticks |
| `cooperation-vs-selfish-mid` | Same question, food halved | Food at 50% | 1000 ticks |
| `cooperation-vs-selfish-high` | Same question, near famine | Food at 20% | 1000 ticks |
| `parasitic-memes` | Do memes evolve to spread at their hosts' expense? | Strains compete (`superinfection = 0.5`), contagiousness mutates faster (`rate_scale = 6`, `transmissibility_jitter_max = 0.10`) | 4000 ticks |
| `configs/default.toml` | Does one cooperative meme spread on its own? | Only `share_with_allies` is seeded, on 10% of agents; food is scarcer than `low` | 1000 ticks |

**The three `cooperation-vs-selfish` presets** are identical except for one line, `scarcity.level`. Each seeds 30% of agents with *"when an ally is next to it, share energy with an ally"* and 30% with *"when a stranger is next to it, attack a stranger"*. The other 40% start empty. Sharing is positive-sum (the recipient gets 1.5 times what the donor gives), and a victim hits back half the time. Watch the chart and the "most common memes" panel. To measure, run `meme-garden sweep --preset cooperation-vs-selfish-low --seeds 200` and compare `equal-cost` with `placebo+equal-cost`.

**`parasitic-memes`** starts like `low` but lets a new variant of a meme displace the one an agent already carries (so more contagious variants get more chances to take over), and makes contagiousness mutate fast enough to evolve within a run. Each meme drains its carrier by `contagion_cost × transmissibility` per tick. Watch the "contagious" number in the memes panel climb over a few thousand ticks (press `+` to speed up). To measure, run `scripts/parasite-sweep.sh`, which compares contagion costs with and without horizontal channels.

**`default.toml`** is the plain baseline that `run` and `headless` use without `--preset`. Use it to see whether a single meme invades a population, or as a starting point for your own config.

---

## The question we want to answer first

> **Can a cooperative meme survive against a selfish meme under different levels of scarcity, mutation, and social copying?**

Three presets, `cooperation-vs-selfish-low`, `-mid`, and `-high`, run the same experiment with food at 100%, 50%, and 20%. A single seed is drift at these population sizes, so every number below is a win-rate over 200 seeds (1 to 200, horizon 1000) from `meme-garden sweep`. A win means that side's prevalence leads among the survivors at the horizon. Ties and collapses are counted separately and left out of the share.

Each column removes one or more causal paths:

- `none` is the full model.
- `placebo` keeps memes spreading but strips their behavior (strength 0).
- `equal-cost` gives both starters the same cognitive cost. The shipped starters differ: cooperative 0.02, aggressive 0.03 energy per tick.
- `null` is `placebo+equal-cost`. The label alone must not predict the winner, so it should sit near 0.50.
- `vertical` turns off transmission and imitation, so memes move only from parent to child. The last two columns combine it with `equal-cost` and with `null`.

Cooperative share of decided seeds, with the 95% Wilson interval:

| Scarcity | none | placebo | equal-cost | null | vertical + equal-cost | vertical + null |
|---|---|---|---|---|---|---|
| low | 0.58 [0.51, 0.65] | 0.60 [0.53, 0.67] | 0.58 [0.51, 0.65] | 0.49 [0.42, 0.56] | 0.59 [0.52, 0.65] | 0.49 [0.42, 0.56] |
| mid | 0.60 [0.53, 0.67] | 0.57 [0.50, 0.64] | 0.50 [0.43, 0.57] | 0.47 [0.41, 0.54] | 0.56 [0.49, 0.63] | 0.59 [0.52, 0.66] |
| high | 0.65 [0.50, 0.78] | 0.60 [0.45, 0.72] | 0.53 [0.37, 0.68] | 0.37 [0.25, 0.51] | 0.61 [0.44, 0.76] | 0.44 [0.27, 0.63] |

The full tables, with ties, collapses, prevalence gaps, acquisition channels, and a key to every column, are in [`docs/results/sweep-matrix.md`](docs/results/sweep-matrix.md). `scripts/sweep-matrix.sh` regenerates them.

What the controls say:

- **Cooperative behavior shows no effect we can tell apart from noise.** With equal costs, cooperation sits 9 points over the null model in `low` and 3 in `mid`, with overlapping intervals. A build that only drew random numbers in a different order gave +6 and −6 (`docs/results/sweep-matrix.md` at commit `8706fbd`). A small edge may exist, but 200 seeds can't establish it.
- **The cooperative edge in the presets is price.** Memes that do nothing still favor cooperation (0.60 in `low`) because the cooperative starter costs 0.02 energy per tick and the aggressive one 0.03. Equalizing costs removes up to 10 points.
- **Horizontal copying doesn't change that picture.** With inheritance only and equal costs, the shares stay in the same range (0.59 and 0.56).
- **Under high scarcity, the question stops being about memes.** 123 to 160 of 200 populations die out under every ablation, and the survivors are one or two agents, so those shares are noise.

An earlier version of this README reported 11/16, 8/16, and 1/16 from 16 seeds. Those counts were drift, counted ties as aggressive wins, came from a model where a meme's target was never read, and carried a hidden bias. Conflict resolution weighted replacement by `strength`, which favored the cooperative starter (0.7) over the aggressive one (0.6) whatever the memes did. Reject and replace now split evenly. [`docs/trail/memetic-novelty.tsv`](docs/trail/memetic-novelty.tsv) records how each claim was retested.

## Do memes evolve to exploit their hosts?

The design doc calls one category the most interesting: a meme that hurts its host but spreads well. The `parasitic-memes` preset makes that category reachable. Transmissibility mutates, `cognition.contagion_cost` charges the host for it, and `transmission.superinfection` lets a different strain of a carried kind displace the resident one, so a more contagious strain gets more chances to take over. `scripts/parasite-sweep.sh` sweeps the contagion cost over 100 seeds at horizon 8000:

| Contagion cost | Transmissibility, all channels (starts at 0.45) | Mean alive, all channels | Mean alive, vertical only | Ties, vertical only (both memes usually extinct) |
|---|---|---|---|---|
| 0.00 | 0.74 ± 0.03 | 88 | 121 | 79 |
| 0.01 | 0.71 ± 0.03 | 77 | 122 | 86 |
| 0.02 | 0.68 ± 0.03 | 72 | 122 | 92 |
| 0.05 | 0.61 ± 0.03 | 58 | 121 | 99 |
| 0.20 | 0.48 ± 0.03 | 11 (36 of 100 collapsed) | 121 | 100 |

Transmissibility is the mean over cooperative and aggressive memes, which agree within their intervals. With inheritance only it stays at 0.43 to 0.47 in the few seeds where memes survive (21, 14, 8, and 1 seeds as the cost rises, none at 0.20).

- **Memes evolve to be more contagious even when their hosts pay for it.** An earlier 4000-tick run showed this only at zero cost; over 8000 ticks it holds up to a cost of 0.05. Transmissibility climbs from 0.45 to 0.74 when contagion is free and still reaches 0.61 at a cost of 0.05 per unit. At cost 0 the vertical-only runs act as a drift control: transmissibility can't help a meme spread there, and it doesn't move. Mutation is rarer in those runs, since copies happen only at birth.
- **The hosts pay.** As the cost rises, the population falls from 88 to 58, while populations without horizontal channels stay at about 121 because their costly memes die out. At a cost of 0.20 contagiousness stops evolving, but the memes still persist by contagion and 36 of 100 populations collapse.
- **That is the selfish-meme pattern.** A replicator gets better at spreading at its carriers' expense, and survives only because it spreads. Part of the population loss is the direct drain of carrying memes, and that drain grows as transmissibility evolves upward.
- **Caveats.** The preset sets `mutation.rate_scale = 6` so enough copies mutate in 8000 ticks, and `superinfection = 0.5` so strains compete. Without superinfection, transmissibility barely moves (see the decision trail).

Full tables are in [`docs/results/parasite-sweep.md`](docs/results/parasite-sweep.md).

The full per-tick event stream for any run is in `runs/<id>/events.jsonl` for anyone who wants to ask the data different questions.

---

## Experiments to run next

None of these have been measured yet. Each one names the question, how to set it up today, and what would tell you the answer. Most need only config changes; the last column says when a small code change comes first.

| Question | Setup | What to look at | Code needed |
|---|---|---|---|
| **Invasion.** Can a rare cooperative meme take over an aggressive population, and the other way around? | Seed `share_with_allies` at 0.02 and `attack_low_energy_outsiders` at 0.5, then swap | Win-rate and final prevalence of the rare side in `sweep` | No |
| **How much copying cooperation tolerates.** At what transmission rate does cooperation's edge vanish? | `sweep --set transmission.base_rate=X` for X from 0.1 to 0.9, with `equal-cost` | Cooperative share against X; does it fall as copying gets easier? | No |
| **Crowding.** Does a denser world help clusters of cooperators? | `--set world.width=30 --set world.height=15` against `120` and `60` | Win-rate and the prevalence gap | No |
| **Mind space.** What happens when an agent can hold only one idea? | `--set cognition.inventory_cap=1` | Conflicts, forgotten memes, and who wins | No |
| **Mutation rate evolution.** Do memes evolve to copy themselves faithfully, or to mutate more? | `parasitic-memes` with `--set mutation.rate_jitter_max=0.01` | The `mutation rate` column in `sweep` over 8000 ticks | No |
| **Prestige.** Does copying successful agents favor cooperation? | Add `copy_high_energy` to the seeds and raise `transmission.prestige_boost` | Win-rate and how many carriers caught their meme from a neighbor | No |
| **Punishment.** Does `punish_non_sharers` (*"when it sees a well-fed agent, attack a stranger"*) protect cooperators? | Seed `punish_non_sharers` next to the cooperative and aggressive memes | Cooperative share against the same run without the punisher | Partly. `sweep` only scores cooperative against aggressive; scoring other kinds needs a `--compare` option |
| **Pointless memes that take over.** In 5 of 6 seeds of `cooperation-vs-selfish-low` checked at tick 1000, the most common meme was a mutant with no cooperative or aggressive effect, such as *"when a stranger is next to it, trust a stranger less"* or *"move toward an ally"*, carried by 93% to 100% of agents. Why do memes with no clear payoff sweep the population? One guess is that only cooperative and aggressive memes conflict, so every agent can accept any other kind | Run with `--set mutation.rate_scale=0` to confirm they come from mutation; then add a conflict between more kinds in `meme::conflicts` | How often a non-starter meme passes 90% prevalence; `sweep` would need to report it | Yes, a new `sweep` column, and possibly new conflict rules |
| **Cultural immunity.** Does *"ignore memes from strangers"* spread because it shields its carriers' other memes? It shows up as a mutant (93% of agents in seed 4 at tick 1000) | Needs a starter for that meme, seeded at 5% | Its prevalence, and whether other memes stop spreading | Yes, a new starter in `starters.rs` |
| **Kin versus culture.** Does sharing with family beat sharing with people who think like you? | Needs a `share_with_kin` starter (target `Kin`), seeded against `share_with_allies` | Win-rate between the two | Yes, a new starter, plus `--compare` in `sweep` |

When one of these produces a result, it deserves its own preset with a one-line description, an entry in the table above, and a regeneration script in `scripts/`, as `parasitic-memes` has.

---

## What's in the box

The simulator runs the full life-cycle described above and writes everything to disk:

- A grid world where agents move, eat, share, attack, imitate, transmit, reproduce, and die. Death has three causes: starvation, aging, combat.
- Bounded **symbolic memes** with a trigger, a target, an effect, a strength, and a few probabilities. Every field changes behavior: the trigger decides when a meme acts, the target decides on whom, and the effect decides what it does. Six starters ship in the box: share with allies, avoid strangers, copy high-energy agents, attack low-energy outsiders, punish non-sharers, prefer agents with the same meme.
- **Genes and memes kept apart.** Traits (Generous, Aggressive, and so on) are inherited only from parents. Memes travel by transmission, imitation, or inheritance, and every meme records which channel brought it.
- **Mutation and recombination** with full lineage tracking. Every copy can mutate, transmissibility included, and every meme alive at any tick traces back through its ancestors to a founding starter.
- **A `sweep` command** that runs seed ensembles under ablations and prints win-rates with 95% intervals.
- **A live terminal UI** that explains itself: a legend, labeled population numbers, a narrated event feed, the most common memes in plain words, and an inspector that shows what any agent carries and why it acts. The GIF up top predates this layout; see [Reading the screen](#reading-the-screen).
- **A headless mode** that produces byte-identical output to the TUI for the same seed.
- **A self-describing run artifact**: every run writes its resolved config, a JSON-Lines event stream, and a flat CSV summary, all under `runs/<timestamp>-<name>/`.

The whole thing has **82 tests**, runs **1000 ticks in under a second** in release mode, and is **bit-identical** across reruns with the same seed. The constitution that keeps it that way lives at [`.specify/memory/constitution.md`](.specify/memory/constitution.md).

---

## Quick start

```sh
# The milestone, one command:
cargo run --release -p meme-garden-cli -- headless \
  --preset cooperation-vs-selfish-low --seed 42

# The same world, but you can watch:
cargo run -p meme-garden-cli -- run \
  --preset cooperation-vs-selfish-mid --seed 42

# See what's in the box:
cargo run -p meme-garden-cli -- list-presets

# Talk to a finished run:
cargo run -p meme-garden-cli -- analyze runs/<some-run>/

# Ask the question properly: 100 seeds, every ablation, 95% intervals:
cargo run --release -p meme-garden-cli -- sweep \
  --preset cooperation-vs-selfish-low --seeds 100

# Override any config key for a sweep:
cargo run --release -p meme-garden-cli -- sweep \
  --preset parasitic-memes --set cognition.contagion_cost=0.2
```

The browser version is in [Try it in a minute](#try-it-in-a-minute).

## Reading the screen

`meme-garden run` opens the live view. `meme-garden snapshot` prints the same screen as text after N ticks, which works without an interactive terminal. This is seed 3 of the low-scarcity preset after 300 ticks, with agent #125 picked:

<details>
<summary>Text snapshot (<code>meme-garden snapshot --preset cooperation-vs-selfish-low --seed 3 --ticks 300 --agent 125 --width 128</code>)</summary>

```text
┌ world · tick 299 · 10 ticks/s ─────────────────────────────┐┌ population ────────────────────────────────────────────────────┐
│  ···  ·              ·     A C       ·     A               ││agents  97 alive  (+0 born, -1 died this tick)                  │
│·                              A        A A               A ││energy  29.1 avg of 60 max   food 188 cells                     │
│· ·       C   · C                  · ··           ··  A     ││memes   154 carried (1.6 per agent)                             │
│   ·· ·  ·  ·                · ·          · A A   ·         ││tick    1 shares · 3 attacks · 0 spread · 1 copied · 0 mutated  │
│A·    ·   · ·     C   C      · · · ·  · ·  ·     ·C         ││                                                                │
│      ·               C C  ··A                    A         │└────────────────────────────────────────────────────────────────┘
│ ·     ·        C  C       C·· ·           · C  · · · ·     │┌ % of agents carrying each meme · last 300 ticks ───────────────┐
│              ·        C    ··          ·       ··          ││100%│┌───────────────┐                                          │
│·   A  A · ·            CC    ··        ··  ·               ││    ││cooperative 62%│                                          │
│ ·   A           C ·         ·      ·   C         · CC      ││    ││aggressive 38% │    ⡀               ⢀⡤⠤⣤⣤⣀⣀⣀⡠⠤⠶⠖⠦⠖⠶⢤⣀⣀⣀⡀  │
│·                          ·       A·                       ││    ││hybrid 44%⡤⡄⢀⡀⣀│⠤⠤⠒⠊⠈⠓⠊⠉⠉⠉⠉⠙⠑⠉⠉⠉⠉⠉⠉⠉⠁                  ⠉⠉⠉│
│· ·             ··     ·           ·             ·     ·    ││50% │└───────────────┘⠖⠒⠤⢄⢀⣀⣠⠴⠒⠒⠒⠒⠒⠒⢤⠤⣤⡤⡤⠤⠤⠤⠤⣤⠤⢤⡤⠤⢄⣀⠤⠦⠤⠤⠤⠤⠤⠤⠖⠒⠖⠒│
│·        ·    · ·      ·     ·   ·   ·  C      · ·          ││    │⠁⠁           ⣀⣀⠤⠤⠖⠒⠲⠋⠉⠁             ⠈⠉⠓⠒⠚⠚⠋⠉⠉⠑⠒⠶⠦⠖⠦⠶⠚⠉⠉⠉⠁  │
│··                     ·        C     ·            ·        ││    │     ⣀⣀⣀⣀⡤⡤⠤⠎⠁                                             │
│ C     ·    · C   C   ·  ··              C                  ││0%  │⡠⠔⠒⠒⠋⠁                                                     │
│   AC   C·    C      ·  ·   C       A A C              ·   C│└────────────────────────────────────────────────────────────────┘
│           C  C ·      ·       A                ·     ·     │┌ agent #125 · esc to unpick ────────────────────────────────────┐
│                                 C                 C  ·     ││energy █████░░░░░ 30.8/60   age 248/800                         │
│C    ·                    ··            ·   · ·     C       ││genes  conformist   last tick moved north                       │
│·  A  A  A     CC     ·      C         A                  C ││nearby 5 agents · 5 allies · 1 kin · trusts 0                   │
│    ·             C              A       ··A    ·  ·  C   · ││memes (2) · ACTIVE = would vote for its action given what it    │
│          · ·    ·                     ·  A          C      ││sees now                                                        │
│       ·       C·         ·      ·   ·  ··       ··         ││M When a stranger is next to it, trust a stranger less. idle    │
│   A        ·            · ·  ··  ·    ·     ·        C     ││  strength 0.60 · contagious 0.45 · mutates 5% · copied from a  │
│ C·                     ·      · A    ·    A    A    CC  ·C ││neighbor                                                        │
│·   ·    ·        ·C     ·  ·                            ·  ││A When an ally is next to it, attack a stranger. idle           │
│        ·            C      ·  ·       AA        · ·  C   · ││  strength 0.60 · contagious 0.45 · mutates 5% · caught from a  │
│ ··        ·    ·      C·       ·A              A   ·     ··││neighbor                                                        │
│···  ·                     C                    · ·    A   ·││                                                                │
│·  ·  ·            C  ·    C         ·     ·             C  ││                                                                │
└────────────────────────────────────────────────────────────┘│                                                                │
┌ each letter is an agent's main meme ───────────────────────┐│                                                                │
│C cooperative A aggressive D defensive I imitative P        ││                                                                │
│punitive F conformist M mutant o no meme · food             ││                                                                │
└────────────────────────────────────────────────────────────┘│                                                                │
┌────────────────────────────────────────────────────────────┐└────────────────────────────────────────────────────────────────┘
│space pause  +/- speed  tab/arrows pick agent  esc unpick  m│┌ what #125 has been through ────────────────────────────────────┐
│memes/agent  ? help                                         ││  291 #119 passed an aggressive meme to #125                    │
└────────────────────────────────────────────────────────────┘│  291 #125 replaced one of its memes with an aggressive meme    │
┌ one tick ──────────────────────────────────────────────────┐│  283 #125 copied a cooperative meme from #65                   │
│look around → genes and memes propose actions → act → memes ││  283 #125 replaced one of its memes with a cooperative meme    │
│spread → couples breed → the old and starving die → food    ││  259 #125 passed a mutant meme to #35                          │
│regrows                                                     ││  218 #125 copied an aggressive meme from #28                   │
│                                                            ││  218 #125 replaced one of its memes with an aggressive meme    │
└────────────────────────────────────────────────────────────┘└────────────────────────────────────────────────────────────────┘
```

</details>

What each part tells you:

- **World.** Every letter is an agent, showing its main meme: `C` cooperative, `A` aggressive, `D` defensive, `I` imitative, `P` punitive, `F` conformist, `M` mutant (a meme whose effect has no clear side). `o` is an agent with no memes and `·` is food. The highlighted cell is the cursor.
- **Population.** How many agents are alive, how many were born or died this tick, average energy, food, memes per agent, and this tick's shares, attacks, spreads, copies, and mutations.
- **Chart.** The share of living agents that carry a cooperative or an aggressive meme, plus hybrids (memes descended from two fused parents), over the last 512 ticks.
- **Most common memes.** The most common memes alive (as many as fit), grouped by rule and written as a sentence, with its carriers, its contagiousness, and how many carriers caught it from a neighbor rather than inheriting it.
- **Agent inspector.** Press `tab`, or move the cursor onto an agent with the arrows. You see its energy, age, genes, what it did last tick, who is around it, and each meme with its numbers, how it arrived, and whether it is **ACTIVE**, meaning its trigger and target are present so it votes for its action right now.
- **Feed.** The latest events as sentences. With an agent picked, it shows only that agent's story.

Keys: `space` pause or run, `s` step while paused, `+` and `-` change speed, `tab` and `shift+tab` cycle agents, arrows move the cursor, `esc` unpicks, `m` switches between the memes panel and the inspector, `?` explains how the simulation works, `q` quits.

---

## Architecture

The project is four Rust crates. **Core is pure**: no terminal, no network, no filesystem writes, and it compiles to WebAssembly. **UI** holds the screen (state, input, ratatui drawing) without any terminal or clock. The **CLI** drives that screen with crossterm, owns file I/O, and runs headless jobs. **Web** drives the same screen in a browser with ratzilla.

```mermaid
flowchart LR
    Cfg["configs/*.toml"]:::input
    CLI["meme-garden-cli<br/><b>I/O + UI</b>"]:::impure
    Core["meme-garden-core<br/><b>pure simulation</b>"]:::pure
    Runs["runs/&lt;id&gt;/<br/>events · summary · config"]:::output
    Term["Terminal UI<br/>(ratatui)"]:::output

    Cfg --> CLI
    CLI -->|"config + seed"| Core
    Core -->|"Metrics + Events"| CLI
    CLI --> Runs
    CLI --> Term

    classDef pure fill:#2563eb,stroke:#1e3a8a,color:#fff,stroke-width:2px;
    classDef impure fill:#ea580c,stroke:#9a3412,color:#fff,stroke-width:2px;
    classDef input fill:#0891b2,stroke:#155e75,color:#fff,stroke-width:2px;
    classDef output fill:#475569,stroke:#1e293b,color:#fff,stroke-width:2px;
```

AI providers (`MemeNamer`, `ExperimentDesigner`, `RunAnalyst`) plug in behind traits in `core::ai` with a `NoopProvider` default. They're called only from CLI commands — never from the per-tick loop.

One tick of the simulation is a fixed sequence of phases. Reordering them is a breaking change — the determinism gate fires immediately:

```mermaid
flowchart TB
    P1["1 · Perception<br/>look around"]:::life
    P2["2 · Policy<br/>traits + memes → Action"]:::life
    P3["3 · Action<br/>move · eat · share · attack"]:::life
    P4["4 · Transmission<br/>spread · maybe mutate"]:::evo
    P5["5 · Reproduction<br/>inherit · recombine"]:::evo
    P6["6 · Death<br/>metabolism + aging"]:::life
    P7["7 · World<br/>food regrowth"]:::life
    P8["8 · Metrics<br/>emit Tick + Events"]:::out
    P1 --> P2 --> P3 --> P4 --> P5 --> P6 --> P7 --> P8
    P8 -->|"tick += 1"| P1

    classDef life fill:#3b82f6,stroke:#1e3a8a,color:#fff,stroke-width:2px;
    classDef evo fill:#7c3aed,stroke:#4c1d95,color:#fff,stroke-width:2px;
    classDef out fill:#059669,stroke:#064e3b,color:#fff,stroke-width:2px;
```

Blue phases are the biological life-cycle. Purple phases are where memes evolve — spread, mutate, recombine. Green is the metrics gate, where one tick's outcome leaves the simulator.

And the data inside the simulator — what an Agent and a Meme actually look like — is bounded and small:

```mermaid
flowchart LR
    Agent["<b>Agent</b><br/>position · energy · age<br/>traits · memory · trust<br/>—<br/>inventory: [Meme]"]:::core
    Meme["<b>Meme</b><br/>kind (cooperative / aggressive / …)<br/>trigger · target · effect<br/>strength · transmissibility<br/>mutation_rate · cognitive_cost"]:::core
    Lineage["<b>LineageGraph</b><br/>append-only nodes<br/>every Meme traces back<br/>to a founding starter"]:::evo

    Agent -->|"carries 0..N"| Meme
    Meme -->|"lineage_id ↦ node"| Lineage

    classDef core fill:#2563eb,stroke:#1e3a8a,color:#fff,stroke-width:2px;
    classDef evo fill:#7c3aed,stroke:#4c1d95,color:#fff,stroke-width:2px;
```

That's the whole mental model. Memes are inventory items. Inventory items bias behavior. Behavior changes who's adjacent to whom next tick, which changes who transmits what, which changes which memes survive.

---

## Config reference

Every run is a TOML file. Below is every section, every knob, and what turning it does.

### `[world]` — the grid

| Param | Meaning |
|---|---|
| `width` | Grid columns. |
| `height` | Grid rows. Agents can stack on the same cell. |

Bigger grid → agents spread out, transmission slows. Smaller grid → forced contact, faster spread, more fights.

### `[agents]` — population & life-cycle

| Param | Meaning |
|---|---|
| `count` | Initial agent population. |
| `starting_energy` | Energy each agent spawns with. Also the baseline for the `Hungry` trigger (`< 0.5 ×`) and the `LowEnergyAgent` target. |
| `metabolism` | Energy lost per tick by every living agent, before action costs. |
| `max_energy` | Hard cap. The `HighEnergyAgent` threshold is `0.75 ×` this. |
| `max_age` | Ticks before death by aging. |
| `initial_traits_dist` | Probabilities summing to 1.0: `[Generous, Cautious, Aggressive, Conformist]`. Traits bias per-tick action weights. |
| `trait_mutation_rate` | Per-trait chance at reproduction that an inherited trait re-rolls. |

### `[food]` — the resource

| Param | Meaning |
|---|---|
| `initial_density` | Fraction of cells seeded with food at tick 0. |
| `regrowth_rate` | Per-empty-cell, per-tick chance of food growing. |
| `energy_per_food` | Energy gained when eating one food unit. |

### `[scarcity]` — convenience knob

| Param | Meaning |
|---|---|
| `level` | One of `low` (1.0× food), `mid` (0.5×), `high` (0.2×), `custom` (leave food values untouched). Multiplied into `food.initial_density` and `food.regrowth_rate` at load time. |

This is why the three milestone presets are byte-identical except for this one line.

### `[cognition]` — bounded inventory

| Param | Meaning |
|---|---|
| `inventory_cap` | Max memes per agent. On overflow the **oldest** meme is dropped FIFO and a `MemeForgotten` event fires. |
| `contagion_cost` | Energy each carried meme drains per tick per unit of `transmissibility`, on top of its `cognitive_cost`. Makes contagiousness costly to the host. Default `0`. |

### `[transmission]` — how memes spread

| Param | Meaning |
|---|---|
| `base_rate` | Multiplied into every transmission roll. `0` disables transmission entirely. |
| `social_copying_bias_mean` | Mean of the per-agent "how willing am I to adopt new ideas" trait, sampled at birth. |
| `social_copying_bias_std` | Spread of that per-agent draw. |
| `prestige_boost` | Additive bonus when the transmitter is in the top-quartile of energy. |
| `superinfection` | Chance that a different strain of a kind the recipient already carries displaces the resident meme. At `0` a carrier is immune to every strain of its kinds. Default `0`. |

The roll for "does B adopt meme M from A this tick" is `base_rate × meme.transmissibility × B.social_copying_bias`, plus `prestige_boost` if A is high-energy. A's `TransmitMeme` stance multiplies it by `1 + strength` when A's target selector picks B, and B's `RefuseInteraction` stance multiplies it by `1 − strength` when B's selector picks A. The result is clamped to `[0, 1]`. The same roll gates imitation, so `base_rate = 0` closes every horizontal channel.

### `[mutation]` — how memes change

| Param | Meaning |
|---|---|
| `strength_jitter_max` | Max ± delta on `strength` on a mutation event. Clamped to `[0, 1]`. |
| `enum_swap_probability` | Probability a mutation event swaps one of `trigger`, `target`, or `effect` to a different variant. |
| `transmissibility_jitter_max` | Max ± delta on `transmissibility` when a mutation picks that field. Default `0`. |
| `rate_scale` | Multiplies every meme's per-copy `mutation_rate`. Default `1`. |
| `rate_jitter_max` | Max ± delta on a meme's own `mutation_rate` when a mutation picks that field. Default `0`. |

Every copy of a meme (transmission, imitation, or inheritance) rolls `mutation_rate × rate_scale`. A mutation picks one of six fields: `trigger`, `target`, `effect`, `strength`, `transmissibility`, or `mutation_rate`. An `effect` swap re-derives the meme's `kind` from its new behavior, so a cooperative meme that mutates to `Attack` becomes aggressive.

### `[conflict]` — what happens when opposite memes meet

Some memes can't sensibly coexist in the same agent — `Cooperative` and `Aggressive` are the first such pair. When transmission, imitation, or inheritance would deliver a conflicting meme to a carrier of its opposite, the simulator rolls one of three outcomes: **reject** (keep the old one), **replace** (drop the old, keep the new), or **recombine** (fuse both into a hybrid child meme, drop both originals).

| Param | Meaning |
|---|---|
| `recombine_share` | Fraction of contested acquires that fuse the two memes via recombination. The remaining share splits evenly between reject and replace. |

Default is `0.20`. Set to `0` to disable fusing entirely (everything becomes reject-or-replace). Set high to bias toward hybridization.

### `[reproduction]` — making new agents

| Param | Meaning |
|---|---|
| `energy_threshold` | Both parents must be at or above this energy. |
| `offspring_energy_cost` | Energy each parent pays. |
| `inherit_meme_prob` | Per-parent-meme probability of inheritance. |
| `min_age` | Minimum age to reproduce. |

Both partners must meet the energy and age thresholds, and the child lands on a random cell next to the first parent. Recombination of one random meme from each parent fires with a fixed 20% chance when both parents carry memes.

### `[attack]` — combat

| Param | Meaning |
|---|---|
| `energy_cost_attacker` | Energy the attacker spends. |
| `energy_steal` | Energy transferred from victim to attacker (capped at victim's energy). |
| `retaliation_chance` | Probability that a victim who survives the hit strikes back, dealing `energy_steal` damage to the attacker (a deterrent — that energy is destroyed, not transferred). Makes unprovoked predation risky instead of free profit. |

Attacks also drop the victim's trust in the attacker, mark the victim as recently attacked (which feeds the `AttackedRecently` trigger for 10 ticks), and kill the victim if energy reaches zero.

### `[sharing]` — the cooperative action

| Param | Meaning |
|---|---|
| `share_threshold` | Donor only shares if its own energy is above this. |
| `share_amount` | Energy the donor spends per share. The recipient's trust in the donor bumps `+0.10`. |
| `recipient_multiplier` | The recipient gains `share_amount × recipient_multiplier`. Above `1.0`, sharing is **positive-sum** — energy is worth more to a starving agent — so cooperative clusters can out-reproduce instead of merely bleeding. Defaults to `1.0` (zero-sum) for legacy configs. |

### `[[memes.seed]]` — initial meme pool

A repeated table — one entry per seeded meme.

| Param | Meaning |
|---|---|
| `name` | One of the six starters: `share_with_allies`, `avoid_strangers`, `copy_high_energy`, `attack_low_energy_outsiders`, `punish_non_sharers`, `prefer_same_meme`. |
| `carrier_fraction` | Per-agent probability of starting with this meme. |

Each agent receives **at most one** starter at tick 0 — the pool is treated as a categorical draw. So two entries at `0.5` each give ~50% of agents the first meme, ~50% the second, and 0% none. If the entries sum to less than 1.0, the remaining probability is the chance of starting empty (which leaves transmission room to do work). If they sum to more than 1.0, the weights are normalized.

### `[run]` — execution control

| Param | Meaning |
|---|---|
| `seed` | The **only** randomness source. Same seed + same config = bit-identical metrics. |
| `horizon` | Max ticks. Overridable via `--ticks`. |
| `stop_on_extinction` | If `true`, terminate at the first population extinction. Default `false` keeps emitting metrics so the post-extinction tail is visible. |
| `cluster_snapshot_every` | Cadence (in ticks) for Jaccard-similarity cultural-cluster snapshots. `0` disables. |
| `metrics_emit_every` | Cadence for per-tick metric emission. Raise it for shorter `events.jsonl`. |
| `survival_threshold` | Prevalence a meme must clear at horizon to be reported as "survived." |

---

## Quick recipes

- **Make cooperation fail.** Set `sharing.recipient_multiplier = 1.0` (sharing back to zero-sum, so cooperators only bleed) and lower `attack.retaliation_chance` toward `0` (predation becomes a free lunch). Raising `agents.metabolism` and lowering `food.regrowth_rate` on top of that starves donors faster than they can recover.
- **Maximize mutation drift.** Raise `mutation.strength_jitter_max` and `mutation.enum_swap_probability` toward 1.0.
- **Pure deterministic baseline (no mutation, no trait drift).** Set `mutation.rate_scale = 0` and `agents.trait_mutation_rate = 0`. Memes still spread but never change.
- **Check a claim against controls.** Run `sweep` with the default ablations. If `placebo+equal-cost` lands outside an interval around 0.50, something other than meme behavior picks the winner.
- **Fast-forward a sweep.** Set `metrics_emit_every = 10`, `cluster_snapshot_every = 0`, raise `--ticks`. Same simulation, ~10× smaller `events.jsonl`.
- **Bias conflict toward hybridization.** Raise `conflict.recombine_share` toward 1.0 — every contested acquire fuses the two memes into a recombined child instead of one displacing the other.
- **Force a single-meme world.** Drop one `[[memes.seed]]` entry and bump the remaining one to `0.9+`. Useful for "does this meme spread on its own merits" tests.
- **Test a meme's solo viability.** Seed only one starter at `carrier_fraction = 0.05`. Check whether it reaches `≥ run.survival_threshold` by horizon.
- **Reproducibility sanity check.** Run twice with the same seed. The hash of `tail -n +2 events.jsonl` (i.e. everything after the run-id-bearing header) must match.

---

---

# Tech spec

Everything below is for someone reading or editing the code. The narrative above is what the project *is*; this section is how it *works*.

## Workspace layout

```
crates/
  meme-garden-core/         simulation engine — pure, deterministic, no I/O
    src/
      lib.rs                public surface + CORE_VERSION
      rng.rs                SimRng — the ONLY randomness source (Pcg64Mcg)
      config.rs             SimConfig + sub-configs + validate + with_override + legacy adapter
      experiment.rs         Ablation, run_seed, Ensemble, Wilson intervals
      world.rs              Simulation + 8-phase tick loop + Grid
      agent.rs              Agent, AgentId, AgentTrait, TrustMap, kinship
      meme.rs               Meme + Trigger/TargetSelector/Effect/MemeKind/Channel enums
      action.rs             Action enum (Move/Eat/Share/Attack/Imitate/Signal/Idle)
      policy.rs             per-tick compute_action + Perception + NeighborInfo + Stance
      mutation.rs           mutate_in_place + recombine
      lineage.rs            LineageGraph (append-only, traces to starter)
      starters.rs           six starter meme constructors + STARTERS table
      metrics.rs            Metrics + Event enum + shannon/top1 helpers
      ai.rs                 MemeNamer / ExperimentDesigner / RunAnalyst + NoopProvider
    tests/                  11 integration test files
  meme-garden-ui/           the screen, shared by terminal and browser; no terminal or clock
    src/
      app.rs                App state: history, narrated feed, selection, keys, clicks, restart
      view.rs               ratatui drawing: world, legend, stats, chart, memes, inspector, feed, help
  meme-garden-cli/          binary: terminal UI + headless runner
    src/
      main.rs               clap subcommands (run | headless | sweep | snapshot | list-presets | export | analyze | experiment)
      tui.rs                crossterm event loop around meme-garden-ui
      runner.rs             shared tick loop + default_run_id timestamp generator
      export.rs             RunWriter (JSONL + CSV + config.toml) + export helpers
    tests/                  3 CLI integration test files (headless, sweep, export_roundtrip)
  meme-garden-web/          binary (wasm32): meme-garden-ui in the browser via ratzilla
    index.html, Trunk.toml  page and trunk build settings
    src/web.rs              presets, window key/click listeners, DomBackend size fix
configs/
  default.toml              baseline parameters
  presets/                  milestone presets (low/mid/high scarcity) + parasitic-memes
scripts/
  sweep-matrix.sh           every milestone preset under the ablation matrix
  parasite-sweep.sh         contagion cost vs. evolved transmissibility
  web.sh                    serve the browser version on http://127.0.0.1:8765
docs/
  design.md                 long-term vision (north star, not spec)
  meme-grammar.md           the symbolic grammar in detail
  assets/                   README assets (gif)
runs/                       per-run artifacts (gitignored except .gitkeep)
specs/001-meme-garden-mvp/  executable spec: spec.md, plan.md, tasks.md, contracts/
.specify/memory/constitution.md   project principles (binding rules)
```

## The 8-phase tick loop in detail

Implemented in `crates/meme-garden-core/src/world.rs::Simulation::step`. Phase order is the determinism contract; reordering changes outputs and breaks the regression test.

1. **`perception_phase` (`world.rs`)**: for every agent, build a `Perception` (`policy.rs`). It holds adjacent food cells, neighbors within Chebyshev radius 4, the `hungry` flag (`energy < 0.5 × starting_energy`), and the `attacked_recently` flag (last attack within 10 ticks). `Simulation::neighbor_info` classifies each neighbor: `ally` (trusted, or carrying a meme kind the viewer also carries, absent distrust), `is_kin` (parent, child, or sibling), and high or low energy. Read-only.

2. **`policy_phase` (`world.rs`)**: call `policy::compute_action` for each living agent. The sampler holds weighted proposals. The trait and baseline layer proposes Move, Eat, Imitate, and Idle for everyone, Share only for `Generous` agents, and Attack only for `Aggressive` ones. Each **active** meme adds a proposal with weight `strength`. A meme is active when its strength is positive, its trigger matches, and its target selector finds an eligible neighbor. The sampled proposal decides the action and, for a meme, restricts the target to neighbors its selector picks. `MoveToward` and `MoveAway` step toward or away from the target, and `IncreaseTrust` and `DecreaseTrust` emit `Action::Signal`. `TransmitMeme` and `RefuseInteraction` produce no action. They set the agent's transmission `Stance` for the tick.

3. **`action_phase` (`world.rs`)**: apply each `Action` in a per-tick shuffled order. Decrements `energy` by `metabolism + Σ (cognitive_cost + contagion_cost × transmissibility)` and emits `Event::Death { cause: Starvation }` on `energy ≤ 0`. `Share` gives the recipient `share_amount × recipient_multiplier` while the donor pays `share_amount`. `Attack` steals `energy_steal`, and a surviving victim strikes back with probability `retaliation_chance`. `Signal` adjusts the actor's trust. `Imitate` rolls the adoption probability and, on success, copies the target's first meme of a kind the imitator lacks (`Channel::Imitation`).

4. **`transmission_phase` (`world.rs`)**: ambient, not driven by the sampled action. In shuffled order, each carrier offers each meme to each adjacent neighbor and rolls `Simulation::adoption_probability`. A success copies the meme through `copy_meme`, which allocates a `MemeId`, records the channel in the lineage, and rolls mutation. Conflict resolution and the inventory cap apply in `try_acquire`. Emits `Event::Transmission { channel }` and, on mutation, `Event::Mutation`.

5. **`reproduction_phase` (`world.rs`)**: in shuffled order, pair each fertile agent (`energy ≥ energy_threshold`, `age ≥ min_age`) with an adjacent fertile partner that has not bred this tick. Both pay `offspring_energy_cost`. The child records both parents (for `Kin`), lands on a random neighboring cell, inherits traits with `trait_mutation_rate` rerolls, and inherits each parent meme with `inherit_meme_prob` (`Channel::Inheritance`). With 20% probability it also receives a recombinant of one random meme from each parent, routed through conflict resolution. Emits `Event::Birth`.

6. **`death_phase` (`world.rs`)** — agents with `age ≥ max_age` die (`cause: Aging`). Trust map entries decay by 1% per tick; entries with `|trust| < 0.05` are dropped.

7. **`world_maintenance_phase` (`world.rs`)** — for each empty cell, `SimRng::gen_bool(food.regrowth_rate)` to spawn food. O(W·H) per tick.

8. **`emit_metrics_phase` (`world.rs`)**: walk all living agents to compute per-tick aggregates: `population_by_trait` counts, `meme_count`, `carriers_by_kind[7]` (carriers, not instances, per `data-model.md`), `meme_prevalence_by_kind = carriers / alive`, `horizontal_fraction_by_kind` (carriers whose meme arrived by transmission or imitation), `mean_transmissibility_by_kind`, `mean_energy`, `mean_age`. Then `diversity_shannon = shannon_diversity(prevalence)` and `dominance_top1_fraction = top1_fraction(prevalence)`. Emit `Event::Tick(Box<Metrics>)`. Detect first-time population/meme extinction and emit `Event::Extinction` exactly once each. Every `run.cluster_snapshot_every` ticks, run `compute_clusters` (Jaccard on inventory-kind sets, threshold `0.6`) → `Event::ClusterSnapshot`.

After phase 8, dead agents are dropped, `tick += 1`, and the next call to `step()` repeats. Agents stay sorted by id, so `id_to_index` is a binary search.

## Determinism contract

`crates/meme-garden-core` MUST NOT touch `std::time`, `rand::thread_rng`, environment variables, process IDs, or any other ambient nondeterminism. Every stochastic decision goes through `rng::SimRng`, which is owned by `Simulation` and constructed from the `(config, seed)` pair in `Simulation::new`. The CLI's `runner::default_run_id` is the only place a wall-clock dependency lives — it generates the run directory name **before** `Simulation::new` is called, so the timestamp never enters the metrics stream.

The contract has two tripwires:

- `crates/meme-garden-core/src/world.rs::tests::same_seed_same_metrics` — paired `Simulation` instances with the same seed produce identical event JSON for 100 ticks.
- `crates/meme-garden-core/tests/milestone.rs::rerun_is_bit_identical`: each milestone preset replays to identical events.

Win-rates are outcomes, not invariants, so no test pins them. `scripts/sweep-matrix.sh` regenerates them and the null-model column is the sanity check.

## Run artifacts

Each run writes three files under `runs/<YYYYMMDD-HHMMSS>-<short-name>/`, created by `crates/meme-garden-cli/src/export.rs::RunWriter`:

- `config.toml` — byte-identical resolved configuration (after `scarcity.apply_scarcity()`), so the artifact is self-describing.
- `events.jsonl` — line-delimited JSON. First record is `{"kind":"header","schema_version":3,"run_id":"...","core_version":"..."}`. Version 2 added `channel` to `transmission` events and the horizontal-fraction and transmissibility columns. Version 3 adds `share` and `attack` events and the `mean_mutation_rate` column. Subsequent records are tagged-union `Event`s: `tick`, `birth`, `death`, `transmission`, `share`, `attack`, `mutation`, `recombination`, `meme_forgotten`, `meme_replaced`, `extinction`, `cluster_snapshot`.
- `summary.csv` — flat per-tick summary, header first row. Same first columns as the POC's CSV for backward-compatible tooling.

`RunWriter::finalize` flushes and `fsync`s both files so a `kill -9`'d run leaves recoverable artifacts. The contract for the JSONL stream lives at [`specs/001-meme-garden-mvp/contracts/metrics.schema.md`](specs/001-meme-garden-mvp/contracts/metrics.schema.md).

## Constitution principles (binding)

From [`.specify/memory/constitution.md`](.specify/memory/constitution.md):

- **I. Determinism Is Sacred (NON-NEGOTIABLE)** — every RNG flows through `SimRng`; same `(seed, config)` ⇒ bit-identical metrics.
- **II. Pure Core, Impure Edges** — `meme-garden-core` reads config but writes nothing; the CLI owns file I/O and the TUI.
- **III. Stable Iteration Order**: agents are processed in `AgentId` order or a per-tick permutation from `SimRng`; `HashMap` iteration is banned in the hot path.
- **IV. Symbolic Memes, Not Black Boxes** — memes are bounded `{trigger, target, effect, strength, transmissibility, mutation_rate, cognitive_cost, lineage}`; no LLM or arbitrary-code execution inside `Simulation::step`.
- **V. Metrics-First Experimentation** — every behavioral claim must be answerable from the metrics stream, not from eyeballing the TUI.

PRs that touch the simulator MUST address each principle in the description (even if only to assert "no constitutional impact").

## Tests

```sh
cargo test --workspace
```

82 tests across 15 integration files, the TUI render tests, and unit tests. The load-bearing ones:

- `world::tests::same_seed_same_metrics`: Principle I gate.
- `crates/meme-garden-core/tests/grammar.rs`: every meme field changes behavior (target, move direction, trust signals, stances, kinship, superinfection).
- `crates/meme-garden-core/tests/milestone.rs`: each ablation removes exactly the path it names, and channels are tracked.
- `crates/meme-garden-core/tests/accounting.rs`: per-tick counters match the event stream, and `Birth` lists exactly the memes the child holds.
- `crates/meme-garden-ui/src/view.rs` tests: the first screen shows the legend, labeled numbers, plain-language memes, and the feed; picking an agent shows its story; help explains the tick.
- `crates/meme-garden-core/tests/drain_cadence.rs::drain_cadence_does_not_affect_outputs`: draining events on any cadence yields the same stream.
- `crates/meme-garden-core/tests/lineage.rs::every_live_meme_traces_to_a_starter` — lineage closure invariant.
- `crates/meme-garden-core/tests/mutation.rs::mutated_memes_stay_in_enum_ranges` — bounded-mutation invariant.

## What's next

Research questions live in [Experiments to run next](#experiments-to-run-next). Engineering work is tracked in [`specs/001-meme-garden-mvp/tasks.md`](specs/001-meme-garden-mvp/tasks.md) and `## Open follow-ups` of `research.md`:

- LLM-backed implementations of the three AI seams (in a future `meme-garden-ai` crate; `meme-garden-core` stays HTTP-free).
- A lineage-tree visualization pane in the TUI.
- A `replay` subcommand that re-renders a finished run from `events.jsonl` without re-running the simulator.
- A `--compare kindA,kindB` option for `sweep`, so experiments can score kinds other than cooperative and aggressive (see [Experiments to run next](#experiments-to-run-next)).
- Connected-component cultural clusters (currently Jaccard threshold-based).
- Property-based fuzzing of the mutation operator (`proptest`).
- Removing the legacy-config adapter in `config.rs` (deferred from MVP polish; see `tasks.md::T080`).
