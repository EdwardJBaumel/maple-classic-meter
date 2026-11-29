#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use mcm_capture_mock::ForgottenHollowSimulator;
use mcm_capture_win::{
    focus_existing_overlay_if_running, WinCaptureConfig, WinRtMapOcr, WindowsCaptureSource,
};
use mcm_core::{
    resolve_map_title, AmmoProfile, CompletedRun, CriticalRecoveryProfile, FrameSource,
    MapChangeGate, MapOcrProvider, MapSummary, RenderProfile, RunState, SessionConfig,
    SessionEngine, SessionSnapshot, SessionStore, StatusRowParser,
};
use tauri::{LogicalSize, Size, State, WebviewWindow};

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
fn update_critical_recovery(
    state: State<'_, AppState>,
    enabled: bool,
    crit_chance: f64,
    avg_heal_hp: f64,
    use_expected_offset_credit: bool,
) -> Result<SessionSnapshot, String> {
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    let mut cfg = eng.config().clone();
    cfg.economics.crit_recovery = CriticalRecoveryProfile {
        enabled,
        crit_chance: crit_chance.clamp(0.0, 1.0),
        avg_heal_hp: avg_heal_hp.max(0.0),
        use_expected_offset_credit,
        ..cfg.economics.crit_recovery
    };
    eng.set_config(cfg);
    Ok(eng.snapshot())
}

#[tauri::command]
fn update_session_settings(
    state: State<'_, AppState>,
    class_name: String,
    party_size: u8,
    no_reset_on_map_change: bool,
    idle_pause_ms: u64,
) -> Result<SessionSnapshot, String> {
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    eng.set_session_options(class_name, party_size, no_reset_on_map_change, idle_pause_ms);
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
fn set_hud_window_mode(window: WebviewWindow, mode: String) -> Result<(), String> {
    let (w, h, decorated) = match mode.as_str() {
        "mini" => (268.0, 48.0, false),
        "bar" => (476.0, 56.0, false),
        "card" => (396.0, 356.0, true),
        _ => (416.0, 640.0, true),
    };
    let _ = window.set_decorations(decorated);
    let _ = window.set_size(Size::Logical(LogicalSize::new(w, h)));
    let _ = window.set_always_on_top(true);
    Ok(())
}

#[tauri::command]
fn set_click_through(window: WebviewWindow, enabled: bool) -> Result<(), String> {
    window
        .set_ignore_cursor_events(enabled)
        .map_err(|e| e.to_string())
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
    // Prevent duplicate-launch WebView2 lock crash (0x800700AA) by focusing existing window.
    if focus_existing_overlay_if_running("Maple Classic Meter") {
        return;
    }

    let mut cfg = SessionConfig::default();
    cfg.economics.ammo = AmmoProfile::lucky_seven_kumbi();
    cfg.avg_mob_exp = Some(107.0);

    let engine = Arc::new(Mutex::new(SessionEngine::new(cfg)));
    let store = Arc::new(Mutex::new(
        SessionStore::open(default_db_path())
            .unwrap_or_else(|_| SessionStore::open_in_memory().expect("in-memory sqlite")),
    ));

    // Use real Windows capture when running on Windows; fall back to simulator on non-Windows.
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
            if using_sim {
                eng.set_map_name("Forgotten Hollow");
                eng.observe_mesos(1_592_500, false);
            } else {
                eng.set_map_name("Detecting map...");
            }
        }

        let loop_start = Instant::now();
        let mut pending_map: Option<(String, u8)> = None;

        loop {
            let now_ms = loop_start.elapsed().as_millis() as u64;

            if let Some((status_roi, ts)) = source.capture_status_row() {
                let fallback_lv = bg_engine
                    .lock()
                    .ok()
                    .map(|e| e.snapshot().level)
                    .filter(|&lv| lv > 1);
                let reading = parser.parse(&status_roi, ts, fallback_lv);
                if let Ok(mut eng) = bg_engine.lock() {
                    eng.ingest(&reading);
                }
            } else if let Ok(mut eng) = bg_engine.lock() {
                eng.tick_idle(now_ms);
            }

            if let Some(minimap_roi) = source.capture_minimap_title() {
                if gate.should_run_ocr(&minimap_roi) {
                    if let Some(ocr) = win_ocr.as_mut() {
                        if let Some(raw) = ocr.read_title(&minimap_roi) {
                            if let Some(matched) = resolve_map_title(&raw) {
                                let accept = if matched.score >= 0.78 {
                                    pending_map = None;
                                    true
                                } else {
                                    match pending_map.as_mut() {
                                        Some((prev, count)) if *prev == matched.name => {
                                            *count += 1;
                                            *count >= 2
                                        }
                                        _ => {
                                            pending_map = Some((matched.name.clone(), 1));
                                            false
                                        }
                                    }
                                };
                                if accept {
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
            }

            let sleep_ms = bg_engine
                .lock()
                .ok()
                .map(|e| match e.snapshot().state {
                    RunState::AutoPaused | RunState::ManuallyPaused => 2_000,
                    _ => 1_000,
                })
                .unwrap_or(1_000);
            thread::sleep(Duration::from_millis(sleep_ms));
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
            update_critical_recovery,
            update_session_settings,
            set_map_name,
            set_hud_window_mode,
            set_click_through,
            list_history,
            map_summaries,
            export_csv,
            is_simulator_mode,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Maple Classic Meter");
}
