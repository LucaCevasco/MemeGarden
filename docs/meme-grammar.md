# The Symbolic Meme Grammar

Memes in Meme Garden are **bounded symbolic structures**, not natural-language
beliefs or arbitrary code. Every meme is a single tuple of small enum-valued
fields plus four `f32` scalars. The simulator never reads strings to decide
behavior; it never invokes an LLM in the tick loop. Constitution Principle IV
is exactly this rule.

## The struct

```rust
struct Meme {
    id: MemeId,                   // unique within a run
    lineage_id: LineageId,        // pointer into LineageGraph
    kind: MemeKind,               // derived from effect, for analytics
    trigger: Trigger,             // when does this meme act?
    target: TargetSelector,       // on whom?
    effect: Effect,               // what does it do?
    strength: f32,                // in [0.0, 1.0], weight of its proposal
    transmissibility: f32,        // in [0.0, 1.0], mutable
    mutation_rate: f32,           // in [0.0, 1.0], per copy
    cognitive_cost: f32,          // per-tick energy drain
    acquired_via: Channel,        // seed, transmission, imitation, inheritance
}
```

A carrier pays `cognitive_cost + cognition.contagion_cost × transmissibility`
per tick for each meme it carries.

## The enums

### `Trigger`: when does this meme act?

- `Hungry`: the carrier's energy is below half its starting energy.
- `NearFood`: at least one adjacent grid cell carries food.
- `NearAlly`: at least one adjacent agent is an ally.
- `NearStranger`: at least one adjacent agent is a stranger.
- `AttackedRecently`: the carrier was attacked within the last 10 ticks.
- `SawAgentGainEnergy`: a high-energy agent is within perception range.

An **ally** is a neighbor the carrier trusts (trust > 0), or one that carries a
meme kind the carrier also carries, unless the carrier distrusts it. Everyone
else is a **stranger**. Shared memes therefore mark an in-group, so a meme can
favor its own carriers.

### `TargetSelector`: on whom?

- `Self_`: reserved for non-neighbor semantics. Mutation samples only the five neighbor selectors.
- `Kin`: parents, children, and siblings (agents sharing a parent).
- `Ally` / `Stranger`: as defined above.
- `HighEnergyAgent`: energy at or above `0.75 × max_energy`.
- `LowEnergyAgent`: energy at or below `0.5 × starting_energy`.

### `Effect`: what does it do?

| Effect | Action | Who it acts on |
|---|---|---|
| `MoveToward` / `MoveAway` | One step toward or away from the target | Nearest selected neighbor in range |
| `Share` | Donate `sharing.share_amount` | Lowest-energy selected neighbor that is adjacent and below `share_threshold` |
| `Attack` | Steal `attack.energy_steal` | Lowest-energy selected neighbor that is adjacent and weaker |
| `Imitate` | Try to adopt one of the target's memes | Highest-energy selected neighbor in range |
| `IncreaseTrust` / `DecreaseTrust` | Change own trust by ±0.2 (`Action::Signal`) | Nearest selected neighbor in range |
| `TransmitMeme` | Stance: multiply adoption odds by `1 + strength` | Recipients the selector picks |
| `RefuseInteraction` | Stance: multiply adoption odds by `1 − strength` | Sources the selector picks |

### `MemeKind`: categorical label for analytics

`Cooperative, Defensive, Imitative, Aggressive, Punitive, Conformist, Mutant`.
Behavior comes from `{trigger, target, effect, strength}`. The kind buckets
metrics, drives conflict resolution, and names memes via `MemeNamer`.

### `Channel`: how did the meme arrive?

`Seed` (placed at tick 0), `Transmission` (pushed by a neighbor), `Imitation`
(pulled from a neighbor), `Inheritance` (from a parent at birth). The first two
are horizontal, cultural spread. Inheritance is the vertical, gene-like path.
`Metrics::horizontal_fraction_by_kind` reports the horizontal share of each
kind's carriers.

