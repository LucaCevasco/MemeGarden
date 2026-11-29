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
    /// Run a seed ensemble under each ablation and print win-rates with 95% CIs.
    #[command(group = ArgGroup::new("source").required(false).args(["config", "preset"]))]
    Sweep {
        #[arg(long, default_value = "configs/default.toml")]
        config: PathBuf,
        #[arg(long)]
        preset: Option<String>,
        /// Number of seeds, starting at --seed-start.
        #[arg(long, default_value_t = 100)]
        seeds: u64,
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
        } => sweep(
            config,
            preset,
            seed_start..seed_start + seeds,
            ticks,
            &ablation,
            &overrides,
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
            let (cfg, _) = resolve_config(config, preset)?;
            cfg.validate().with_context(|| "validating config")?;
            let mut app = meme_garden_ui::App::new(Simulation::new(cfg, seed), 10.0);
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
    let (mut cfg, short_name) = resolve_config(config, preset)?;
    cfg.validate().with_context(|| "validating config")?;
    if let Some(s) = seed {
        cfg.run.seed = s;
    }
    let run_id = run_id.unwrap_or_else(|| runner::default_run_id(&short_name));
    let mut writer = export::RunWriter::create(&run_id, &cfg)
        .with_context(|| format!("creating run dir for {run_id}"))?;
    let sim = Simulation::new(cfg.clone(), seed);
    let mut app = meme_garden_ui::App::new(sim, tps);
    app.controls = meme_garden_ui::Controls {
        quit: true,
        ..Default::default()
    };
    // Header line first.
    app.sim.emit_header(run_id.clone());
    let header_events = app.sim.events_drain();
    for e in &header_events {
        writer.write_event(e)?;
    }
    let result = tui::run(&mut app);
    // Persist whatever metrics the TUI accumulated. The TUI discards per-tick
    // events as it runs, so — unlike headless — the JSONL holds only the header
    // and one Tick record per retained metric, not the full birth/death/
    // transmission stream. summary.csv is complete for the retained window.
    for m in &app.history {
        writer.write_summary_row(m)?;
        writer.write_event(&meme_garden_core::Event::Tick(Box::new(m.clone())))?;
    }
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
    cfg.validate().with_context(|| "validating config")?;
    if let Some(s) = seed {
        cfg.run.seed = s;
    }
    if let Some(t) = ticks {
        cfg.run.horizon = t;
    }
    let horizon = cfg.run.horizon;
    let run_id = run_id.unwrap_or_else(|| runner::default_run_id(&short_name));
    let mut writer = export::RunWriter::create(&run_id, &cfg)
        .with_context(|| format!("creating run dir for {run_id}"))?;
    let mut sim = Simulation::new(cfg, seed);
    runner::run_to_horizon(&mut sim, &mut writer, horizon, &run_id)?;
    writer.finalize()?;
    eprintln!("wrote runs/{run_id}/");
    Ok(())
}

fn sweep(
    config: PathBuf,
    preset: Option<String>,
    seeds: std::ops::Range<u64>,
    ticks: Option<u32>,
    ablations: &[String],
    overrides: &[String],
) -> Result<()> {
    use meme_garden_core::experiment::{run_seed, Ablation, Ensemble};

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

    if !overrides.is_empty() {
        println!("overrides: {}", overrides.join(" "));
    }
    println!(
        "{short_name}: {} seeds ({}..={}), horizon {horizon}",
        seeds.len(),
        seeds.first().copied().unwrap_or(0),
        seeds.last().copied().unwrap_or(0)
    );
    println!(
        "| ablation | coop | aggr | tie | collapse | coop share (95% CI) | mean gap | coop horiz | aggr horiz | coop trans | aggr trans | mutation rate | mean alive |"
    );
    println!("|---|---|---|---|---|---|---|---|---|---|---|---|---|");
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
        let e = Ensemble::from_outcomes(&outcomes);
        let (p, lo, hi) = e.cooperative_share();
        println!(
            "| {} | {} | {} | {} | {} | {:.2} [{:.2}, {:.2}] | {:+.3} | {:.2} | {:.2} | {} | {} | {} | {:.1} |",
            ablation.label(),
            e.cooperative,
            e.aggressive,
            e.tie,
            e.collapse,
            p,
            lo,
            hi,
            e.mean_gap,
            e.cooperative_horizontal,
            e.aggressive_horizontal,
            e.cooperative_transmissibility,
            e.aggressive_transmissibility,
            e.mutation_rate,
            e.mean_alive
        );
    }
    println!(
        "\nHow to read this:\n\
- coop / aggr: seeds where that side's meme led among survivors at the horizon.\n\
- tie: both sides equal (usually both extinct). collapse: everyone died.\n\
- coop share: coop / (coop + aggr), with a 95% Wilson interval. 0.50 means no edge.\n\
- mean gap: average of (coop prevalence - aggr prevalence) over surviving seeds.\n\
- horiz: share of each side's carriers that caught the meme from a neighbor.\n\
- trans: mean transmissibility of each side's memes. mutation rate: mean per-copy rate.\n\
  Both show mean ± 95% half-width across seeds.\n\
- Ablations: placebo = memes do nothing; equal-cost = same upkeep for every meme;\n\
  vertical-only = memes pass only from parent to child. placebo+equal-cost is the\n\
  null model and should sit near 0.50."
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
