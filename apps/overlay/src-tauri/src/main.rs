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
    extract_mesos_from_ocr_text, is_town_map, parse_ocr_status_reading, resolve_map_title,
    AmmoProfile, CompletedRun, CriticalRecoveryProfile, FrameSource, LumaImage, MapChangeGate,
    MapOcrProvider, MapSummary, ReadQuality, RenderProfile, RunState, SessionConfig,
    SessionEngine, SessionSnapshot, SessionStore, SkillBenefitsProfile, StatusRowParser,
};
use serde::{Deserialize, Serialize};
use tauri::{LogicalSize, Size, State, WebviewWindow};

const SETTINGS_KEY: &str = "mcm_settings_v2";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedSettings {
    ammo: AmmoProfile,
    crit_recovery: CriticalRecoveryProfile,
    #[serde(default)]
    skill_benefits: SkillBenefitsProfile,
    class_name: String,
    party_size: u8,
    #[serde(default = "default_true")]
    auto_detect_party: bool,
    no_reset_on_map_change: bool,
    idle_pause_ms: u64,
    #[serde(default = "default_opacity")]
    hud_opacity: u8,
    #[serde(default)]
    dev_mode: bool,
}

fn default_true() -> bool {
    true
}

fn default_opacity() -> u8 {
    100
}

impl Default for PersistedSettings {
    fn default() -> Self {
        Self {
            ammo: AmmoProfile::lucky_seven_kumbi(),
            crit_recovery: CriticalRecoveryProfile::classic_thief_default(),
            skill_benefits: SkillBenefitsProfile::default(),
            class_name: "Night Walker".to_string(),
            party_size: 1,
            auto_detect_party: true,
            no_reset_on_map_change: false,
            idle_pause_ms: 15_000,
            hud_opacity: 100,
            dev_mode: false,
        }
    }
}

struct CaptureBuffers {
    last_status_roi: Option<LumaImage>,
    last_minimap_roi: Option<LumaImage>,
    pending_full_snapshot: bool,
    pending_meso_scan: bool,
    last_meso_status: String,
    last_snapshot_path: Option<String>,
}

struct AppState {
    engine: Arc<Mutex<SessionEngine>>,
    store: Arc<Mutex<SessionStore>>,
    settings: Arc<Mutex<PersistedSettings>>,
    buffers: Arc<Mutex<CaptureBuffers>>,
    simulator_mode: Arc<Mutex<bool>>,
}

fn persist_settings(state: &State<'_, AppState>, cfg: &PersistedSettings) {
    if let Ok(store) = state.store.lock() {
        let _ = store.save_setting(SETTINGS_KEY, cfg);
    }
}

fn apply_settings_to_engine(eng: &mut SessionEngine, s: &PersistedSettings) {
    let mut cfg = eng.config().clone();
    cfg.economics.ammo = s.ammo.clone();
    cfg.economics.crit_recovery = s.crit_recovery.clone();
    cfg.economics.skill_benefits = s.skill_benefits.clone();
    cfg.class_name = s.class_name.clone();
    cfg.party_size = s.party_size.clamp(1, 6);
    cfg.auto_detect_party = s.auto_detect_party;
    cfg.no_reset_on_map_change = s.no_reset_on_map_change;
    cfg.idle_pause_ms = s.idle_pause_ms;
    eng.set_config(cfg);
}

#[tauri::command]
fn get_snapshot(state: State<'_, AppState>) -> Result<SessionSnapshot, String> {
    let eng = state.engine.lock().map_err(|e| e.to_string())?;
    Ok(eng.snapshot())
}

#[tauri::command]
fn get_settings(state: State<'_, AppState>) -> Result<PersistedSettings, String> {
    let s = state.settings.lock().map_err(|e| e.to_string())?;
    Ok(s.clone())
}

