# Meme Garden

**An interactive microscope for cultural evolution.** Follow a single idea through a population, trace its family tree, and change the world to see which ideas survive.

*Un microscopio interactivo de evolución cultural.*

<p align="center">
  <img src="docs/assets/meme-garden-demo.gif" alt="A 100-step simulation: agent 119 shares energy, two rules fuse into variant 402, and its three carriers light up on the map" width="900" />
  <br />
  <em>Parasitic memes · seed 3 · steps 0–100</em>
</p>

[Run the demo](#try-it-in-a-minute) · [Agent inspector (still)](docs/assets/microscope.png) · [Meme tree (still)](docs/assets/meme-tree.png) · [Explore the results](#the-question-we-want-to-answer-first)

What happens when a rule for sharing becomes a rule for attacking? In the run above, two ideas fuse into a new one: *when an ally is nearby, attack an ally*. You can rewind to its birth, find out who carries it, then fork the world to see what happens if neighbors can no longer copy each other.

---

## Index

1. [The idea](#the-idea)
2. [Try it in a minute](#try-it-in-a-minute) · [Using the microscope](#using-the-microscope) · [Fork a world](#fork-a-world)
3. [What you can investigate](#what-you-can-investigate)
4. [The presets](#the-presets)
5. [Results: cooperative vs. aggressive memes](#the-question-we-want-to-answer-first)
6. [Results: memes that exploit their hosts](#do-memes-evolve-to-exploit-their-hosts)
7. [Experiments to run next](#experiments-to-run-next)
8. [What's in the box](#whats-in-the-box) · [CLI quick start](#quick-start) · [Reading the terminal](#reading-the-screen)
9. [Architecture](#architecture) · [Config reference](#config-reference) · [Quick recipes](#quick-recipes)
10. [Tech spec](#tech-spec) · [Run artifacts](#run-artifacts) · [Tests and CI](#tests)

---

## The idea

Pretend culture is biology. An "idea" is not flavor text — it's an **object** in the simulation, a tiny rule like *"when next to a hungry friend, share food."* That rule sits in an agent's inventory the way a gene sits in a cell. When the agent interacts with a neighbor, the rule can copy itself over to the neighbor with some probability. Sometimes it copies with a small change — a mutation. Sometimes two rules in the same agent combine into a new one. Over hundreds of ticks, the simulator gives you a frame-by-frame view of which rules spread, which die out, and which mutate into something unrecognizable.

The interesting part is that the rules **affect the host's behavior**. Carrying *"share with allies"* makes you more likely to give energy away. Carrying *"attack low-energy outsiders"* makes you more likely to predate on weaker strangers. Conflicting rules can't quietly coexist in the same agent — when a contradictory new meme arrives, the carrier either rejects it, gets converted, or fuses the two into a hybrid child. So the world is a tug-of-war: cooperators bleed energy by sharing, predators pay attack costs and risk retaliation, and the question of which kind of agent is fittest is *not* settled in advance — the simulator settles it for us, deterministically, given a seed.

We deliberately avoided giving agents natural language or LLM-generated thoughts. Memes are bounded symbolic structures — finite enums plus a few numbers — so the simulation is fast, debuggable, and reproducible to the byte. That matters: if you want to take conclusions out of this, you need to be able to re-run an experiment and get the same answer.

---

## Try it in a minute

With Rust and Cargo installed via `rustup`, run these commands from the repository root. The simulation runs locally in a browser worker using the same Rust engine as the CLI.

```sh
rustup target add wasm32-unknown-unknown
cargo install trunk --version 0.21.14 --locked
scripts/web.sh          # open http://127.0.0.1:8765
```

### Reproduce the GIF

1. Choose **Parasitic memes**, set **Seed** to `3` and press **Restart**. Click **+100 steps** once, then drag the timeline back to **51**.
2. **Inspect a decision.** Click cell **(43, 13)**, counting from zero at the upper left. [Agent #119](docs/assets/microscope.png) learned rule **#5** from **#19**, then shared energy with #19. The chance of sharing rose from **25.0%** without meme votes to **36.2%** with them. Rule #5 won this draw. That tells us how the action was chosen, not whether #119 intended to reciprocate.
3. **Trace a fusion.** Drag the timeline back to **100**. Open **Meme tree → Fusions** and select **#402**. At step 92 this variant combined the trigger and target of **#5** (share) with the action of **#0** (attack). Select either parent to compare the rules.
4. **Find the copies.** With **#402** selected, choose **Highlight carriers on map** to locate its three living carriers at step 100, or **Jump to first appearance** to revisit its birth.

<p align="center">
  <img src="docs/assets/meme-tree.png" alt="Variant 402 and its two parents, showing which parameters changed" width="900" />
</p>

### Using the microscope

- **World.** Click or tap an agent. Repeat to cycle through a stack. Drag to pan, use the wheel or `−` / `+` to zoom, and choose **Follow** to keep the agent centered. With the map focused, use left/right arrows to cycle agents.
- **Map layers.** Switch between **Memes**, **Energy**, **Food**, **Genealogy**, **Trust**, **Transmission**, **Fitness** (offspring) and **Conflict**. Transfer and attack arrows connect the current positions of surviving participants for up to five steps.
- **Inspector.** Check whether the chosen action succeeded. The two probabilities compare the same action **type** with and without meme votes, holding perception fixed. They don't predict the exact target. Select a carried rule to open its ancestry or a recent event to jump to that step.
- **Meme tree.** Search by rule or ID, filter living or extinct variants, and browse one generation in either direction. Unchanged copies share one variant. Mutations and fusions create branches. Counts are sampled after each step, so a variant lost immediately can have a peak of zero. Shares and attacks count only executed actions selected from that rule.
- **Time.** Step 0 is the founding state. Step 1 includes event tick 0. Click the chart, scrub through visited steps or choose a landmark to rewind. The browser keeps four recent checkpoints at 250-step intervals and replays from the seed for older history. Runs are local to the tab and capped at 8,000 steps. Restarting or changing presets clears them.

### Fork a world

In **World**, choose an intervention and press **Fork**, then **Play**. Both worlds start from the same state, including the random generator. Select either map to inspect it. The chart shows population (gray), cooperative carriers (green) and aggressive carriers (red). Dashed lines show the alternate world.

| Intervention | What changes in the alternate world |
|---|---|
| ½ food regrowth | Food replenishes at half the original rate. |
| No horizontal spread | Agents can inherit rules but no longer copy them from neighbors. |
| 2× sharing reward | Recipients get twice the usual energy from a share. |
| Wet & dry seasons | Regrowth alternates between 100 dry steps (0.25×) and 100 wet steps (1.75×). |
| River & moving oasis | Agents cross at a central bridge. A patch with 6× regrowth switches banks every 100 steps; elsewhere regrowth is 0.25×. The counter tracks crossings, not distinct migrants. |
| Learn from experience | At most one survivor per step proposes a new rule after being attacked, sharing successfully for the first time or attacking successfully for the first time. Normal inventory and conflict rules apply. |

Try **Learn from experience** on **No memes** to watch a lineage start without a founding rule. This experiment is off by default. Landmarks refer to the original world, and rewinding before the split discards the alternate. A fork suggests a hypothesis; use a [multi-seed sweep](#what-you-can-investigate) to test it.

### In a terminal

```sh
cargo run --release -p meme-garden-cli -- run --preset cooperation-vs-selfish-low --seed 3
```

Press `?` for an explanation of what you are looking at, `tab` or click to follow one agent, and `space` to pause. [Reading the screen](#reading-the-screen) explains every panel.

---

## What you can investigate

**When an idea changes how its carrier behaves, what decides whether it spreads?** A carrier might leave more offspring, a strain might spread faster between neighbors, or a cheaper idea might outlast its rivals. A single run shows one possible history. Use `meme-garden sweep` to compare alternatives across the same seeds.

- **Change the world.** Use `--set section.key=value` for parameters like `food.regrowth_rate`, `transmission.base_rate`, `mutation.rate_scale` and `cognition.contagion_cost`. Edit `[[memes.seed]]` in a config to change which ideas compete and how often agents start with them.
- **Remove a mechanism.** `none` runs the full model. `placebo` sets meme strength to zero but keeps copying and upkeep. `equal-cost` equalizes starter cognitive costs. `vertical-only` blocks horizontal spread, leaving inheritance. Combine controls with `+`.
- **Check what changed.** Compare survival and final carrier counts alongside executed shares and attacks. The founder tables group agents by their *starting* meme, even if they switch later. They count offspring and successful horizontal transfers separately.

---

## The presets

Run `meme-garden list-presets` to see the experiments in `configs/presets/`. Choose one with `--preset <name>`.

| Preset | Setup | Default ticks |
|---|---|---:|
| `cooperation-vs-selfish-low` | Cooperative and aggressive starters, baseline food density and regrowth | 1,000 |
| `cooperation-vs-selfish-mid` | Same competition, both food settings at 50% | 1,000 |
| `cooperation-vs-selfish-high` | Same competition, both food settings at 20% | 1,000 |
| `no-memes` | Low scarcity with no starters, to measure behavior without culture | 1,000 |
| `parasitic-memes` | Low scarcity with competing strains and faster mutation | 4,000 |

In the competition presets, each agent starts with `share_with_allies` (30% chance), `attack_low_energy_outsiders` (30%) or neither (40%). Sharing gives the recipient 1.5 times what the donor spends; an attack risks retaliation half the time. Without a preset or custom config, `run` and `headless` use `configs/default.toml`, which seeds only `share_with_allies` at 10%.

---

## The question we want to answer first

> **Can a cooperative meme survive against an aggressive one as food gets scarcer?**

**Yes, often at low and medium scarcity. At high scarcity, most populations collapse.** The three reports cover 5,800 simulated runs: 4,200 for competition, 600 without memes and 1,000 for the contagion experiment. They reuse seeds across settings so that we can compare outcomes in pairs.

The [competition sweep](docs/results/sweep-matrix.md) runs seeds 1–200 for 1,000 ticks (`scripts/sweep-matrix.sh`). In the full model, a kind **survives** if at least 5% of living agents carry it at the end. Both kinds can survive. A **lead** just means more final carriers than the other kind. Its denominator excludes ties (including both kinds absent) and collapses (no agents alive).

| Scarcity | Cooperative survived / 200 | Aggressive survived / 200 | Collapses / 200 | Cooperative leads / decided seeds (95% Wilson interval) |
|---|---:|---:|---:|---:|
| Low | 191 | 172 | 0 | 131/197 = 66.5% [59.6%, 72.7%] |
| Mid | 187 | 175 | 0 | 112/195 = 57.4% [50.4%, 64.2%] |
| High | 37 | 26 | 139 | 34/57 = 59.6% [46.7%, 71.4%] |

**Does behavior explain the lead?** Compare the same seed under two settings, counting a cooperative lead as 1 and an aggressive lead as 0. Each cell is the mean paired difference (left minus right) in percentage points, ± an approximate 95% half-width. Only seeds with a lead in **both** settings count (`n`), so these are not differences of the separate headline percentages.

| Scarcity | Starter cost difference: `none` − `equal-cost` | Behavior at original costs: `none` − `placebo` | Behavior at equal costs: `equal-cost` − `placebo+equal-cost` |
|---|---:|---:|---:|
| Low | +15.9 ± 8.6 (n=195) | +11.2 ± 9.7 (n=197) | +1.5 ± 9.7 (n=195) |
| Mid | 0.0 ± 10.2 (n=189) | +1.1 ± 9.8 (n=190) | +2.1 ± 9.8 (n=190) |
| High | 0.0 ± 27.1 (n=15) | −15.0 ± 29.4 (n=20) | 0.0 ± 45.9 (n=14) |

At low scarcity, the cooperative starter costs less (0.02 vs. 0.03 energy per tick). Equalizing costs or removing behavior separately reduces its lead share. Those differences **do not add up** to independent contributions. At equal costs, all three behavior intervals include zero: the data don't establish an advantage or rule out smaller effects. The intervals are unadjusted for multiple comparisons, and at high scarcity very few pairs qualify.

**What happens without memes?** Agents still share and attack. At low scarcity, the [no-memes control](docs/results/no-memes.md) records 3.380 shares and 4.343 attacks per 1,000 agent-steps, versus 4.770 and 4.991 in the full model. Mean final population is 103.795 versus 75.025. These are descriptive means, not paired effect estimates.

In the full low-scarcity model, meme proposals accounted for 1.992 shares and 1.233 attacks per 1,000 agent-steps. The rest came from trait proposals. The ecological control also shows how much scarcity alone can do: without memes, mean final population falls to 31.210 at medium scarcity and 0.845 at high scarcity, where 109/200 populations collapse. Reproduce the latter two settings with `--set 'scarcity.level="mid"'` and `--set 'scarcity.level="high"'`. These are endpoint measurements, not estimates of equilibrium carrying capacity.

## Do memes evolve to exploit their hosts?

In `parasitic-memes`, a strain can displace another of the same kind. Each copy costs its host `cognition.contagion_cost × transmissibility` per tick on top of cognitive upkeep. The [contagion sweep](docs/results/parasite-sweep.md) runs seeds 1–100 for **8,000 ticks** at each cost, with and without horizontal spread (`scripts/parasite-sweep.sh`). Both starters begin at 0.45 transmissibility.

| Cost | Cooperative transmissibility, all channels | Aggressive transmissibility, all channels | Mean alive, all channels | Mean alive, inheritance only |
|---|---:|---:|---:|---:|
| 0.00 | 0.721 ± 0.023 (n=80) | 0.705 ± 0.028 (n=64) | 81.80 | 115.18 |
| 0.01 | 0.703 ± 0.024 (n=75) | 0.701 ± 0.026 (n=71) | 72.34 | 114.43 |
| 0.02 | 0.682 ± 0.021 (n=85) | 0.663 ± 0.025 (n=63) | 66.25 | 115.97 |
| 0.05 | 0.600 ± 0.020 (n=68) | 0.609 ± 0.025 (n=62) | 53.35 | 113.54 |
| 0.20 | 0.490 ± 0.022 (n=29) | 0.490 ± 0.023 (n=30) | 7.70 | 114.98 |

**Final copies are more contagious on average, even when hosts pay for contagion.** But transmissibility averages only seeds with at least one final carrier of that kind (`n`, ± approximate 95% half-width). Population means include all 100 seeds, including 51 collapses with all channels at cost 0.20. At that cost neither kind remains in any inheritance-only run, so its transmissibility is undefined, not zero.

The smaller populations with horizontal spread are consistent with a host cost, but the comparison also changes how many agents carry memes. It does not show that a more contagious strain reduced its own carrier's reproductive success.

### Reproduce the reports

Run from the repository root. The first script builds the release binary used by the control. For a quick check, substitute `3` for the seed counts `200` and `100`.

```sh
scripts/sweep-matrix.sh 200
scripts/parasite-sweep.sh 100 8000
for level in low mid high; do
  ./target/release/meme-garden sweep --preset no-memes --ablation none \
    --seeds 200 --set "scarcity.level=\"$level\""
done
```

---

## Experiments to run next

| Question | Change | Measure |
|---|---|---|
| Can a rare idea invade? | Set starter fractions to 0.05 and 0.50, then swap them | Survival and final prevalence gap, including runs where the rare kind disappears |
| Does easier copying favor either kind? | Vary `--set transmission.base_rate=…` at equal cost | Paired lead difference against `equal-cost+vertical-only`, and the horizontal fraction of final carriers |
| Does mutation rate itself evolve? | Run `parasitic-memes` with `--set mutation.rate_jitter_max=0.01` | Mean final mutation rate and how many seeds still have copies |

---

## What's in the box

The simulator runs the full life-cycle described above:

- A grid world where agents move, eat, share, attack, imitate, transmit, reproduce, and die. Death has three causes: starvation, aging, combat.
- Bounded **symbolic memes** with a trigger, a target, an effect, a strength, and a few probabilities. Every field changes behavior: the trigger decides when a meme acts, the target decides on whom, and the effect decides what it does. Six starters ship in the box: share with allies, avoid strangers, copy high-energy agents, attack low-energy outsiders, punish non-sharers, prefer agents with the same meme.
- **Genes and memes kept apart.** Traits (Generous, Aggressive, and so on) are inherited only from parents. Memes travel by transmission, imitation, or inheritance, and every meme records which channel brought it.
- **Mutation and recombination** with full lineage tracking. Copies can mutate, transmissibility included. Roots are starters or, in the optional innovation experiment, newly invented rules.
- **A [browser microscope](#using-the-microscope)** with eight map layers, a searchable meme tree, rewind and six ways to fork a world.
- **A `sweep` command** that separates presence, survival, fixation, first extinction and leads. It reports founder outcomes, paired comparisons with 95% intervals and optional per-seed JSONL.
- **A [live terminal UI](#reading-the-screen)** with a compact layout, a scrolling viewport, a narrated event feed and an inspector that explains the last decision.
- **A headless mode** that produces the same event stream as the TUI for the same config, seed and step count, except for the run ID in the header.
- **Self-describing CLI artifacts**: `run` and `headless` write the resolved config, JSON Lines events and per-tick CSV under `runs/<timestamp>-<name>/`.

The determinism rules live in [`.specify/memory/constitution.md`](.specify/memory/constitution.md). Replay with the same engine revision; corrected simulation rules change historical outcomes.

---

## Quick start

```sh
# Save a run under runs/low-42 (choose a fresh ID each time):
cargo run --release -p meme-garden-cli -- headless \
  --preset cooperation-vs-selfish-low --seed 42 --run-id low-42

# Summarize the run, validate its events and check or rebuild its CSV:
cargo run -p meme-garden-cli -- analyze runs/low-42
cargo run -p meme-garden-cli -- export runs/low-42 --to jsonl
cargo run -p meme-garden-cli -- export runs/low-42 --to csv

# Watch the medium-scarcity world:
cargo run -p meme-garden-cli -- run \
  --preset cooperation-vs-selfish-mid --seed 42

# See what's in the box:
cargo run -p meme-garden-cli -- list-presets

# Compare the default ablations, retaining one JSONL row per seed and setting:
cargo run --release -p meme-garden-cli -- sweep \
  --preset cooperation-vs-selfish-low --seeds 100 --per-seed outcomes.jsonl

# Override any config key for a sweep:
cargo run --release -p meme-garden-cli -- sweep \
  --preset parasitic-memes --set cognition.contagion_cost=0.2
```

The browser version is in [Try it in a minute](#try-it-in-a-minute).

## Reading the screen

`meme-garden run` opens the live view. `meme-garden snapshot` prints the same screen as text after N ticks, which works without an interactive terminal. This is seed 3 of the low-scarcity preset after 300 ticks, with agent #3 picked:

<details>
<summary>Text snapshot (<code>meme-garden snapshot --preset cooperation-vs-selfish-low --seed 3 --ticks 300 --agent 3 --width 128</code>)</summary>

```text
┌ world · tick 299 · 10 ticks/s ─────────────────────────────┐┌ population ────────────────────────────────────────────────────┐
│     C     · ·    ·       ·       C          A       ····· ·││agents  105 alive  (+0 born, -1 died this tick)                 │
│C·         C·     C·    C      C                         · ·││energy  30.5 avg of 60 max   food 189 cells                     │
│         C            C     C   C     C       ·           ··││memes   126 carried (1.2 per agent)                             │
│     C  C       ·    C  C  C               ·  ·     ·   ·· ·││tick    2 shares · 0 attacks · 0 spread · 0 copied · 0 mutated  │
│               C                   C          ·  A      ·   ││                                                                │
│       ·   C     CA                         A       ·       │└────────────────────────────────────────────────────────────────┘
│       ·        C          ·    C      C  A  · · ·  ··      │┌ % of agents carrying each meme · last 300 ticks ───────────────┐
│·C          ·      C   · ·         ·         ·· ·  ·      · ││100%│┌───────────────┐                                          │
│     A    ·   C       A  ·  ·   ·   ·      ·              · ││    ││cooperative 71%│                                          │
│A      A ·   ·                ·        ···                  ││    ││aggressive 28% │     ⢀⣀⢀⡀⢀⣀⣀⣀⡠⠤⡰⢤⠦⠒⠒⠦⠢⠶⠶⠖⠲⣀⣠⠤⠒⠒⠒⠦⠔⠚⠊⠒⠢⠤⠶⠒⠒│
│  A    ·    ·                   ·  ·       · A              ││    ││hybrid 49%⢀⡀ ⢀⡀│⡤⠴⠒⠊⠉⠁ ⠉⠙⠁                                │
│                ·   ·      C   ··        A      C C      ·  ││50% │└───────────────┘⠦⠤⣀⣀⣀⡀ ⣀⣀⢀⣠⢄⣀⡤⠤⠒⠚⠤⠲⠦⢤⣄⡀  ⢀⡤⠤⠤⠤⣀⣀⣀⡤⢤⢄⡠⠔⠒⠚⠉⠉│
│ A       C   ·                 · · ·        ··              ││    │⠁⡤⠤⠒⠉               ⢀⡠⠤⠴⠒⠚⠉⠉⠉⠉⠑⠒⠣⠚⠖⠤⠤⠖⠤⠉⠉⠉⠉⠊⠓⠦⠤⠤⠤⠖⠢⢤⢄⡤⡴⠒⠶⠤⠤│
│     · ··                    ·        CC    ·    ·    C  ·  ││    │     ⢀⣠⣤⠤⠤⠴⠖⠒⠚⠓⠒⠉⠒⠚⠉⠉                                      │
│   · ·  ·    A        ·A  ·    ···          ··  ·   C  C    ││0%  │⣀⡠⠤⠤⠒⠉                                                     │
│   ·  ·A·C         ·   C   C    · ·   · ·    ···   · ·  CC  │└────────────────────────────────────────────────────────────────┘
│·    ·      A                     ·  ·        ·  ·  · ··    │┌ agent #3 · esc to unpick ──────────────────────────────────────┐
│  ··     ·· ·            ·   ·   · ·    C  C       ·  · ·   ││last tick  moved west                                           │
│          ·  A    ·  ·         ·  ·   C     · ·     C   ·   ││proposal   baseline                                             │
│   ·          C  ·       C                      ·C       ·  ││action type: 50% · 50% without memes                            │
│  ·       ·                    ·  ··      C                 ││energy ██████████ 59.5/60   age 300/800                         │
│  ·         ·· A              ·     ·         ·            C││genes  generous                                                 │
│   A    A         · A            C      ·    ·   C   ·   C  ││nearby 0 · 0 allies · 0 kin · trusts 0                          │
│               A           C   CC   · ·  ·     C    ·C  C   ││memes (1) · ACTIVE = would vote now                             │
│    A ·                C    ·        ·    C     ·           ││C #980 When an ally is next to it, share energy with an ally.   │
│     ·             A         ·            C            · C  ││idle                                                            │
│        A     ·        A       ·     · ·                  C ││  strength 0.70 · contagious 0.45 · mutates 5% · copied from a  │
│·                                       ·  C· ·  ·C         ││neighbor                                                        │
│       ·  A            ·     ·C                   ·   ·    C││                                                                │
│                       A    ··       C  ··  ·CC C           ││                                                                │
└ 30,28 · #3 · 105 alive ────────────────────────────────────┘│                                                                │
┌ main meme · controls ──────────────────────────────────────┐│                                                                │
│C cooperative  D defensive  I imitative  A aggressive       ││                                                                │
│P punitive  F conformist  M mutant  o no meme  · food       ││                                                                │
│? help  space pause  +/- speed                              ││                                                                │
│tab/arrows pick  esc unpick  m memes/agent                  │└────────────────────────────────────────────────────────────────┘
└ seed 3 · cooperation-vs-selfish-low ───────────────────────┘┌ what #3 has been through ──────────────────────────────────────┐
┌ one tick ──────────────────────────────────────────────────┐│  277 #3 copied a cooperative meme from #161                    │
│look around → genes and memes propose actions → act → memes ││  277 #3 replaced one of its memes with a cooperative meme      │
│spread → couples breed → the old and starving die → food    ││  238 #3 shared 3.0 energy with #169 (who got 4.5)              │
│regrows                                                     ││  201 #3 attacked #161 and stole 4.0 energy                     │
│                                                            ││  197 #161 was born to #2 and #3, inheriting 0 meme(s)          │
│                                                            ││  195 #10 copied an aggressive meme from #3                     │
│                                                            ││                                                                │
└────────────────────────────────────────────────────────────┘└────────────────────────────────────────────────────────────────┘
```

</details>

What each part tells you:

- **World.** Every letter is an agent, showing its main meme: `C` cooperative, `A` aggressive, `D` defensive, `I` imitative, `P` punitive, `F` conformist, `M` mutant (a meme whose effect has no clear side). `o` is an agent with no memes and `·` is food. The highlighted cell is the cursor.
- **Population.** How many agents are alive, how many were born or died this tick, average energy, food, memes per agent, and this tick's shares, attacks, spreads, copies, and mutations.
- **Chart.** The share of living agents that carry a cooperative or an aggressive meme, plus hybrids (memes descended from two fused parents), over the last 512 ticks.
- **Most common memes.** The most common memes alive (as many as fit), grouped by rule and written as a sentence, with its carriers, its contagiousness, and how many carriers caught it from a neighbor rather than inheriting it.
- **Agent inspector.** Press `tab` or move the cursor with the arrows. On small screens the map scrolls with the cursor. Click a stacked cell repeatedly to cycle through its occupants. Compare the winning proposal and action probability with and without meme votes, then inspect the agent's traits, neighbors and rules. **ACTIVE** means the rule's trigger and target are present now.
- **Feed.** The latest events as sentences. With an agent picked, it shows only that agent's story.

Keys: `space` pause or run, `s` step while paused, `+` and `-` change speed, `tab` and `shift+tab` cycle agents, arrows move the cursor, `esc` unpicks, `m` switches between the memes panel and the inspector, `?` explains how the simulation works, `q` quits.

---

## Architecture

The project has four Rust crates. **Core** has no terminal, network or filesystem writes. **UI** owns ratatui rendering and input state. The **CLI** drives it with crossterm, writes artifacts and runs headless jobs. **Web** compiles the same simulation to WebAssembly, runs it in a worker, and renders a dedicated Canvas / DOM interface. JavaScript never decides the simulation outcome.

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
    Core -->|WASM| Worker["Web worker · replay and forks"]:::pure
    Worker -->|Frames and lineages| Browser["Canvas map + meme tree"]:::output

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
    Lineage["<b>LineageGraph</b><br/>append-only nodes<br/>roots: starters or<br/>experimental inventions"]:::evo

    Agent -->|"carries 0..N"| Meme
    Meme -->|"lineage_id ↦ node"| Lineage

    classDef core fill:#2563eb,stroke:#1e3a8a,color:#fff,stroke-width:2px;
    classDef evo fill:#7c3aed,stroke:#4c1d95,color:#fff,stroke-width:2px;
```

That's the whole mental model. Memes are inventory items. Inventory items bias behavior. Behavior changes who's adjacent to whom next tick, which changes who transmits what, which changes which memes survive.

---

## Config reference

Configuration uses TOML. Unknown keys, non-finite values and invalid probability or energy ranges are rejected. Dimensions are positive and at most 65,533 per side, with at most 1,048,576 cells and 2,048 initial agents.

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
| `metrics_emit_every` | Sample aggregate ticks in `events.jsonl`; normal shutdown adds the final state. CSV still covers every step. |
| `survival_threshold` | Minimum final prevalence for survival; there must also be at least one carrier. |

---

## Quick recipes

- **Stress-test cooperation.** Set `sharing.recipient_multiplier = 1.0` to remove the sharing bonus and lower `attack.retaliation_chance` toward `0`. Compare survival and population collapse against the original settings on the same seeds.
- **Maximize mutation drift.** Raise `mutation.strength_jitter_max` and `mutation.enum_swap_probability` toward 1.0.
- **Disable mutation and trait drift.** Set `mutation.rate_scale = 0` and `agents.trait_mutation_rate = 0`. Memes can still spread and recombine.
- **Check a claim against controls.** Compare `equal-cost` with `placebo+equal-cost` on matched seeds. Check how many pairs had a lead in both settings before interpreting the interval.
- **Sample a headless run.** Set `metrics_emit_every = 10`, `cluster_snapshot_every = 0`. Same simulation, fewer aggregate records in `events.jsonl`.
- **Bias conflict toward hybridization.** Raise `conflict.recombine_share` toward 1.0 — every contested acquire fuses the two memes into a recombined child instead of one displacing the other.
- **Force a single-meme world.** Drop one `[[memes.seed]]` entry and bump the remaining one to `0.9+`. Useful for "does this meme spread on its own merits" tests.
- **Test a meme's solo viability.** Seed only one starter at `carrier_fraction = 0.05`. Check whether it reaches `≥ run.survival_threshold` by horizon.
- **Reproducibility sanity check.** Run twice with the same seed. The hash of `tail -n +2 events.jsonl` (i.e. everything after the run-id-bearing header) must match.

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
      world.rs              Simulation + 8-phase tick loop
      grid.rs               food, movement, optional river and regrowth patches
      spatial.rs            stable spatial queries before and after movement
      agent.rs              Agent, AgentId, AgentTrait, TrustMap, kinship
      meme.rs               Meme + Trigger/TargetSelector/Effect/MemeKind/Channel enums
      action.rs             Action enum (Move/Eat/Share/Attack/Imitate/Signal/Idle)
      policy.rs             per-tick compute_action + Perception + NeighborInfo + Stance
      mutation.rs           mutate_in_place + recombine
      lineage.rs            LineageGraph (starters, innovations, copies and fusions)
      starters.rs           six starter meme constructors + STARTERS table
      metrics.rs            Metrics + Event enum + shannon/top1 helpers
      ai.rs                 MemeNamer / ExperimentDesigner / RunAnalyst + NoopProvider
    tests/                  core integration tests
  meme-garden-ui/           terminal and snapshot rendering without I/O or a clock
    src/
      app.rs                App state: history, narrated feed, selection, keys, clicks, restart
      view.rs               ratatui drawing: world, legend, stats, chart, memes, inspector, feed, help
  meme-garden-cli/          binary: terminal UI + headless runner
    src/
      main.rs               clap subcommands (run | headless | sweep | snapshot | list-presets | export | analyze | experiment)
      tui.rs                crossterm event loop around meme-garden-ui
      runner.rs             shared tick loop + default_run_id timestamp generator
      export.rs             RunWriter (JSONL + CSV + config.toml) + export helpers
    tests/                  CLI integration tests
  meme-garden-web/          interactive microscope (wasm32)
    index.html, Trunk.toml  page and trunk build settings
    src/web.rs              presets, checkpoints, forked simulations, frame API
    src/archive.rs          variant graph, peaks, extinctions and milestones
    assets/                 worker, map, inspector, tree, playback controls and styles
configs/
  default.toml              baseline parameters
  presets/                  low/mid/high scarcity, parasitic-memes and no-memes
scripts/
  check-parity.sh           native vs. WASM event fingerprint comparison
  sweep-matrix.sh           every milestone preset under the ablation matrix
  parasite-sweep.sh         contagion cost vs. evolved transmissibility
  web.sh                    serve the browser version on http://127.0.0.1:8765
docs/
  design.md                 long-term vision (north star, not spec)
  meme-grammar.md           the symbolic grammar in detail
  assets/                   simulation GIF and stills
  results/                  competition, no-memes and contagion reports
runs/                       per-run artifacts (gitignored except .gitkeep)
specs/001-meme-garden-mvp/  executable spec: spec.md, plan.md, tasks.md, contracts/
.specify/memory/constitution.md   project principles (binding rules)
```

## The 8-phase tick loop in detail

Implemented in `crates/meme-garden-core/src/world.rs::Simulation::step`. Phase order is the determinism contract; reordering changes outputs and breaks the regression test.

1. **`perception_phase` (`world.rs`)**: build a read-only `Perception` per agent, including food on its own cell, adjacent food, neighbors within Chebyshev radius 4, hunger (`energy < 0.5 × starting_energy`) and recent attacks. Neighbors are classified by alliance, kinship and energy. Spatial buckets preserve agent ID order and are rebuilt after actions so transmission and reproduction use post-movement positions.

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

The contract has several tripwires:

- `crates/meme-garden-core/src/world.rs::tests::same_seed_same_metrics` — paired `Simulation` instances with the same seed produce identical event JSON for 100 ticks.
- `crates/meme-garden-core/tests/milestone.rs::rerun_is_bit_identical`: each milestone preset replays to identical events.
- `bash scripts/check-parity.sh` compares native and WebAssembly fingerprints over three 300-step event streams, including innovation. Requires Node and the `wasm32-unknown-unknown` target.
- `meme-garden-web` tests compare frames and lineages after seeking, replaying and branching, including the alternate world's random state.

Win-rates are outcomes, not invariants, so no test pins them. `scripts/sweep-matrix.sh` regenerates them and the null-model column is the sanity check.

## Run artifacts

`run` and `headless` write three files under `runs/<run-id>/`. The default ID is `YYYYMMDD-HHMMSS-<short-name>`. The browser keeps history in memory; `sweep` writes individual outcomes only when given `--per-seed`.

- `config.toml` — resolved seed and settings, including `scarcity.level = "custom"` so replay does not apply scarcity twice.
- `events.jsonl` — line-delimited JSON. First record is `{"kind":"header","schema_version":4,"run_id":"...","core_version":"..."}`. Version 4 includes both parents on births, decision attribution on shares and attacks, and complete rule snapshots for mutation, recombination and experimental innovation.
- `summary.csv` — flat per-tick summary, header first row. Same first columns as the POC's CSV for backward-compatible tooling.

Use a new directory name for `--run-id` and an unused path for `--per-seed`. `RunWriter::finalize` appends any unsampled final aggregate and flushes both streams on normal exit. Forced termination can lose buffered data. `export` refuses to reconstruct a full CSV from sparse or malformed events or replace a differing existing CSV. See the [event contract](specs/001-meme-garden-mvp/contracts/metrics.schema.md).

## Constitution principles (binding)

From [`.specify/memory/constitution.md`](.specify/memory/constitution.md):

- **I. Determinism Is Sacred (NON-NEGOTIABLE)** — every RNG flows through `SimRng`; same `(seed, config)` ⇒ bit-identical metrics.
- **II. Pure Core, Impure Edges** — `meme-garden-core` reads config but writes nothing; the CLI owns file I/O and the TUI.
- **III. Stable Iteration Order**: agents are processed in `AgentId` order or a per-tick permutation from `SimRng`; `HashMap` iteration is banned in the hot path.
- **IV. Symbolic Memes, Not Black Boxes** — memes are bounded `{trigger, target, effect, strength, transmissibility, mutation_rate, cognitive_cost, lineage}`; no LLM or arbitrary-code execution inside `Simulation::step`.
- **V. Metrics-First Experimentation** — every behavioral claim must be answerable from the metrics stream, not from eyeballing the TUI.

PRs that touch the simulator MUST address each principle in the description (even if only to assert "no constitutional impact").

## Tests

To reproduce [CI](.github/workflows/ci.yml) locally, use Rust with rustfmt and Clippy, plus Node.js 22:

```sh
rustup target add wasm32-unknown-unknown
cargo fmt --all --check
cargo check --locked --workspace
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked -p meme-garden-web --target wasm32-unknown-unknown
for file in crates/meme-garden-web/assets/*.js; do node --check "$file"; done
bash scripts/check-parity.sh
```

The workspace includes core invariants, CLI round trips, terminal render tests and browser-state replay tests. The load-bearing ones:

- `world::tests::same_seed_same_metrics`: Principle I gate.
- `crates/meme-garden-core/tests/grammar.rs`: every meme field changes behavior (target, move direction, trust signals, stances, kinship, superinfection).
- `crates/meme-garden-core/tests/milestone.rs`: each ablation removes exactly the path it names, and channels are tracked.
- `crates/meme-garden-core/tests/innovation.rs` and `spatial.rs`: optional inventions, deterministic neighbor order and river crossings.
- `crates/meme-garden-web/src/web.rs`: seeking restores the map, decisions and ancestry; a fork leaves the original random stream untouched.
- `crates/meme-garden-core/tests/accounting.rs`: per-tick counters match the event stream, and `Birth` lists exactly the memes the child holds.
- `crates/meme-garden-ui/src/view.rs` tests: the first screen shows the legend, labeled numbers, plain-language memes, and the feed; picking an agent shows its story; help explains the tick.
- `crates/meme-garden-core/tests/drain_cadence.rs::drain_cadence_does_not_affect_outputs`: draining events on any cadence yields the same stream.
- `crates/meme-garden-core/tests/lineage.rs::every_live_meme_traces_to_a_starter` — lineage closure invariant.
- `crates/meme-garden-core/tests/mutation.rs::mutated_memes_stay_in_enum_ranges` — bounded-mutation invariant.

## What's next

See [Experiments to run next](#experiments-to-run-next) for research questions and the [MVP task list](specs/001-meme-garden-mvp/tasks.md) for the original plan. The browser already supports live rewind and ancestry exploration. Potential follow-ups include:

- LLM-backed implementations of the three AI seams (in a future `meme-garden-ai` crate; `meme-garden-core` stays HTTP-free).
- A lineage-tree visualization pane in the TUI.
- A `replay` subcommand that re-renders a finished run from `events.jsonl` without re-running the simulator.
- A `--compare kindA,kindB` option for `sweep`, so experiments can score kinds other than cooperative and aggressive (see [Experiments to run next](#experiments-to-run-next)).
- Connected-component cultural clusters (currently Jaccard threshold-based).
- Property-based fuzzing of the mutation operator (`proptest`).
- Removing the legacy-config adapter in `config.rs` (deferred from MVP polish; see `tasks.md::T080`).
