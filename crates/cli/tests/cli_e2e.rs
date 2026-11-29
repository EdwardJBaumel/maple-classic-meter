use std::process::Command;

use mcm_core::{render_status_fixture, GlyphBank, RenderProfile};

fn cli_bin() -> &'static str {
    env!("CARGO_BIN_EXE_mcm")
}

#[test]
fn cli_replay_json_succeeds_with_100_percent_accuracy() {
    let out = Command::new(cli_bin())
        .args(["replay", "--json"])
        .output()
        .expect("run maple-classic-meter replay");
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );

    let v: serde_json::Value =
        serde_json::from_slice(&out.stdout).expect("valid replay json output");
    assert_eq!(v["accuracy_pct"].as_f64(), Some(100.0));
    assert_eq!(v["failures"].as_array().map(|a| a.len()), Some(0));
    assert!(v["total_cases"].as_u64().unwrap_or(0) >= 24);
}

#[test]
fn cli_inspect_reads_saved_png_fixture_accurately() {
    let bank = GlyphBank::classic_status_default();
    let line = "49 [2450/2500] [680/800] 245,120 [37.41%]";
    let luma = render_status_fixture(&bank, line, RenderProfile::Filtered2x);
    let tmp = std::env::temp_dir().join("mcm_cli_inspect_test.png");
    luma.to_rgba_frame(0).save_png(&tmp).expect("save png");

    let out = Command::new(cli_bin())
        .args(["inspect", tmp.to_str().unwrap(), "49"])
        .output()
        .expect("run maple-classic-meter inspect");
    let _ = std::fs::remove_file(&tmp);

    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).expect("valid inspect json");
    assert_eq!(v["quality"].as_str(), Some("Valid"));
    assert_eq!(v["level"].as_u64(), Some(49));
    assert_eq!(v["hp"].as_u64(), Some(2450));
    assert_eq!(v["mp"].as_u64(), Some(680));
    assert_eq!(v["exp"].as_u64(), Some(245_120));
}

#[test]
fn cli_demo_session_and_error_exit_codes_work() {
    let demo = Command::new(cli_bin())
        .args(["demo-session", "30"])
        .output()
        .expect("run demo-session");
    assert!(demo.status.success());
    let stdout = String::from_utf8_lossy(&demo.stdout);
    assert!(stdout.contains("Forgotten Hollow"));
    assert!(stdout.contains("Persisted run #1 to SQLite successfully."));

    // Missing file on inspect should fail cleanly with non-zero exit code
    let bad = Command::new(cli_bin())
        .args(["inspect", "/nonexistent/path/missing.png"])
        .output()
        .expect("run bad inspect");
    assert!(!bad.status.success());
}
