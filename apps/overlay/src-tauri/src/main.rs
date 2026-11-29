#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

use mcm_capture_mock::ForgottenHollowSimulator;
use mcm_capture_win::{WinCaptureConfig, WinRtMapOcr, WindowsCaptureSource};
use mcm_core::{
    match_classic_map, AmmoProfile, CompletedRun, FrameSource, MapChangeGate, MapOcrProvider,
    MapSummary, RenderProfile, SessionConfig, SessionEngine, SessionSnapshot, SessionStore,
    StatusRowParser,
};
use tauri::State;

struct AppState {
    engine: Arc<Mutex<SessionEngine>>,
    store: Arc<Mutex<SessionStore>>,
    simulator_mode: Arc<Mutex<bool>>,
}

#[tauri::command]
fn get_snapshot(state: State<'_, AppState>) -> Result<SessionSnapshot, String> {
    let eng = state.engine.lock().map_err(|e| e.to_string())?;
    Ok(eng.snapshot())
}

#[tauri::command]
fn toggle_pause(state: State<'_, AppState>) -> Result<SessionSnapshot, String> {
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    eng.toggle_manual_pause();
    Ok(eng.snapshot())
}

#[tauri::command]
fn reset_session(state: State<'_, AppState>) -> Result<SessionSnapshot, String> {
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    if let Some(run) = eng.finish_and_reset() {
        if let Ok(store) = state.store.lock() {
            let _ = store.insert_run(&run);
        }
    }
    Ok(eng.snapshot())
}

#[tauri::command]
fn update_ammo_profile(
    state: State<'_, AppState>,
    enabled: bool,
    skill_name: String,
    mp_per_cast: u32,
    mesos_per_cast: f64,
    refund_rate: f64,
) -> Result<SessionSnapshot, String> {
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    let mut cfg = eng.config().clone();
    cfg.economics.ammo = AmmoProfile {
        enabled,
        skill_name,
        mp_per_cast: mp_per_cast.max(1),
        mesos_per_cast: mesos_per_cast.max(0.0),
        refund_rate: refund_rate.clamp(0.0, 0.9),
        max_casts_per_tick: 8,
    };
    eng.set_config(cfg);
    Ok(eng.snapshot())
}

#[tauri::command]
fn set_map_name(state: State<'_, AppState>, map_name: String) -> Result<SessionSnapshot, String> {
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    if let Some(run) = eng.set_map_name(map_name) {
        if let Ok(store) = state.store.lock() {
            let _ = store.insert_run(&run);
        }
    }
    Ok(eng.snapshot())
}

#[tauri::command]
fn list_history(state: State<'_, AppState>) -> Result<Vec<CompletedRun>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.list_runs(100).map_err(|e| e.to_string())
}

#[tauri::command]
fn map_summaries(state: State<'_, AppState>) -> Result<Vec<MapSummary>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.map_summaries().map_err(|e| e.to_string())
}

#[tauri::command]
fn export_csv(state: State<'_, AppState>) -> Result<String, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.export_csv().map_err(|e| e.to_string())
}

#[tauri::command]
fn is_simulator_mode(state: State<'_, AppState>) -> Result<bool, String> {
    let sim = state.simulator_mode.lock().map_err(|e| e.to_string())?;
    Ok(*sim)
}

fn default_db_path() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("MapleClassicMeter");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("sessions.db")
}

fn main() {
    let mut cfg = SessionConfig::default();
    cfg.economics.ammo = AmmoProfile::lucky_seven_kumbi();
    cfg.avg_mob_exp = Some(107.0);

    let engine = Arc::new(Mutex::new(SessionEngine::new(cfg)));
    let store = Arc::new(Mutex::new(
        SessionStore::open(default_db_path())
            .unwrap_or_else(|_| SessionStore::open_in_memory().expect("in-memory sqlite")),
    ));

    // Use real Windows capture when running on Windows with MapleStory open;
    // gracefully fall back to the deterministic Forgotten Hollow simulator otherwise.
    let win_capture = WindowsCaptureSource::new(WinCaptureConfig::default()).ok();
    let using_sim = win_capture.is_none();
    let simulator_mode = Arc::new(Mutex::new(using_sim));

    let bg_engine = Arc::clone(&engine);
    let bg_store = Arc::clone(&store);
    thread::spawn(move || {
        let parser = StatusRowParser::default();
        let mut gate = MapChangeGate::default();
        let mut win_ocr = WinRtMapOcr::new().ok();
        let mut source: Box<dyn FrameSource> = match win_capture {
            Some(win) => Box::new(win),
            None => Box::new(ForgottenHollowSimulator::new(RenderProfile::Filtered2x)),
        };

        if let Ok(mut eng) = bg_engine.lock() {
            eng.set_map_name("Forgotten Hollow");
            eng.observe_mesos(1_592_500, false);
        }

        loop {
            if let Some((status_roi, ts)) = source.capture_status_row() {
                let fallback_lv = bg_engine.lock().ok().map(|e| e.snapshot().level);
                let reading = parser.parse(&status_roi, ts, fallback_lv);
                if let Ok(mut eng) = bg_engine.lock() {
                    eng.ingest(&reading);
                }
            }

            if let Some(minimap_roi) = source.capture_minimap_title() {
                if gate.should_run_ocr(&minimap_roi) {
                    if let Some(ocr) = win_ocr.as_mut() {
                        if let Some(raw) = ocr.read_title(&minimap_roi) {
                            if let Some(matched) = match_classic_map(&raw) {
                                if let Ok(mut eng) = bg_engine.lock() {
                                    if let Some(run) = eng.set_map_name(matched.name) {
                                        if let Ok(st) = bg_store.lock() {
                                            let _ = st.insert_run(&run);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            thread::sleep(Duration::from_millis(1_000));
        }
    });

    tauri::Builder::default()
        .manage(AppState {
            engine,
            store,
            simulator_mode,
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            toggle_pause,
            reset_session,
            update_ammo_profile,
            set_map_name,
            list_history,
            map_summaries,
            export_csv,
            is_simulator_mode,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Maple Classic Meter");
}
