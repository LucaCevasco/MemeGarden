use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, ErrorKind, Write};
use std::path::Path;

use anyhow::{anyhow, Context, Result};
use meme_garden_core::{Event, Metrics, Simulation};

/// Writes the three artifacts for a single run:
///   * `config.toml`     — resolved configuration, self-describing.
///   * `events.jsonl`    — line-delimited Event records, header first.
///   * `summary.csv`     — flat per-tick aggregate, header first.
pub struct RunWriter {
    events: BufWriter<File>,
    summary: BufWriter<File>,
    unsampled_final: Option<Metrics>,
}

impl RunWriter {
    pub fn create(run_id: &str, sim: &mut Simulation) -> Result<Self> {
        Self::create_in(Path::new("runs"), run_id, sim)
    }

    fn create_in(runs: &Path, run_id: &str, sim: &mut Simulation) -> Result<Self> {
        if Path::new(run_id).file_name().and_then(|name| name.to_str()) != Some(run_id)
            || run_id.contains(['\\', ':'])
            || run_id.ends_with(['.', ' '])
            || run_id.chars().any(char::is_control)
        {
            return Err(anyhow!("--run-id must be a single directory name"));
        }
        let dir = runs.join(run_id);
        fs::create_dir_all(runs)?;
        fs::create_dir(&dir)
            .with_context(|| format!("creating {} — choose an unused --run-id", dir.display()))?;
        let create = |name| {
            OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(dir.join(name))
        };
        create("config.toml")?.write_all(sim.config().to_toml_string()?.as_bytes())?;
        let mut writer = Self {
            events: BufWriter::new(create("events.jsonl")?),
            summary: BufWriter::new(create("summary.csv")?),
            unsampled_final: None,
        };
        writeln!(writer.summary, "{}", Metrics::csv_header())?;
        sim.emit_header(run_id.to_owned());
        for event in sim.events_drain() {
            writer.write_event(&event)?;
        }
        Ok(writer)
    }

    fn write_event(&mut self, event: &Event) -> Result<()> {
        serde_json::to_writer(&mut self.events, event)?;
        self.events.write_all(b"\n")?;
        Ok(())
    }

    pub fn write_step(&mut self, metrics: &Metrics, events: &[Event]) -> Result<()> {
        let mut sampled = false;
        for event in events {
            self.write_event(event)?;
            sampled |= matches!(event, Event::Tick(_));
        }
        writeln!(self.summary, "{}", metrics.to_csv_row())?;
        self.unsampled_final = (!sampled).then(|| metrics.clone());
        Ok(())
    }

    pub fn finalize(mut self) -> Result<()> {
        if let Some(metrics) = self.unsampled_final.take() {
            self.write_event(&Event::Tick(Box::new(metrics)))?;
        }
        self.events.flush()?;
        self.summary.flush()?;
        let inner = self.events.into_inner()?;
        inner.sync_all()?;
        let inner_s = self.summary.into_inner()?;
        inner_s.sync_all()?;
        Ok(())
    }
}

// ----- export subcommand support -----

pub fn regenerate_summary_csv(run_dir: &Path) -> Result<()> {
    let (history, last_tick) = load_metrics_history(run_dir)?;
    if history.is_empty()
        || history.len() as u64 != last_tick + 1
        || history
            .iter()
            .enumerate()
            .any(|(index, metrics)| metrics.tick != index as u64)
    {
        return Err(anyhow!(
            "cannot regenerate per-tick summary.csv from sampled or incomplete metrics"
        ));
    }
    let target = run_dir.join("summary.csv");
    let temporary = run_dir.join(format!(".summary-{}.tmp", std::process::id()));
    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temporary)?;
    let publish = || -> Result<()> {
        let mut out = BufWriter::new(file);
        writeln!(out, "{}", Metrics::csv_header())?;
        for metrics in history {
            writeln!(out, "{}", metrics.to_csv_row())?;
        }
        out.flush()?;
        out.get_ref().sync_all()?;
        match fs::hard_link(&temporary, &target) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                if fs::read(&target)? != fs::read(&temporary)? {
                    return Err(anyhow!("refusing to overwrite a different summary.csv"));
                }
                Ok(())
            }
            Err(error) => Err(error.into()),
        }
    };
    let result = publish();
    let cleanup = fs::remove_file(temporary);
    result?;
    cleanup?;
    Ok(())
}

