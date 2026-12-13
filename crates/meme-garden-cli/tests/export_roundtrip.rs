//! Export round-trip: regenerating summary.csv from events.jsonl matches the
//! original byte-for-byte.

use std::fs;
use std::path::Path;
use std::process::Command;

use meme_garden_core::SimConfig;

fn cargo_bin() -> std::path::PathBuf {
    std::path::PathBuf::from(env!("CARGO_BIN_EXE_meme-garden"))
}

fn workspace_root() -> std::path::PathBuf {
    let m = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    m.parent().unwrap().parent().unwrap().to_path_buf()
}

#[test]
fn export_csv_matches_original() {
    let root = workspace_root();
    let bin = cargo_bin();
    let pid = std::process::id();
    let run_id = format!("export-rt-{pid}");

    // Run.
    let status = Command::new(&bin)
        .current_dir(&root)
        .args([
            "headless",
            "--preset",
            "cooperation-vs-selfish-low",
            "--seed",
            "42",
            "--ticks",
            "100",
            "--run-id",
            &run_id,
        ])
        .status()
        .unwrap();
    assert!(status.success());

    let run_dir = root.join("runs").join(&run_id);
    let original_csv = std::fs::read_to_string(run_dir.join("summary.csv")).unwrap();
    fs::remove_file(run_dir.join("summary.csv")).unwrap();

    // Re-emit via export.
    let status = Command::new(&bin)
        .current_dir(&root)
        .args(["export", run_dir.to_str().unwrap(), "--to", "csv"])
        .status()
        .unwrap();
    assert!(status.success());

    let regenerated_csv = std::fs::read_to_string(run_dir.join("summary.csv")).unwrap();
    assert_eq!(original_csv, regenerated_csv);

    // Validate JSONL.
    let status = Command::new(&bin)
        .current_dir(&root)
        .args(["export", run_dir.to_str().unwrap(), "--to", "jsonl"])
        .status()
        .unwrap();
    assert!(status.success());

    // Summary md.
    let output = Command::new(&bin)
        .current_dir(&root)
        .args(["export", run_dir.to_str().unwrap(), "--to", "summary-md"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let s = String::from_utf8(output.stdout).unwrap();
    assert!(s.contains("# Run summary"));
    assert!(s.contains("ticks recorded"));

    let _ = std::fs::remove_dir_all(&run_dir);
}

fn run_with_cadence(temp: &Path, cadence: u32, stop_early: bool) -> std::path::PathBuf {
    let mut config = SimConfig::from_path(workspace_root().join("configs/default.toml")).unwrap();
    config.run.metrics_emit_every = cadence;
    config.run.horizon = 25;
    if stop_early {
        config.run.stop_on_extinction = true;
        config.agents.max_age = 3;
    }
    fs::write(temp.join("input.toml"), config.to_toml_string().unwrap()).unwrap();
    let output = Command::new(cargo_bin())
        .current_dir(temp)
        .args(["headless", "--config", "input.toml", "--run-id", "test"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    temp.join("runs/test")
}

fn analyze(dir: &Path) -> String {
    let output = Command::new(cargo_bin())
        .arg("analyze")
        .arg(dir)
        .output()
        .unwrap();
    assert!(output.status.success(), "{output:?}");
    String::from_utf8(output.stdout).unwrap()
}

fn export_csv(dir: &Path) -> bool {
    Command::new(cargo_bin())
        .arg("export")
        .arg(dir)
        .args(["--to", "csv"])
        .output()
        .unwrap()
        .status
        .success()
}

#[test]
fn sparse_metrics_preserve_the_final_state_and_the_full_csv() {
    let temp = tempfile::tempdir().unwrap();
    let dir = run_with_cadence(temp.path(), 10, false);
    let csv = fs::read_to_string(dir.join("summary.csv")).unwrap();
    assert_eq!(csv.lines().count(), 26);
    let events = fs::read_to_string(dir.join("events.jsonl")).unwrap();
    let samples: Vec<_> = events
        .lines()
        .map(|line| serde_json::from_str::<serde_json::Value>(line).unwrap())
        .filter(|event| event["kind"] == "tick")
        .map(|event| serde_json::from_value::<meme_garden_core::Metrics>(event).unwrap())
        .collect();
    assert_eq!(
        samples
            .iter()
            .map(|metrics| metrics.tick)
            .collect::<Vec<_>>(),
        [0, 10, 20, 24]
    );
    assert_eq!(
        samples.last().unwrap().to_csv_row(),
        csv.lines().last().unwrap()
    );
    let report = analyze(&dir);
    assert!(report.contains("25 ticks recorded"));
    assert!(report.contains("4 samples (tick 0 to 24), including the final state"));
    assert!(report.contains("ran 25 ticks; final alive="));
    assert!(!export_csv(&dir));
    assert_eq!(fs::read_to_string(dir.join("summary.csv")).unwrap(), csv);

    let without_final_sample = events.trim_end().rsplit_once('\n').unwrap().0;
    fs::write(dir.join("events.jsonl"), without_final_sample).unwrap();
    let report = analyze(&dir);
    assert!(report.contains("25 ticks recorded"));
    assert!(report.contains("3 samples (tick 0 to 20), final state unavailable"));
    assert!(!report.contains("final alive="));
}

#[test]
fn early_extinction_reports_the_actual_length_not_the_horizon() {
    let temp = tempfile::tempdir().unwrap();
    let dir = run_with_cadence(temp.path(), 10, true);
    let csv = fs::read_to_string(dir.join("summary.csv")).unwrap();
    let length = csv.lines().count() - 1;
    assert!((2..10).contains(&length));
    let report = analyze(&dir);
    assert!(
        report.contains(&format!("ran {length} ticks; final alive=0")),
        "{report}"
    );
    assert!(report.contains("2 samples"));
}

#[test]
fn csv_export_rejects_future_schemas() {
    let temp = tempfile::tempdir().unwrap();
    let dir = run_with_cadence(temp.path(), 1, false);
    let events = dir.join("events.jsonl");
    let data = fs::read_to_string(&events).unwrap();
    fs::write(
        events,
        data.replacen("\"schema_version\":4", "\"schema_version\":999", 1),
    )
    .unwrap();
    assert!(!export_csv(&dir));
}

#[test]
fn csv_export_never_overwrites_different_data_or_publishes_invalid_input() {
    let temp = tempfile::tempdir().unwrap();
    let dir = run_with_cadence(temp.path(), 1, false);
    let target = dir.join("summary.csv");
    assert!(export_csv(&dir));
    fs::write(&target, "existing data").unwrap();
    assert!(!export_csv(&dir));
    assert_eq!(fs::read_to_string(&target).unwrap(), "existing data");
    let events = dir.join("events.jsonl");
    let mut broken = fs::read_to_string(&events).unwrap();
    broken.push_str("{\"kind\":");
    fs::write(events, broken).unwrap();
    assert!(!export_csv(&dir));
    assert_eq!(fs::read_to_string(&target).unwrap(), "existing data");
    fs::remove_file(&target).unwrap();
    assert!(!export_csv(&dir));
    assert!(!target.exists());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 2);
}
