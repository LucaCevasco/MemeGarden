# Contract — Metrics Output Schema

A run writes three artifacts under `runs/<YYYYMMDD-HHMMSS>-<short-name>/`:

1. `config.toml` — the resolved configuration after scarcity transform and any
   adaptation; byte-identical to what the simulator actually used.
2. `events.jsonl` — newline-delimited JSON records (per-tick aggregate + events).
3. `summary.csv` — flat per-tick summary, suitable for spreadsheet inspection.

## `events.jsonl`

Each line is one record. Records are discriminated by a `"kind"` field. Examples below show selected fields; the full serialized types are in `crates/meme-garden-core/src/metrics.rs`.

### Per-tick aggregate record (`kind: "tick"`)

```json
{
  "kind": "tick",
  "tick": 0,
  "alive": 120,
  "food_count": 324,
  "population_by_trait": { "generous": 42, "cautious": 24, "aggressive": 24, "conformist": 30 },
  "meme_count": 60,
  "meme_prevalence_by_kind": {
    "cooperative": 0.50,
    "defensive": 0.0,
    "imitative": 0.0,
    "aggressive": 0.50,
    "punitive": 0.0,
    "conformist": 0.0,
    "mutant": 0.0
  },
  "diversity_shannon": 1.0,
  "dominance_top1_fraction": 0.50,
  "mean_energy": 25.0,
  "mean_age": 0.0,
  "transmissions_this_tick": 0,
  "mutations_this_tick": 0,
  "deaths_this_tick": 0,
  "births_this_tick": 0
}
```

Emitted every `run.metrics_emit_every` ticks (default every tick), starting at tick 0. On normal shutdown the CLI appends the last aggregate if not already sampled.

### Event records (between tick records)

Birth:

```json
{ "kind": "birth", "tick": 73, "child": 121, "parent": 17, "other_parent": 19, "inherited": [4, 12] }
```

Death:

```json
{ "kind": "death", "tick": 88, "agent": 17, "cause": "starvation" }
```

Transmission:

```json
{ "kind": "transmission", "tick": 12, "from": 4, "to": 21, "meme": 4, "channel": "transmission" }
{ "kind": "share", "tick": 12, "from": 4, "to": 9, "given": 3.0, "received": 4.5 }
{ "kind": "attack", "tick": 12, "attacker": 7, "victim": 9, "stolen": 4.0, "retaliated": true }
```

Mutation:

```json
{ "kind": "mutation", "tick": 12, "parent_meme": 4, "child_meme": 91, "field": "strength" }
```

Recombination:

```json
{ "kind": "recombination", "tick": 200, "parents": [4, 17], "child_meme": 145 }
```

Meme forgotten (inventory overflow):

```json
{ "kind": "meme_forgotten", "tick": 305, "agent": 21, "meme": 4 }
```

Extinction:

```json
{ "kind": "extinction", "tick": 612, "scope": "all_memes" }
```

Valid `scope` values: `"population"`, `"all_memes"`, `{"single_meme": <MemeId>}`.

Cluster snapshot (every `cluster_snapshot_every` ticks):

```json
{
  "kind": "cluster_snapshot",
  "tick": 50,
  "clusters": [
    { "id": 0, "members": [4, 7, 12, 21] },
    { "id": 1, "members": [17, 33] }
  ]
}
```

## Ordering guarantees

Group records by their zero-based `tick`, not by the next aggregate. A tick can lack a sampled aggregate and a cluster snapshot can follow the aggregate. A retained mutation or innovation precedes a fusion consuming it. Browser step numbers count completed ticks, so event tick 0 appears in step 1.

## `summary.csv`

Header:

```csv
tick,alive,food_count,meme_count,prevalence_cooperative,prevalence_defensive,prevalence_imitative,prevalence_aggressive,prevalence_punitive,prevalence_conformist,prevalence_mutant,horizontal_cooperative,horizontal_defensive,horizontal_imitative,horizontal_aggressive,horizontal_punitive,horizontal_conformist,horizontal_mutant,transmissibility_cooperative,transmissibility_defensive,transmissibility_imitative,transmissibility_aggressive,transmissibility_punitive,transmissibility_conformist,transmissibility_mutant,mean_mutation_rate,hybrid_prevalence,hybrid_cooperative_fraction,diversity_shannon,dominance_top1,mean_energy,mean_age,transmissions,mutations,births,deaths
```

One row per executed tick, independent of JSONL sampling. Floats formatted with 4 decimal places for prevalence /
fractions, 3 for energy, integers for counts. Backwards-compatible note: the first
columns (`tick,alive,food_count,...`) include the POC's existing summary fields so
existing tooling keeps working.

## Self-describing requirement (FR-020)

The run directory MUST contain a `config.toml` byte-identical to what the simulator
consumed for that run. Tools that read `events.jsonl` can locate `config.toml` by
walking up from the events file. The `events.jsonl` itself does NOT embed the config —
embedding would make the file large and prone to drift if hand-edited.

## Versioning

The first line of `events.jsonl` MUST be a header record:

```json
{ "kind": "header", "schema_version": 4, "run_id": "20260519-103045-cooperation-vs-selfish-low", "core_version": "0.1.0" }
```

Version 4 adds `other_parent` to `birth` and a `decision` object to executed `share` and `attack` events. A decision records the action, stance, winning source (`"baseline"`, `{"trait":"generous"}` or `{"meme":4}` for example), and probabilities `probability` and `without_memes` for that action category with and without meme proposals. The meme identifier here is the individual copy, not a grouped variant ID.

`mutation` and `recombination` include `variant` (the complete newly created `Meme`). `parent_meme` references the source copy. Experimental `innovation` records contain `tick`, `agent` and `variant`; the new rule is a parentless lineage root. Default CLI runs do not enable invention.

Version 3 added `share` and `attack` events and the `mean_mutation_rate` field. Version 2 added `channel` (`transmission` or `imitation`) to `transmission` events, and the `horizontal_*` and `transmissibility_*` fields to tick records and `summary.csv`.

A reader that sees `schema_version > N` (where N is its supported version) MUST refuse
to load the file with a clear error. `schema_version` bumps follow the same MAJOR/MINOR
discipline as the constitution: additive fields → MINOR; removed/renamed/typed-changed
fields → MAJOR.