#[tauri::command]
fn set_dev_mode(state: State<'_, AppState>, enabled: bool) -> Result<bool, String> {
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.dev_mode = enabled;
        s.clone()
    };
    persist_settings(&state, &updated);
    Ok(updated.dev_mode)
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
            if let Ok(runs) = store.list_runs(500) {
                eng.diagnostics_mut().saved_runs_count = runs.len();
            }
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
    let ammo = AmmoProfile {
        enabled,
        skill_name,
        mp_per_cast: mp_per_cast.max(1),
        mesos_per_cast: mesos_per_cast.max(0.0),
        refund_rate: refund_rate.clamp(0.0, 0.9),
        max_casts_per_tick: 8,
    };
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.ammo = ammo;
        s.clone()
    };
    persist_settings(&state, &updated);
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    apply_settings_to_engine(&mut eng, &updated);
    Ok(eng.snapshot())
}

#[tauri::command]
fn update_critical_recovery(
    state: State<'_, AppState>,
    enabled: bool,
    crit_chance: f64,
    hits_per_cast: f64,
    proc_chance: f64,
    avg_heal_hp: f64,
    use_expected_offset_credit: bool,
) -> Result<SessionSnapshot, String> {
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.crit_recovery = CriticalRecoveryProfile {
            enabled,
            crit_chance: crit_chance.clamp(0.0, 1.0),
            hits_per_cast: hits_per_cast.clamp(1.0, 6.0),
            proc_chance: proc_chance.clamp(0.0, 1.0),
            avg_heal_hp: avg_heal_hp.max(0.0),
            use_expected_offset_credit,
        };
        s.clone()
    };
    persist_settings(&state, &updated);
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    apply_settings_to_engine(&mut eng, &updated);
    Ok(eng.snapshot())
}

#[tauri::command]
fn update_skill_benefits(
    state: State<'_, AppState>,
    crit_damage_mult: f64,
    drain_hp_per_cast: f64,
    mp_eater_enabled: bool,
    mp_eater_max_restore: u32,
    cleric_heal_enabled: bool,
    magic_guard_enabled: bool,
) -> Result<SessionSnapshot, String> {
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.skill_benefits = SkillBenefitsProfile {
            crit_damage_mult: crit_damage_mult.clamp(1.0, 3.0),
            drain_hp_per_cast: drain_hp_per_cast.max(0.0),
            mp_eater_enabled: mp_eater_enabled && mp_eater_max_restore > 0,
            mp_eater_max_restore: mp_eater_max_restore.min(5_000),
            cleric_heal_enabled,
            magic_guard_enabled,
        };
        s.clone()
    };
    persist_settings(&state, &updated);
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    apply_settings_to_engine(&mut eng, &updated);
    Ok(eng.snapshot())
}

#[tauri::command]
fn update_session_settings(
    state: State<'_, AppState>,
    class_name: String,
    party_size: u8,
    auto_detect_party: bool,
    no_reset_on_map_change: bool,
    idle_pause_ms: u64,
    hud_opacity: Option<u8>,
) -> Result<SessionSnapshot, String> {
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        let trimmed = class_name.trim();
        if !trimmed.is_empty() {
            s.class_name = trimmed.to_string();
        }
        s.party_size = party_size.clamp(1, 6);
        s.auto_detect_party = auto_detect_party;
        s.no_reset_on_map_change = no_reset_on_map_change;
        s.idle_pause_ms = idle_pause_ms;
        if let Some(op) = hud_opacity {
            s.hud_opacity = op.clamp(45, 100);
        }
        s.clone()
    };
    persist_settings(&state, &updated);
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    eng.set_session_options(
        updated.class_name,
        updated.party_size,
        updated.auto_detect_party,
        updated.no_reset_on_map_change,
        updated.idle_pause_ms,
    );
    Ok(eng.snapshot())
}

#[tauri::command]
fn set_map_name(state: State<'_, AppState>, map_name: String) -> Result<SessionSnapshot, String> {
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    if let Some(run) = eng.set_map_name(map_name) {
        if let Ok(store) = state.store.lock() {
            let _ = store.insert_run(&run);
            if let Ok(runs) = store.list_runs(500) {
                eng.diagnostics_mut().saved_runs_count = runs.len();
            }
        }
    }
    Ok(eng.snapshot())
}