/// Validate that every JSONL line is parseable as a known Event kind.
pub fn validate_jsonl(run_dir: &Path) -> Result<()> {
    let count = read_events(run_dir, |_| Ok(()))?;
    println!("ok — {count} records");
    Ok(())
}

fn read_events(
    run_dir: &Path,
    mut visit: impl FnMut(serde_json::Value) -> Result<()>,
) -> Result<u64> {
    let f = File::open(run_dir.join("events.jsonl"))?;
    let reader = BufReader::new(f);
    let mut n = 0u64;
    for (i, line) in reader.lines().enumerate() {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let v: serde_json::Value = serde_json::from_str(&line)
            .with_context(|| format!("line {}: not valid JSON", i + 1))?;
        let kind = v
            .get("kind")
            .and_then(|x| x.as_str())
            .ok_or_else(|| anyhow!("line {}: missing 'kind'", i + 1))?;
        match kind {
            "header" => {
                let version = v["schema_version"].as_u64().unwrap_or_default();
                if !(1..=u64::from(meme_garden_core::EVENT_SCHEMA)).contains(&version) {
                    return Err(anyhow!("unsupported event schema version {version}"));
                }
            }
            "tick" | "birth" | "death" | "transmission" | "share" | "attack" | "innovation"
            | "mutation" | "recombination" | "meme_forgotten" | "meme_replaced" | "extinction"
            | "cluster_snapshot" => {}
            other => return Err(anyhow!("line {}: unknown event kind '{other}'", i + 1)),
        }
        visit(v).with_context(|| format!("line {}", i + 1))?;
        n += 1;
    }
    Ok(n)
}

/// Read `events.jsonl`, rebuild the metrics history, and produce a Markdown
/// summary using the active RunAnalyst (NoopProvider in the MVP).
pub fn summarize_markdown(run_dir: &Path) -> Result<String> {
    use meme_garden_core::ai::{NoopProvider, RunAnalyst};
    use meme_garden_core::LineageGraph;

    let (history, last_event) = load_metrics_history(run_dir)?;
    let last_tick = last_summary_tick(run_dir)?.unwrap_or(0).max(last_event);
    let last = history
        .last()
        .ok_or_else(|| anyhow!("no Tick records in {}", run_dir.display()))?;

    let first = &history[0];
    let pct = |x: f32| x * 100.0;
    let mut s = String::new();
    s.push_str(&format!("# Run summary — {}\n\n", run_dir.display()));
    s.push_str(&format!(
        "- **Length**: {} ticks recorded (tick 0 to {last_tick}).\n",
        last_tick + 1
    ));
    let coverage = if last.tick == last_tick {
        "including the final state"
    } else {
        "final state unavailable in events.jsonl; statistics below end at the last sample"
    };
    s.push_str(&format!(
        "- **Metrics**: {} samples (tick {} to {}), {coverage}.\n",
        history.len(),
        first.tick,
        last.tick
    ));
    s.push_str(&format!(
        "- **Population**: {} agents at the first sample, {} at the last sample. Mean energy at the last sample: {:.1}.\n",
        first.alive, last.alive, last.mean_energy
    ));
    s.push_str(&format!(
        "- **Cooperative meme**: carried by {:.1}% of agents at the first sample, {:.1}% at the last. {:.0}% of current carriers caught it from a neighbor.\n",
        pct(first.meme_prevalence_by_kind.cooperative),
        pct(last.meme_prevalence_by_kind.cooperative),
        pct(last.horizontal_fraction_by_kind.cooperative)
    ));
    s.push_str(&format!(
        "- **Aggressive meme**: carried by {:.1}% at the first sample, {:.1}% at the last. {:.0}% of current carriers caught it from a neighbor.\n",
        pct(first.meme_prevalence_by_kind.aggressive),
        pct(last.meme_prevalence_by_kind.aggressive),
        pct(last.horizontal_fraction_by_kind.aggressive)
    ));
    s.push_str(&format!(
        "- **Hybrids**: {:.1}% of agents carry a meme descended from two fused parents.\n",
        pct(last.hybrid_prevalence)
    ));
    s.push_str(&format!(
        "- **Contagiousness**: cooperative memes {:.3}, aggressive memes {:.3} (starters begin at 0.45). Mean mutation rate {:.3}.\n",
        last.mean_transmissibility_by_kind.cooperative,
        last.mean_transmissibility_by_kind.aggressive,
        last.mean_mutation_rate
    ));
    let (top_kind, top_share) = meme_garden_core::MemeKind::ALL
        .iter()
        .zip(last.meme_prevalence_by_kind.as_array())
        .fold((None, 0.0f32), |best, (k, p)| {
            if p > best.1 {
                (Some(*k), p)
            } else {
                best
            }
        });
    s.push_str(&format!(
        "- **Diversity**: Shannon index {:.3} over meme kinds. The most common kind{} is carried by {:.1}% of agents.\n",
        last.diversity_shannon,
        top_kind.map_or(String::new(), |k| format!(" ({})", k.label())),
        pct(top_share)
    ));
    s.push_str(
        "\nOne run is one draw. To compare memes, run `meme-garden sweep` over many seeds.\n",
    );
    if last.tick == last_tick {
        s.push_str("\n## RunAnalyst\n\n");
        s.push_str(&NoopProvider.summarize(&history, &LineageGraph::new()));
        s.push('\n');
    }
    Ok(s)
}

