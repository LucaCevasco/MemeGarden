mod export;
mod runner;
mod tui;

use std::path::PathBuf;

use anyhow::{anyhow, Context, Result};
use clap::{ArgGroup, Parser, Subcommand};
use meme_garden_core::{SimConfig, Simulation};

const PRESET_DIR: &str = "configs/presets";

#[derive(Debug, Parser)]
#[command(
    name = "meme-garden",
    version,
    about = "Meme Garden — memetic petri dish"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Debug, Subcommand)]
enum Cmd {
    /// Run the interactive TUI.
    #[command(group = ArgGroup::new("source").required(false).args(["config", "preset"]))]
    Run {
        #[arg(long, default_value = "configs/default.toml")]
        config: PathBuf,
        #[arg(long)]
        preset: Option<String>,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long)]
        run_id: Option<String>,
        /// Initial ticks per second.
        #[arg(long, default_value_t = 10.0)]
        tps: f32,
    },
    /// Run headless and write artifacts under runs/<run-id>/.
    #[command(group = ArgGroup::new("source").required(false).args(["config", "preset"]))]
    Headless {
        #[arg(long, default_value = "configs/default.toml")]
        config: PathBuf,
        #[arg(long)]
        preset: Option<String>,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long)]
        ticks: Option<u32>,
        #[arg(long)]
        run_id: Option<String>,
    },
    /// Compare survival, leads, behavior and founder fitness on matched seeds.
    #[command(group = ArgGroup::new("source").required(false).args(["config", "preset"]))]
    Sweep {
        #[arg(long, default_value = "configs/default.toml")]
        config: PathBuf,
        #[arg(long)]
        preset: Option<String>,
        /// Number of seeds, starting at --seed-start.
        #[arg(long, default_value_t = 100, value_parser = clap::value_parser!(u32).range(1..))]
        seeds: u32,
        #[arg(long, default_value_t = 1)]
        seed_start: u64,
        #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
        ticks: Option<u32>,
        /// Ablation sets to compare, e.g. `none`, `placebo+equal-cost`, `vertical-only`.
        #[arg(
            long,
            value_delimiter = ',',
            default_value = "none,placebo,equal-cost,placebo+equal-cost,vertical-only"
        )]
        ablation: Vec<String>,
        /// Override a config key for every run, e.g. `--set cognition.contagion_cost=0.2`.
        #[arg(long = "set")]
        overrides: Vec<String>,
        /// Create a JSONL file with one record per ablation and seed (never overwrite).
        #[arg(long, value_name = "JSONL")]
        per_seed: Option<PathBuf>,
    },
    /// Print one frame of the TUI as plain text after N ticks (no terminal needed).
    #[command(group = ArgGroup::new("source").required(false).args(["config", "preset"]))]
    Snapshot {
        #[arg(long, default_value = "configs/default.toml")]
        config: PathBuf,
        #[arg(long)]
        preset: Option<String>,
        #[arg(long)]
        seed: Option<u64>,
        #[arg(long, default_value_t = 200)]
        ticks: u32,
        /// Inspect this agent id, as if picked with tab.
        #[arg(long)]
        agent: Option<u32>,
        #[arg(long, default_value_t = 130)]
        width: u16,
        #[arg(long, default_value_t = 46)]
        height: u16,
        /// Show the help overlay.
        #[arg(long)]
        help_overlay: bool,
    },
    /// List shipped preset configs under configs/presets/.
    ListPresets,
    /// Re-emit metrics from a finished run into an alternative shape.
    Export {
        run_dir: PathBuf,
        #[arg(long, value_parser = ["csv", "jsonl", "summary-md"])]
        to: String,
    },
    /// Summarize a finished run with the active RunAnalyst provider.
    Analyze { run_dir: PathBuf },
    /// Translate a natural-language prompt into a SimConfig via ExperimentDesigner.
    Experiment {
        #[command(subcommand)]
        sub: ExperimentCmd,
    },
}