#[tauri::command]
fn snapshot_inventory_mesos(state: State<'_, AppState>) -> Result<String, String> {
    let mut bufs = state.buffers.lock().map_err(|e| e.to_string())?;
    bufs.pending_meso_scan = true;
    Ok(if bufs.last_meso_status.is_empty() {
        "Scanning open Inventory (I) for MESO balance...".to_string()
    } else {
        format!("Scanning... (last: {})", bufs.last_meso_status)
    })
}

#[tauri::command]
fn save_calibration_snapshot(state: State<'_, AppState>) -> Result<String, String> {
    let dir = calibration_dir();
    let _ = std::fs::create_dir_all(&dir);
    let mut saved = Vec::new();
    {
        let mut bufs = state.buffers.lock().map_err(|e| e.to_string())?;
        bufs.pending_full_snapshot = true;
        if let Some(ref status) = bufs.last_status_roi {
            let p = dir.join("status_roi.png");
            if status.save_png(&p).is_ok() {
                saved.push(p.display().to_string());
            }
        }
        if let Some(ref mm) = bufs.last_minimap_roi {
            let p = dir.join("minimap_roi.png");
            if mm.save_png(&p).is_ok() {
                saved.push(p.display().to_string());
            }
        }
        bufs.last_snapshot_path = Some(dir.display().to_string());
    }
    if saved.is_empty() {
        Ok(format!(
            "Queued full capture to {} (waiting for next MapleStory frame)",
            dir.display()
        ))
    } else {
        Ok(format!("Saved to {}", dir.display()))
    }
}