fn load_metrics_history(run_dir: &Path) -> Result<(Vec<Metrics>, u64)> {
    let mut history = Vec::new();
    let mut last_tick = 0;
    read_events(run_dir, |event| {
        if event["kind"] != "header" {
            let tick = event["tick"].as_u64().context("missing or invalid tick")?;
            tick.checked_add(1).context("tick count overflow")?;
            last_tick = last_tick.max(tick);
            if event["kind"] == "tick" {
                history.push(serde_json::from_value(event)?);
            }
        }
        Ok(())
    })?;
    Ok((history, last_tick))
}

fn last_summary_tick(run_dir: &Path) -> Result<Option<u64>> {
    let file = match File::open(run_dir.join("summary.csv")) {
        Ok(file) => file,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(error.into()),
    };
    let mut last = None;
    for line in BufReader::new(file).lines().skip(1) {
        let line = line?;
        let (tick, _) = line.split_once(',').context("invalid summary.csv row")?;
        let tick = tick.parse::<u64>().context("invalid summary.csv tick")?;
        tick.checked_add(1).context("tick count overflow")?;
        last = Some(tick);
    }
    Ok(last)
}

#[cfg(test)]
mod tests {
    use super::*;
    use meme_garden_core::SimConfig;
    use meme_garden_ui::{App, Key};

    #[test]
    fn timed_and_manual_steps_match_headless_beyond_the_history_window() -> Result<()> {
        let mut config = SimConfig::from_toml_str(include_str!("../../../configs/default.toml"))?;
        config.world.width = 5;
        config.world.height = 5;
        config.agents.count = 8;
        config.run.horizon = 4101;
        config.run.metrics_emit_every = 13;
        config.run.stop_on_extinction = false;
        let directory = tempfile::tempdir()?;
        let interactive = directory.path().join("interactive");
        let headless = directory.path().join("headless");

        let mut sim = Simulation::new(config.clone(), None);
        let mut writer = RunWriter::create_in(&interactive, "example", &mut sim)?;
        let mut app = App::new(sim, 4.0);
        for _ in 0..1025 {
            app.advance_with(1.0, |metrics, events| writer.write_step(metrics, events))?;
        }
        app.handle_key(Key::Char(' '));
        app.handle_key_with(Key::Char('s'), |metrics, events| {
            writer.write_step(metrics, events)
        })?;
        assert_eq!(app.sim.tick, u64::from(config.run.horizon));
        assert!(app.history.len() < config.run.horizon as usize);
        writer.finalize()?;

        let mut sim = Simulation::new(config, None);
        let mut writer = RunWriter::create_in(&headless, "example", &mut sim)?;
        crate::runner::run_to_horizon(&mut sim, &mut writer)?;
        writer.finalize()?;
        for artifact in ["example/events.jsonl", "example/summary.csv"] {
            assert!(fs::read(interactive.join(artifact))? == fs::read(headless.join(artifact))?);
        }
        let events = fs::read_to_string(interactive.join("example/events.jsonl"))?;
        assert!(events.contains(r#""kind":"death""#));
        let csv = fs::read_to_string(interactive.join("example/summary.csv"))?;
        assert_eq!(csv.lines().count(), 4102);
        Ok(())
    }
}