#[derive(Debug, Subcommand)]
enum ExperimentCmd {
    /// Map natural-language to a config. Without a real provider this exits 2.
    Design {
        prompt: String,
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .init();

    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Run {
            config,
            preset,
            seed,
            run_id,
            tps,
        } => run_tui(config, preset, seed, run_id, tps),
        Cmd::Headless {
            config,
            preset,
            seed,
            ticks,
            run_id,
        } => run_headless(config, preset, seed, ticks, run_id),
        Cmd::Sweep {
            config,
            preset,
            seeds,
            seed_start,
            ticks,
            ablation,
            overrides,
            per_seed,
        } => sweep(
            config,
            preset,
            seed_start
                ..=seed_start
                    .checked_add(u64::from(seeds - 1))
                    .context("seed range overflows u64")?,
            ticks,
            &ablation,
            &overrides,
            per_seed,
        ),
        Cmd::Snapshot {
            config,
            preset,
            seed,
            ticks,
            agent,
            width,
            height,
            help_overlay,
        } => {
            let (cfg, short_name) = resolve_config(config, preset)?;
            cfg.validate().with_context(|| "validating config")?;
            let mut app = meme_garden_ui::App::new(Simulation::new(cfg, seed), 10.0);
            app.presets.push((short_name, app.sim.config().clone()));
            for _ in 0..ticks {
                app.step_once();
            }
            if let Some(id) = agent {
                app.select_id(meme_garden_core::AgentId(id));
            }
            app.show_help = help_overlay;
            println!("{}", meme_garden_ui::render_text(&app, width, height));
            Ok(())
        }
        Cmd::ListPresets => list_presets(),
        Cmd::Export { run_dir, to } => export_cmd(run_dir, to),
        Cmd::Analyze { run_dir } => analyze_cmd(run_dir),
        Cmd::Experiment {
            sub: ExperimentCmd::Design { prompt, out },
        } => experiment_design(prompt, out),
    }
}

fn resolve_config(config: PathBuf, preset: Option<String>) -> Result<(SimConfig, String)> {
    let (path, short_name) = if let Some(name) = preset {
        let p = PathBuf::from(PRESET_DIR).join(format!("{name}.toml"));
        if !p.exists() {
            return Err(anyhow!("preset not found: {}", p.display()));
        }
        let stem = name;
        (p, stem)
    } else {
        let stem = config
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("default")
            .to_string();
        (config, stem)
    };
    let cfg = SimConfig::from_path(&path).with_context(|| format!("loading {}", path.display()))?;
    Ok((cfg, short_name))
}

fn run_tui(
    config: PathBuf,
    preset: Option<String>,
    seed: Option<u64>,
    run_id: Option<String>,
    tps: f32,
) -> Result<()> {
    let (cfg, short_name) = resolve_config(config, preset)?;
    cfg.validate().with_context(|| "validating config")?;
    let run_id = run_id.unwrap_or_else(|| runner::default_run_id(&short_name));
    let mut sim = Simulation::new(cfg, seed);
    let mut writer = export::RunWriter::create(&run_id, &mut sim)
        .with_context(|| format!("creating run dir for {run_id}"))?;
    let mut app = meme_garden_ui::App::new(sim, tps);
    app.presets.push((short_name, app.sim.config().clone()));
    app.controls = meme_garden_ui::Controls {
        quit: true,
        mouse: true,
        ..Default::default()
    };
    let result = tui::run(&mut app, &mut writer);
    writer.finalize()?;
    result
}

fn run_headless(
    config: PathBuf,
    preset: Option<String>,
    seed: Option<u64>,
    ticks: Option<u32>,
    run_id: Option<String>,
) -> Result<()> {
    let (mut cfg, short_name) = resolve_config(config, preset)?;
    if let Some(t) = ticks {
        cfg.run.horizon = t;
    }
    cfg.validate().with_context(|| "validating config")?;
    let run_id = run_id.unwrap_or_else(|| runner::default_run_id(&short_name));
    let mut sim = Simulation::new(cfg, seed);
    let mut writer = export::RunWriter::create(&run_id, &mut sim)
        .with_context(|| format!("creating run dir for {run_id}"))?;
    runner::run_to_horizon(&mut sim, &mut writer)?;
    writer.finalize()?;
    eprintln!("wrote runs/{run_id}/");
    Ok(())
}

