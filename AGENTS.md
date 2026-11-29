# AGENTS.md — guidance for AI coding agents working in this repo

This file targets agents other than Claude Code (Codex, Cursor, Aider, etc.). Claude Code has its own file at [`CLAUDE.md`](CLAUDE.md); the substance is the same.

## Repo at a glance

- Rust 2021 workspace.
- `crates/meme-garden-core` — simulation engine (library, no I/O beyond config parsing).
- `crates/meme-garden-ui` — the screen (state, input, ratatui drawing), shared by terminal and browser.
- `crates/meme-garden-cli` — `clap` CLI: crossterm terminal UI and headless runs.
- `crates/meme-garden-web` — the same screen in a browser (ratzilla + trunk, `scripts/web.sh`).
- Current state: every meme field drives behavior, memes record their acquisition channel, transmissibility can evolve against a host cost, and the TUI explains what is happening. Outcome claims come from `meme-garden sweep` (seed ensembles with ablations and 95% intervals).
- Long-term vision: [`docs/design.md`](docs/design.md). The MVP research question is whether cooperative memes survive against selfish ones under scarcity.

## Commands

- `cargo check --workspace`
- `cargo test --workspace` (includes a determinism test)
- `cargo run -p meme-garden-cli -- run --seed 42`
- `cargo run -p meme-garden-cli -- headless --seed 42 --ticks 500`
- `cargo run --release -p meme-garden-cli -- sweep --preset cooperation-vs-selfish-low --seeds 100`
- `cargo run -p meme-garden-cli -- snapshot --preset cooperation-vs-selfish-low --ticks 300`

## Hard rules

1. **Determinism.** All randomness in `meme-garden-core` MUST use `rng::SimRng`. No `thread_rng`, no `SystemTime`, no `Instant` in core. Same seed → identical metrics stream.
2. **No I/O in core** except config parsing. TUI / stdout / env vars belong in the CLI crate.
3. **Stable agent iteration order**: `AgentId` order or a per-tick permutation from `SimRng` (`Simulation::shuffled_indices`). Don't introduce hash-based iteration in the tick loop.
4. **No real AI SDK in core.** `core::ai` ships traits and a `NoopProvider`; real providers go in a separate crate.

## Conventions

- Errors: `thiserror` at library boundaries, `anyhow` in the binary.
- Comments only for non-obvious *why* — never restate what the code does.
- Match `enum`s exhaustively (no wildcard arms on internal enums) so the compiler flags every site when the meme grammar expands.
- One concept per change; no incidental refactors.

## Where to extend

- Symbolic meme grammar (`Trigger` / `Effect` / `Target`): `meme-garden-core/src/meme.rs`.
- Mutation and recombination: `mutation.rs`. Every copy goes through `Simulation::copy_meme` / `acquire_copy` in `world.rs`, and acquisition rules live in `try_acquire`.
- Policy (how traits and memes pick an action): `policy.rs`.
- Experiments and ablations: `experiment.rs`, driven by `meme-garden sweep`.
- AI providers: a new crate that depends on `meme-garden-core` (never the reverse), implementing `ai::MemeNamer` / `ai::RunAnalyst`.
- Visualization additions: `meme-garden-ui/src/view.rs` and `app.rs` (shared by terminal and browser).

See [`CLAUDE.md`](CLAUDE.md) for the same content with a few extra notes specific to Claude Code's tooling.
