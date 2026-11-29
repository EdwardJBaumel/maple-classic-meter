use std::env;
use std::process;

use mcm_capture_mock::ForgottenHollowSimulator;
use mcm_core::{
    run_replay_suite, AmmoProfile, Frame, FrameSource, RenderProfile, SessionConfig, SessionEngine,
    SessionStore, StatusRowParser,
};

fn main() {
    let args: Vec<String> = env::args().collect();
    let cmd = args.get(1).map(|s| s.as_str()).unwrap_or("replay");

    match cmd {
        "replay" => cmd_replay(args.iter().any(|a| a == "--json")),
        "inspect" => {
            let Some(path) = args.get(2) else {
                eprintln!("Usage: maple-classic-meter inspect <status_strip.png> [fallback_level]");
                process::exit(2);
            };
            let fallback = args.get(3).and_then(|s| s.parse::<u8>().ok());
            cmd_inspect(path, fallback);
        }
        "demo-session" => {
            let ticks = args
                .get(2)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(180);
            cmd_demo_session(ticks);
        }
        _ => {
            eprintln!("Maple Classic Meter CLI");
            eprintln!("Commands:");
            eprintln!("  replay [--json]                       Run deterministic CV + economics replay suite");
            eprintln!("  inspect <image.png> [fallback_level]  Parse a saved status-row PNG crop");
            eprintln!("  demo-session [seconds]                Simulate Forgotten Hollow grind + SQLite persistence");
            process::exit(1);
        }
    }
}

fn cmd_replay(as_json: bool) {
    let report = run_replay_suite();
    if as_json {
        println!("{}", serde_json::to_string_pretty(&report).unwrap());
    } else {
        println!("=== Maple Classic Meter Deterministic Replay Report ===");
        println!(
            "Accuracy : {}/{} ({:.2}%)",
            report.passed_cases, report.total_cases, report.accuracy_pct
        );
        println!(
            "Latency  : p50={}us | p95={}us | p99={}us | mean={:.1}us",
            report.p50_us, report.p95_us, report.p99_us, report.mean_us
        );
        println!(
            "Econ E2E : +{} EXP | potions={} mesos | ammo={} mesos | skill_heals={}",
            report.end_to_end_exp_gained,
            report.end_to_end_potion_cost,
            report.end_to_end_ammo_cost,
            report.end_to_end_skill_heals
        );
        if !report.failures.is_empty() {
            println!("Failures:");
            for f in &report.failures {
                println!("  - {f}");
            }
        }
    }
    if !report.failures.is_empty() {
        process::exit(1);
    }
}

fn cmd_inspect(path: &str, fallback_level: Option<u8>) {
    let frame = match Frame::load_png(path, 0) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Failed to load PNG '{path}': {e}");
            process::exit(1);
        }
    };
    let parser = StatusRowParser::default();
    let reading = parser.parse(&frame.to_luma(), 0, fallback_level);
    println!("{}", serde_json::to_string_pretty(&reading).unwrap());
}

fn cmd_demo_session(ticks: usize) {
    let mut sim = ForgottenHollowSimulator::new(RenderProfile::Filtered2x);
    let parser = StatusRowParser::default();
    let mut cfg = SessionConfig::default();
    cfg.economics.ammo = AmmoProfile::lucky_seven_kumbi();
    cfg.avg_mob_exp = Some(107.0);
    let mut engine = SessionEngine::new(cfg);
    engine.set_map_name(sim.current_map());
    engine.observe_mesos(sim.current_mesos(), false);

    for t in 0..ticks {
        if let Some((img, ts)) = sim.capture_status_row() {
            let reading = parser.parse(&img, ts, Some(49));
            engine.ingest(&reading);
            if t % 20 == 19 {
                engine.observe_mesos(sim.current_mesos(), false);
            }
        }
    }

    let snap = engine.snapshot();
    println!("=== Maple Classic Meter Demo Session (Forgotten Hollow, {ticks}s @ 2x Filtered) ===");
    println!("Level        : {} ({:.2}%)", snap.level, snap.exp_pct);
    println!(
        "EXP/hr       : {:>10.0} (5m rolling: {:.0})",
        snap.exp_per_hr, snap.rolling_5m_exp_per_hr
    );
    println!("Gross Meso/hr: {:>10.0}", snap.gross_mesos_per_hr);
    println!(
        "Potion/hr    : {:>10.0} ({} HP / {} MP drinks, {} skill heals)",
        snap.potion_cost_per_hr,
        snap.economics.hp_potions_used,
        snap.economics.mp_potions_used,
        snap.economics.skill_heals_detected
    );
    println!(
        "Ammo/Star/hr : {:>10.0} ({} casts)",
        snap.ammo_cost_per_hr, snap.economics.estimated_casts
    );
    println!("Net Mesos/hr : {:>10.0}", snap.net_mesos_per_hr);
    println!(
        "CV Health    : {} valid / {} rejected | last parse {}us | filter={}",
        snap.inspector.valid_frames,
        snap.inspector.rejected_frames,
        snap.inspector.parse_us,
        snap.inspector.filter_mode
    );

    if let Some(run) = engine.finish_and_reset() {
        let store = SessionStore::open_in_memory().unwrap();
        let id = store.insert_run(&run).unwrap();
        println!("Persisted run #{id} to SQLite successfully.");
    }
}