fn sweep(
    config: PathBuf,
    preset: Option<String>,
    seeds: std::ops::RangeInclusive<u64>,
    ticks: Option<u32>,
    ablations: &[String],
    overrides: &[String],
    per_seed: Option<PathBuf>,
) -> Result<()> {
    use meme_garden_core::experiment::{
        paired_difference, run_seed, Ablation, Ensemble, SeedOutcome,
    };
    use std::io::{BufWriter, Write};

    #[derive(serde::Serialize)]
    struct Record<'a> {
        source: &'a str,
        overrides: &'a [String],
        ablation: &'a str,
        horizon: u32,
        survival_threshold: f32,
        #[serde(flatten)]
        outcome: &'a SeedOutcome,
    }

    let (mut cfg, short_name) = resolve_config(config, preset)?;
    for o in overrides {
        cfg = cfg.with_override(o)?;
    }
    cfg.validate().with_context(|| "validating config")?;
    let horizon = ticks.unwrap_or(cfg.run.horizon);
    let ablations = ablations
        .iter()
        .map(|s| Ablation::parse(s).map_err(|e| anyhow!(e)))
        .collect::<Result<Vec<_>>>()?;
    let seeds: Vec<u64> = seeds.collect();
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get());
    let mut export = per_seed
        .map(|path| {
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
                .map(BufWriter::new)
                .with_context(|| format!("creating {}", path.display()))
        })
        .transpose()?;

    if !overrides.is_empty() {
        println!("overrides: {}", overrides.join(" "));
    }
    println!(
        "{short_name}: {} seeds ({}..={}), horizon {horizon}, survival threshold {}\n",
        seeds.len(),
        seeds[0],
        seeds[seeds.len() - 1],
        cfg.run.survival_threshold,
    );
    println!("| ablation | coop leads | aggr leads | tie | collapse | coop share (95% Wilson) | mean gap | mean alive |");
    println!("|---|---|---|---|---|---|---|---|");
    let mut results = Vec::new();
    for ablation in ablations {
        let chunk = seeds.len().div_ceil(workers).max(1);
        let outcomes: Vec<_> = std::thread::scope(|s| {
            let handles: Vec<_> = seeds
                .chunks(chunk)
                .map(|part| {
                    let cfg = &cfg;
                    s.spawn(move || {
                        part.iter()
                            .map(|&seed| run_seed(cfg, seed, horizon, ablation))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            handles
                .into_iter()
                .flat_map(|h| h.join().expect("sweep worker panicked"))
                .collect()
        });
        let label = ablation.label();
        if let Some(writer) = &mut export {
            for outcome in &outcomes {
                let record = Record {
                    source: &short_name,
                    overrides,
                    ablation: &label,
                    horizon,
                    survival_threshold: cfg.run.survival_threshold,
                    outcome,
                };
                serde_json::to_writer(&mut *writer, &record)?;
                writeln!(writer)?;
            }
            writer.flush()?;
        }
        let summary = Ensemble::from_outcomes(&outcomes);
        let share = summary.cooperative_share().map_or_else(
            || "n/a".to_string(),
            |(estimate, low, high)| format!("{estimate:.3} [{low:.3}, {high:.3}]"),
        );
        println!(
            "| {label} | {} | {} | {} | {} | {share} | {} | {} |",
            summary.cooperative_leads,
            summary.aggressive_leads,
            summary.tie,
            summary.collapse,
            summary.mean_gap,
            summary.mean_alive
        );
        results.push((label, summary, outcomes));
    }
    println!("\n| ablation | kind | >0 carriers | survived | fixed | first extinction (steps) | censored seeds | horiz | trans |");
    println!("|---|---|---|---|---|---|---|---|---|");
    for (label, summary, _) in &results {
        for (name, kind) in [
            ("coop", &summary.cooperative),
            ("aggr", &summary.aggressive),
        ] {
            println!(
                "| {label} | {name} | {} | {} | {} | {} | {} | {} | {} |",
                kind.present,
                kind.survived,
                kind.fixed,
                kind.first_extinction,
                kind.censored_seeds,
                kind.horizontal_fraction,
                kind.transmissibility
            );
        }
    }
    println!("\n| ablation | shares / 1k | meme shares / 1k | attacks / 1k | meme attacks / 1k | mutation rate |");
    println!("|---|---|---|---|---|---|");
    for (label, summary, _) in &results {
        println!(
            "| {label} | {} | {} | {} | {} | {} |",
            summary.shares_per_1k,
            summary.meme_shares_per_1k,
            summary.attacks_per_1k,
            summary.meme_attacks_per_1k,
            summary.mutation_rate
        );
    }
    println!("\n| ablation | starting kind | founders | censored founders | lifespan (steps) | offspring / founder | spreads / founder |");
    println!("|---|---|---|---|---|---|---|");
    for (label, summary, _) in &results {
        for (name, kind) in [
            ("coop", &summary.cooperative),
            ("aggr", &summary.aggressive),
        ] {
            println!(
                "| {label} | {name} | {} | {} | {} | {} | {} |",
                kind.founders, kind.censored_founders, kind.lifespan, kind.offspring, kind.spreads
            );
        }
    }
    if results.len() > 1 {
        println!(
            "\n| left | right | decided pairs | paired coop share difference (left − right) |"
        );
        println!("|---|---|---|---|");
        for (index, (left, _, runs)) in results.iter().enumerate() {
            for (right, _, other) in &results[index + 1..] {
                let difference = paired_difference(runs, other);
                println!("| {left} | {right} | {} | {difference} |", difference.n);
            }
        }
    }
    println!(
        "\nHow to read this:\n\
- Leads compare final carrier counts, not survival. Tie includes both absent; collapse means nobody alive.\n\
- Coop share = coop leads / all leads. Gap = coop − aggr prevalence, excluding collapses.\n\
- Presence, survival and fixation count seeds out of all seeds. Survival needs a carrier and final prevalence ≥ threshold; fixed means every living agent carries it, with at least one alive.\n\
- First extinction averages the first zero after seeding, even if the kind returns. Initially absent kinds are excluded; no loss by horizon is right-censored, not an extinction.\n\
- Horiz = horizontal fraction of final carriers; trans = mean transmissibility of final copies. Mutation rate averages all final copies. Missing kinds/copies are excluded.\n\
- Shares and attacks count executed events per 1,000 agent-steps (sum of agents alive at each step start). Meme columns count the subset selected by a meme proposal.\n\
- Fitness groups founders by starting kind, even if it changes later. Within each seed divide by all founders of that kind; omit empty cohorts. Lifespan is capped at horizon (living founders censored). Each child counts for both parents; spreads count successful horizontal transfers of any kind from those founders, including imitation.\n\
- Paired differences average coop lead indicators (1 or 0) subtracted within seed, only where both runs had a lead.\n\
- ± = approximate 95% normal half-width across equally weighted seeds (n); n/a = undefined. Intervals are not adjusted for multiple comparisons.\n\
- Placebo removes meme strength; equal-cost equalizes starter upkeep; vertical-only blocks horizontal spread."
    );
    Ok(())
}

fn list_presets() -> Result<()> {
    let Ok(read) = std::fs::read_dir(PRESET_DIR) else {
        println!("(no presets directory at {PRESET_DIR})");
        return Ok(());
    };
    let mut entries: Vec<_> = read
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "toml").unwrap_or(false))
        .collect();
    entries.sort_by_key(|e| e.path());
    for entry in entries {
        let path = entry.path();
        let stem = path.file_stem().unwrap().to_string_lossy().to_string();
        let desc = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| {
                s.lines()
                    .next()
                    .filter(|l| l.starts_with("# description:"))
                    .map(|l| l.trim_start_matches("# description:").trim().to_string())
            })
            .unwrap_or_default();
        println!("{stem:<40}  {desc}");
    }
    Ok(())
}

fn export_cmd(run_dir: PathBuf, to: String) -> Result<()> {
    match to.as_str() {
        "csv" => export::regenerate_summary_csv(&run_dir)?,
        "jsonl" => export::validate_jsonl(&run_dir)?,
        "summary-md" => {
            let md = export::summarize_markdown(&run_dir)?;
            println!("{md}");
        }
        other => return Err(anyhow!("unknown export target: {other}")),
    }
    Ok(())
}

fn analyze_cmd(run_dir: PathBuf) -> Result<()> {
    let md = export::summarize_markdown(&run_dir)?;
    println!("{md}");
    Ok(())
}

fn experiment_design(_prompt: String, _out: Option<PathBuf>) -> Result<()> {
    eprintln!("Error: ai provider not configured");
    std::process::exit(2);
}