## How policy resolution composes memes

Each tick, each agent samples one proposal from a weighted list:

1. The trait and baseline layer proposes Move, Eat (near food), Imitate, and
   Idle for everyone. It proposes Share only for `Generous` agents and Attack
   only for `Aggressive` ones. An agent with neither trait and no memes never
   shares or attacks.
2. Each **active** meme adds one proposal with weight `strength`. A meme is
   active when its strength is positive, its trigger matches, and its target
   selector finds at least one eligible neighbor. Stance effects only need the
   trigger.
3. The sampled proposal picks the action. A meme's proposal also restricts the
   target to the neighbors its selector picks.

The sample is drawn from `SimRng` (the only randomness source).

## Why memes are bounded

- **Determinism**: same seed + same config ⇒ bit-identical metrics.
- **Debuggability**: a meme is a struct you can `dbg!()`. No string parsing.
- **Measurability**: prevalence, transmission rate, mutation events, lineage
  trees, all computed from the struct fields.
- **Cost**: no model calls in the hot loop means a 1000-tick run completes
  in well under a second on a developer laptop.

## How mutation works

Every copy of a meme (transmission, imitation, or inheritance) mutates with
probability `mutation_rate × mutation.rate_scale`. A mutation picks one of six
fields:

- `trigger`, `target`, or `effect` swaps to another variant with probability
  `mutation.enum_swap_probability`.
- `strength` jitters within `±mutation.strength_jitter_max`.
- `transmissibility` jitters within `±mutation.transmissibility_jitter_max`.
- `mutation_rate` jitters within `±mutation.rate_jitter_max`.

Scalars clamp to `[0.0, 1.0]`. `cognitive_cost` stays fixed.

`kind` tracks behavior, not ancestry: it is derived from `effect`
(`share → Cooperative`, `attack → Aggressive`, `move_away → Defensive`,
`imitate → Imitative`, `increase_trust → Conformist`, anything else → `Mutant`).
An `effect` swap re-derives `kind`. A recombinant takes the kind of whichever
parent's `effect` it inherits, so hybrids re-enter conflict resolution.

## How a carrier takes a new meme

`Simulation::try_acquire` is the only entry point:

- **Same kind, same strain**: skipped.
- **Same kind, different strain**: the newcomer displaces the resident with
  probability `transmission.superinfection`. Without this, a carrier is immune
  to every strain of a kind it holds and variants never compete.
- **Conflicting kind** (Cooperative against Aggressive): reject, replace, or
  recombine. `conflict.recombine_share` sets the recombine share, and reject and replace split the rest evenly.
- **Otherwise**: accepted, evicting the oldest meme past `inventory_cap`.

## Reading a meme

`Meme::describe` turns the rule into a sentence, so `share_with_allies` reads
"When an ally is next to it, share energy with an ally." The TUI, the run
summary, and `NoopProvider`'s `MemeNamer` all use it.

## The six starter memes

| Constructor | Kind | Trigger | Target | Effect |
|---|---|---|---|---|
| `share_with_allies` | Cooperative | NearAlly | Ally | Share |
| `avoid_strangers` | Defensive | NearStranger | Stranger | MoveAway |
| `copy_high_energy` | Imitative | SawAgentGainEnergy | HighEnergyAgent | Imitate |
| `attack_low_energy_outsiders` | Aggressive | NearStranger | Stranger | Attack |
| `punish_non_sharers` | Punitive | SawAgentGainEnergy | Stranger | Attack |
| `prefer_same_meme` | Conformist | NearAlly | Ally | IncreaseTrust |

Their initial `transmissibility` is `0.40–0.50`, initial `strength` is
`0.4–0.7`, initial `mutation_rate` is `0.05`, and initial `cognitive_cost` is
small (`0.01–0.03` energy/tick). All numerics live in `crates/meme-garden-core/src/starters.rs`.