#[tauri::command]
fn set_hud_window_mode(window: WebviewWindow, mode: String) -> Result<(), String> {
    let (w, h, decorated) = match mode.as_str() {
        "mini" => (268.0, 48.0, false),
        "bar" => (476.0, 56.0, false),
        "card" => (408.0, 408.0, true),
        _ => (436.0, 740.0, true),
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

fn app_data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .or_else(|| std::env::var_os("HOME"))
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("MapleClassicMeter");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn calibration_dir() -> PathBuf {
    let repo_frames = PathBuf::from(r"C:\Projects\MCM\tests\frames");
    if repo_frames.parent().map(|p| p.exists()).unwrap_or(false) {
        return repo_frames;
    }
    app_data_dir().join("calibration")
}

fn default_db_path() -> PathBuf {
    app_data_dir().join("sessions.db")
}

fn main() {
    // Prevent duplicate-launch WebView2 lock crash (0x800700AA) by focusing existing window.
    if focus_existing_overlay_if_running("Maple Classic Meter") {
        return;
    }

    let (store_inst, sqlite_on_disk) = match SessionStore::open(default_db_path()) {
        Ok(s) => (s, true),
        Err(_) => (
            SessionStore::open_in_memory().expect("in-memory sqlite"),
            false,
        ),
    };
    let initial_runs = store_inst.list_runs(500).map(|r| r.len()).unwrap_or(0);
    let loaded_settings: PersistedSettings = store_inst
        .load_setting(SETTINGS_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();

    let win_capture = WindowsCaptureSource::new(WinCaptureConfig::default()).ok();
    let using_sim = win_capture.is_none();

    let mut cfg = SessionConfig::default();
    cfg.avg_mob_exp = Some(107.0);
    if !using_sim {
        // Guard against random single-frame OCR misreads inflating EXP/hr in live mode.
        cfg.max_unconfirmed_exp_jump = Some(25_000);
    }

    let mut eng_inst = SessionEngine::new(cfg);
    apply_settings_to_engine(&mut eng_inst, &loaded_settings);

    let engine = Arc::new(Mutex::new(eng_inst));
    let store = Arc::new(Mutex::new(store_inst));
    let settings = Arc::new(Mutex::new(loaded_settings));
    let buffers = Arc::new(Mutex::new(CaptureBuffers {
        last_status_roi: None,
        last_minimap_roi: None,
        pending_full_snapshot: false,
        pending_meso_scan: false,
        last_meso_status: String::new(),
        last_snapshot_path: None,
    }));
    let simulator_mode = Arc::new(Mutex::new(using_sim));

    let bg_engine = Arc::clone(&engine);
    let bg_store = Arc::clone(&store);
    let bg_buffers = Arc::clone(&buffers);
    thread::spawn(move || {
        let parser = StatusRowParser::default();
        let mut gate = MapChangeGate::default();
        let mut status_ocr_gate = MapChangeGate::new(1);
        let mut win_ocr = WinRtMapOcr::new().ok();
        let ocr_ready = win_ocr
            .as_ref()
            .map(|o| o.is_engine_available())
            .unwrap_or(false);
        let mut source: Box<dyn FrameSource> = match win_capture {
            Some(win) => Box::new(win),
            None => Box::new(ForgottenHollowSimulator::new(RenderProfile::Filtered2x)),
        };

        if let Ok(mut eng) = bg_engine.lock() {
            {
                let d = eng.diagnostics_mut();
                d.capture_backend = if using_sim {
                    "Simulator".to_string()
                } else {
                    "Win32 Live".to_string()
                };
                d.capture_method = if using_sim {
                    "Mock".to_string()
                } else {
                    "Waiting".to_string()
                };
                d.ocr_available = ocr_ready;
                d.hud_parser_source = "Waiting".to_string();
                d.sqlite_ok = sqlite_on_disk;
                d.saved_runs_count = initial_runs;
            }
            if using_sim {
                eng.set_map_name("Forgotten Hollow");
                eng.observe_mesos(1_592_500, false);
            } else {
                eng.set_map_name("Detecting map...");
            }
        }

        let loop_start = Instant::now();
        let mut pending_map: Option<(String, u8)> = None;
        let mut tick_count: u64 = 0;

        loop {
            tick_count = tick_count.wrapping_add(1);
            let now_ms = loop_start.elapsed().as_millis() as u64;
            let win_title = source.window_title();

            if let Some((status_roi, ts)) = source.capture_status_row() {
                let fallback_lv = bg_engine
                    .lock()
                    .ok()
                    .map(|e| e.snapshot().level)
                    .filter(|&lv| lv > 1);
                let mut reading = parser.parse(&status_roi, ts, fallback_lv);
                let mut parser_src = if reading.quality != ReadQuality::Rejected {
                    "GlyphBank"
                } else {
                    "Waiting"
                };
                if reading.quality != ReadQuality::Valid
                    && status_ocr_gate.should_run_ocr(&status_roi)
                {
                    if let Some(ocr) = win_ocr.as_mut() {
                        let ocr_t0 = Instant::now();
                        if let Some(raw_hud) = ocr.read_hud_mask(&status_roi) {
                            let ocr_us = ocr_t0.elapsed().as_micros() as u64;
                            let ocr_read =
                                parse_ocr_status_reading(&raw_hud, ts, ocr_us, fallback_lv);
                            if ocr_read.quality != ReadQuality::Rejected {
                                reading = ocr_read;
                                parser_src = "WinRT HUD Mask";
                            }
                        }
                    }
                }
                if let Ok(mut eng) = bg_engine.lock() {
                    {
                        let d = eng.diagnostics_mut();
                        d.window_attached = true;
                        d.capture_method = source.capture_method_label().to_string();
                        d.hud_parser_source = parser_src.to_string();
                        d.status_roi_size = Some((status_roi.width, status_roi.height));
                    }
                    eng.set_roi_preview(&status_roi, win_title.clone());
                    eng.ingest(&reading);
                }
                if let Ok(mut bufs) = bg_buffers.lock() {
                    bufs.last_status_roi = Some(status_roi);
                }
            } else if let Ok(mut eng) = bg_engine.lock() {
                {
                    let d = eng.diagnostics_mut();
                    d.window_attached = win_title.is_some();
                    d.capture_method = source.capture_method_label().to_string();
                }
                eng.tick_idle(now_ms);
            }

            if let Some(minimap_roi) = source.capture_minimap_title() {
                let mm_changed = gate.should_run_ocr(&minimap_roi);
                if mm_changed {
                    let mm_preview = minimap_roi.encode_png_data_url();
                    if let Ok(mut eng) = bg_engine.lock() {
                        let d = eng.diagnostics_mut();
                        d.minimap_roi_size = Some((minimap_roi.width, minimap_roi.height));
                        d.minimap_preview_data_url = mm_preview;
                    }
                    if let Some(ocr) = win_ocr.as_mut() {
                        if let Some(raw) = ocr.read_title(&minimap_roi) {
                            let raw_trimmed = raw.trim().to_string();
                            if let Some(matched) = resolve_map_title(&raw) {
                                let score = matched.score;
                                if let Ok(mut eng) = bg_engine.lock() {
                                    let d = eng.diagnostics_mut();
                                    d.minimap_raw_ocr = raw_trimmed;
                                    d.minimap_match_score = score;
                                }
                                let accept = if score >= 0.78 {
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
                                                if let Ok(runs) = st.list_runs(500) {
                                                    eng.diagnostics_mut().saved_runs_count =
                                                        runs.len();
                                                }
                                            }
                                        }
                                    }
                                }
                            } else if let Ok(mut eng) = bg_engine.lock() {
                                eng.diagnostics_mut().minimap_raw_ocr = raw_trimmed;
                            }
                        }
                    }
                }
                if let Ok(mut bufs) = bg_buffers.lock() {
                    bufs.last_minimap_roi = Some(minimap_roi);
                }
            }

            // Detect party size every 3 ticks when Auto Party HUD detection is enabled.
            if tick_count % 3 == 0 {
                if let Some(detected_party) = source.capture_party_size() {
                    if let Ok(mut eng) = bg_engine.lock() {
                        eng.set_auto_party_size(detected_party);
                    }
                }
            }

            // Handle on-demand full-frame calibration snapshot or Inventory Meso scan.
            let (want_full, want_mesos) = bg_buffers
                .lock()
                .map(|mut b| {
                    let f = b.pending_full_snapshot;
                    let m = b.pending_meso_scan;
                    b.pending_full_snapshot = false;
                    b.pending_meso_scan = false;
                    (f, m)
                })
                .unwrap_or((false, false));
            if want_full || want_mesos {
                if let Some(full) = source.capture_full_frame() {
                    if want_full {
                        let dir = calibration_dir();
                        let _ = std::fs::create_dir_all(&dir);
                        let _ = full.save_png(dir.join("full_client.png"));
                    }
                    if want_mesos {
                        let mut status_msg = "Inventory (I) MESO label not visible".to_string();
                        if let Some(ocr) = win_ocr.as_mut() {
                            if let Some(raw_screen) = ocr.read_title(&full) {
                                if let Some(mesos) = extract_mesos_from_ocr_text(&raw_screen) {
                                    if let Ok(mut eng) = bg_engine.lock() {
                                        let in_town = is_town_map(&eng.snapshot().map_name);
                                        eng.observe_mesos(mesos, in_town);
                                    }
                                    status_msg = format!("Synced: {} mesos", mesos);
                                }
                            }
                        }
                        if let Ok(mut b) = bg_buffers.lock() {
                            b.last_meso_status = status_msg;
                        }
                    }
                }
            }

            let meso_status = bg_buffers
                .lock()
                .ok()
                .map(|b| b.last_meso_status.clone())
                .unwrap_or_default();
            let sleep_ms = bg_engine
                .lock()
                .ok()
                .map(|mut e| {
                    let ms = match e.snapshot().state {
                        RunState::AutoPaused | RunState::ManuallyPaused => 2_000,
                        _ => 1_000,
                    };
                    let d = e.diagnostics_mut();
                    d.tick_count = tick_count;
                    d.loop_interval_ms = ms;
                    d.last_meso_status = meso_status;
                    ms
                })
                .unwrap_or(1_000);
            thread::sleep(Duration::from_millis(sleep_ms));
        }
    });

    tauri::Builder::default()
        .manage(AppState {
            engine,
            store,
            settings,
            buffers,
            simulator_mode,
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            get_settings,
            set_dev_mode,
            toggle_pause,
            reset_session,
            update_ammo_profile,
            update_critical_recovery,
            update_skill_benefits,
            update_session_settings,
            set_map_name,
            snapshot_inventory_mesos,
            save_calibration_snapshot,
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
