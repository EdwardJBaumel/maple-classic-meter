#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use mcm_capture_mock::ForgottenHollowSimulator;
use mcm_capture_win::{
    focus_existing_overlay_if_running, query_game_window_placement, WinCaptureConfig, WinRtMapOcr,
    WindowsCaptureSource,
};
use mcm_core::{
    apply_quest_ocr_scan, build_opt_in_payload, calc_accuracy_for_100_hit, calc_hit_rate_pct,
    compute_safe_sell_list, detect_item_tooltip_roi, error_catalog, evaluate_market_watch_ocr,
    extract_mesos_from_ocr_text, is_town_map, parse_buff_countdown_ocr, parse_item_tooltip_ocr,
    parse_key_settings_ocr, parse_ocr_status_reading, query_map_buddy_with_state,
    resolve_map_title, AmmoProfile, CompletedRun, CriticalRecoveryProfile, DiagnosticLogEntry,
    DiagnosticLogger, ErrorCodeSpec, FrameSource, KeybindMap, KeybindProfile, KeybindScanReport,
    LumaImage, MapBuddyResponse, MapChangeGate, MapOcrProvider, MapSummary, MarketScanReport,
    MarketWatchItem, ParsedItemTooltip, PotionLoadout, QuestScanReport, QueuedTelemetryRecord,
    ReadQuality, Rect, RenderProfile, RunState, SafeSellItem, SessionConfig, SessionEngine,
    SessionSnapshot, SessionStore, SkillBenefitsProfile, StatusRowParser, TelemetryBuildContext,
    TelemetryConsent, TelemetryPayload,
};
use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, LogicalSize, Manager, PhysicalPosition, Position, Size, State, Url, WebviewUrl,
    WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_global_shortcut::{Code, GlobalShortcutExt, Modifiers, Shortcut, ShortcutState};

const SETTINGS_KEY: &str = "mcm_settings_v3";
const CHAR_INDEX_KEY: &str = "mcm_char_index_v1";
const MARKET_WATCH_KEY: &str = "mcm_market_watches_v1";

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CharacterSummary {
    name: String,
    class_name: String,
    last_level: u8,
    completed_quests_count: usize,
    in_progress_quests_count: usize,
    keybind_profile_name: String,
    updated_at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CharacterSlot {
    name: String,
    class_name: String,
    last_level: u8,
    ammo: AmmoProfile,
    crit_recovery: CriticalRecoveryProfile,
    skill_benefits: SkillBenefitsProfile,
    potion_loadout: PotionLoadout,
    completed_quest_ids: Vec<String>,
    in_progress_quest_ids: Vec<String>,
    keybind_profile_name: String,
    updated_at_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PersistedSettings {
    ammo: AmmoProfile,
    crit_recovery: CriticalRecoveryProfile,
    #[serde(default)]
    skill_benefits: SkillBenefitsProfile,
    #[serde(default)]
    potion_loadout: PotionLoadout,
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
    #[serde(default = "default_hud_mode")]
    hud_mode: String,
    #[serde(default)]
    custom_window_sizes: HashMap<String, (f64, f64)>,
    #[serde(default = "default_true")]
    classic_theme: bool,
    #[serde(default)]
    dock_to_game: bool,
    #[serde(default)]
    auto_hide_on_blur: bool,
    #[serde(default)]
    auto_open_world_map: bool,
    #[serde(default = "default_char_name")]
    active_character: String,
    #[serde(default = "default_true")]
    hotkeys_enabled: bool,
    #[serde(default = "default_pricer_site")]
    preferred_pricer_site: String,
    #[serde(default = "default_pop_bookmarks")]
    pop_browser_bookmarks: Vec<PopBrowserBookmark>,
    #[serde(default = "default_true")]
    buff_alert_enabled: bool,
    #[serde(default)]
    completed_quest_ids: Vec<String>,
    #[serde(default)]
    in_progress_quest_ids: Vec<String>,
    #[serde(default)]
    telemetry_consent: TelemetryConsent,
}

fn now_epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

fn fresh_anon_id() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = u128::from(std::process::id());
    format!("anon-{:012x}", (nanos ^ (pid << 20)) & 0xffff_ffff_ffff)
}

fn default_true() -> bool {
    true
}

fn default_opacity() -> u8 {
    100
}

fn default_hud_mode() -> String {
    "expanded".to_string()
}

fn default_char_name() -> String {
    "Default".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct PopBrowserBookmark {
    label: String,
    url: String,
}

fn default_pricer_site() -> String {
    "mesowatch".to_string()
}

fn default_pop_bookmarks() -> Vec<PopBrowserBookmark> {
    vec![
        PopBrowserBookmark {
            label: "MesoWatch".to_string(),
            url: "https://maplestory.watch/".to_string(),
        },
        PopBrowserBookmark {
            label: "Meso.watch".to_string(),
            url: "https://meso.watch/".to_string(),
        },
        PopBrowserBookmark {
            label: "MeowDB".to_string(),
            url: "https://meowdb.com/msclassic/".to_string(),
        },
        PopBrowserBookmark {
            label: "Cozy Market".to_string(),
            url: "https://cozy.markets/".to_string(),
        },
    ]
}

impl Default for PersistedSettings {
    fn default() -> Self {
        Self {
            ammo: AmmoProfile {
                enabled: false,
                skill_name: "Lucky Seven".to_string(),
                mp_per_cast: 16,
                mesos_per_cast: 33.0,
                refund_rate: 0.25,
                max_casts_per_tick: 8,
            },
            crit_recovery: CriticalRecoveryProfile::classic_thief_default(),
            skill_benefits: SkillBenefitsProfile::default(),
            potion_loadout: PotionLoadout::default(),
            class_name: "Assassin".to_string(),
            party_size: 1,
            auto_detect_party: true,
            no_reset_on_map_change: false,
            idle_pause_ms: 15_000,
            hud_opacity: 100,
            dev_mode: false,
            hud_mode: "expanded".to_string(),
            custom_window_sizes: HashMap::new(),
            classic_theme: true,
            dock_to_game: false,
            auto_hide_on_blur: false,
            auto_open_world_map: false,
            active_character: "Default".to_string(),
            hotkeys_enabled: true,
            preferred_pricer_site: default_pricer_site(),
            pop_browser_bookmarks: default_pop_bookmarks(),
            buff_alert_enabled: true,
            completed_quest_ids: Vec::new(),
            in_progress_quest_ids: Vec::new(),
            telemetry_consent: TelemetryConsent {
                anonymous_client_id: fresh_anon_id(),
                ..TelemetryConsent::default()
            },
        }
    }
}

struct CaptureBuffers {
    last_status_roi: Option<LumaImage>,
    last_minimap_roi: Option<LumaImage>,
    pending_full_snapshot: bool,
    pending_meso_scan: bool,
    pending_key_scan: bool,
    pending_quest_scan_mode: Option<String>,
    pending_market_scan: bool,
    pending_pricer_scan: bool,
    auto_open_pricer_browser: bool,
    last_meso_status: String,
    last_key_scan_report: Option<KeybindScanReport>,
    last_quest_scan_report: Option<QuestScanReport>,
    last_market_scan_report: Option<MarketScanReport>,
    last_priced_item: Option<ParsedItemTooltip>,
    last_pricer_status: String,
    last_snapshot_path: Option<String>,
}

struct AppState {
    engine: Arc<Mutex<SessionEngine>>,
    store: Arc<Mutex<SessionStore>>,
    settings: Arc<Mutex<PersistedSettings>>,
    buffers: Arc<Mutex<CaptureBuffers>>,
    logger: Arc<Mutex<DiagnosticLogger>>,
    simulator_mode: Arc<Mutex<bool>>,
}

fn default_log_path() -> PathBuf {
    app_data_dir().join("mcm.log")
}

fn record_diag(logger_arc: &Arc<Mutex<DiagnosticLogger>>, code: &str, detail: impl Into<String>) {
    let line_opt = logger_arc
        .lock()
        .ok()
        .and_then(|mut l| l.record(code, detail, now_epoch_ms()));
    if let Some(line) = line_opt {
        let log_path = default_log_path();
        if let Ok(meta) = std::fs::metadata(&log_path) {
            if meta.len() > 512_000 {
                let _ = std::fs::rename(&log_path, app_data_dir().join("mcm.log.old"));
            }
        }
        if let Ok(mut f) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
        {
            let _ = writeln!(f, "{line}");
        }
    }
}

fn resolve_pricer_url(item: &ParsedItemTooltip, site: &str) -> String {
    match site {
        "meso_dot_watch" => item.links.meso_dot_watch_url.clone(),
        "cozy" => item.links.cozy_url.clone(),
        "meowdb" => item.links.meowdb_url.clone(),
        _ => item.links.mesowatch_url.clone(),
    }
}

fn char_slot_key(name: &str) -> String {
    format!("mcm_char_slot_v1:{}", name.trim().to_ascii_lowercase())
}

fn sanitize_char_name(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_' || *c == '-')
        .take(16)
        .collect();
    if cleaned.is_empty() {
        "Default".to_string()
    } else {
        cleaned
    }
}

fn sync_character_slot_to_store(
    store: &SessionStore,
    cfg: &PersistedSettings,
    level: u8,
) -> Result<(), String> {
    let char_name = sanitize_char_name(&cfg.active_character);
    let active_kb = store
        .get_active_keybind_profile()
        .map(|p| p.profile_name)
        .unwrap_or_else(|_| "Default Classic".to_string());
    let now = now_epoch_ms();
    let slot = CharacterSlot {
        name: char_name.clone(),
        class_name: cfg.class_name.clone(),
        last_level: level.max(1),
        ammo: cfg.ammo.clone(),
        crit_recovery: cfg.crit_recovery.clone(),
        skill_benefits: cfg.skill_benefits.clone(),
        potion_loadout: cfg.potion_loadout.clone(),
        completed_quest_ids: cfg.completed_quest_ids.clone(),
        in_progress_quest_ids: cfg.in_progress_quest_ids.clone(),
        keybind_profile_name: active_kb.clone(),
        updated_at_ms: now,
    };
    store
        .save_setting(&char_slot_key(&char_name), &slot)
        .map_err(|e| e.to_string())?;

    let mut idx: Vec<CharacterSummary> = store
        .load_setting(CHAR_INDEX_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    let summary = CharacterSummary {
        name: char_name.clone(),
        class_name: cfg.class_name.clone(),
        last_level: level.max(1),
        completed_quests_count: cfg.completed_quest_ids.len(),
        in_progress_quests_count: cfg.in_progress_quest_ids.len(),
        keybind_profile_name: active_kb,
        updated_at_ms: now,
    };
    if let Some(existing) = idx
        .iter_mut()
        .find(|c| c.name.eq_ignore_ascii_case(&char_name))
    {
        *existing = summary;
    } else {
        idx.push(summary);
    }
    idx.sort_by(|a, b| b.updated_at_ms.cmp(&a.updated_at_ms));
    store
        .save_setting(CHAR_INDEX_KEY, &idx)
        .map_err(|e| e.to_string())?;
    store
        .save_setting(SETTINGS_KEY, cfg)
        .map_err(|e| e.to_string())
}

fn persist_settings(state: &State<'_, AppState>, cfg: &PersistedSettings) -> Result<(), String> {
    let lv = state
        .engine
        .lock()
        .ok()
        .map(|e| e.snapshot().level)
        .unwrap_or(1);
    let store = state.store.lock().map_err(|e| e.to_string())?;
    sync_character_slot_to_store(&store, cfg, lv)
}

fn perform_character_switch(
    engine_arc: &Arc<Mutex<SessionEngine>>,
    store_arc: &Arc<Mutex<SessionStore>>,
    settings_arc: &Arc<Mutex<PersistedSettings>>,
    target_raw: &str,
    auto_detected: bool,
) -> Result<PersistedSettings, String> {
    let target = sanitize_char_name(target_raw);
    let snap = engine_arc.lock().map_err(|e| e.to_string())?.snapshot();
    let cur = settings_arc.lock().map_err(|e| e.to_string())?.clone();
    if cur.active_character.eq_ignore_ascii_case(&target) {
        if let Ok(mut eng) = engine_arc.lock() {
            eng.set_character_name(&cur.active_character, auto_detected);
        }
        return Ok(cur);
    }

    let existing_slot: Option<CharacterSlot> = {
        let st = store_arc.lock().map_err(|e| e.to_string())?;
        let _ = sync_character_slot_to_store(&st, &cur, snap.level);
        st.load_setting(&char_slot_key(&target)).ok().flatten()
    };
    let char_count = {
        let st = store_arc.lock().map_err(|e| e.to_string())?;
        st.load_setting::<Vec<CharacterSummary>>(CHAR_INDEX_KEY)
            .ok()
            .flatten()
            .map(|v| v.len())
            .unwrap_or(0)
    };

    let first_ign_adopt = existing_slot.is_none()
        && cur.active_character.eq_ignore_ascii_case("Default")
        && char_count <= 1;

    let mut next = cur.clone();
    next.active_character = target.clone();
    let mut next_lv = snap.level.max(1);

    if first_ign_adopt {
        let st = store_arc.lock().map_err(|e| e.to_string())?;
        let mut idx: Vec<CharacterSummary> = st
            .load_setting(CHAR_INDEX_KEY)
            .ok()
            .flatten()
            .unwrap_or_default();
        idx.retain(|c| !c.name.eq_ignore_ascii_case("Default"));
        let _ = st.save_setting(CHAR_INDEX_KEY, &idx);
        sync_character_slot_to_store(&st, &next, next_lv)?;
    } else {
        if let Ok(mut eng) = engine_arc.lock() {
            let pre_snap = eng.snapshot();
            if let Some(run) = eng.finish_and_reset() {
                if let Ok(st) = store_arc.lock() {
                    let _ = st.insert_run(&run);
                    stage_telemetry_if_opted_in(&st, &cur, &run, &pre_snap);
                    if let Ok(runs) = st.list_runs(500) {
                        eng.diagnostics_mut().saved_runs_count = runs.len();
                    }
                }
            }
        }
        if let Some(slot) = existing_slot {
            next.active_character = slot.name.clone();
            next.class_name = slot.class_name;
            next.ammo = slot.ammo;
            next.crit_recovery = slot.crit_recovery;
            next.skill_benefits = slot.skill_benefits;
            next.potion_loadout = slot.potion_loadout;
            next.completed_quest_ids = slot.completed_quest_ids;
            next.in_progress_quest_ids = slot.in_progress_quest_ids;
            next_lv = slot.last_level.max(1);
            if let Ok(st) = store_arc.lock() {
                if let Ok(profiles) = st.list_keybind_profiles() {
                    if let Some(kb) = profiles.iter().find(|p| {
                        p.profile_name
                            .eq_ignore_ascii_case(&slot.keybind_profile_name)
                    }) {
                        if let Some(kb_id) = kb.id {
                            let _ = st.set_active_keybind_profile(kb_id);
                        }
                    }
                }
            }
        } else {
            let fresh = PersistedSettings::default();
            next.class_name = "Assassin".to_string();
            next.ammo = fresh.ammo;
            next.crit_recovery = fresh.crit_recovery;
            next.skill_benefits = fresh.skill_benefits;
            next.potion_loadout = fresh.potion_loadout;
            next.completed_quest_ids = Vec::new();
            next.in_progress_quest_ids = Vec::new();
            next_lv = 1;
        }
        let st = store_arc.lock().map_err(|e| e.to_string())?;
        sync_character_slot_to_store(&st, &next, next_lv)?;
    }

    if let Ok(mut s_guard) = settings_arc.lock() {
        *s_guard = next.clone();
    }
    if let Ok(mut eng) = engine_arc.lock() {
        apply_settings_to_engine(&mut eng, &next);
        eng.set_character_name(&next.active_character, auto_detected);
    }
    Ok(next)
}

fn apply_settings_to_engine(eng: &mut SessionEngine, s: &PersistedSettings) {
    let mut cfg = eng.config().clone();
    cfg.economics.ammo = s.ammo.clone();
    cfg.economics.crit_recovery = s.crit_recovery.clone();
    cfg.economics.skill_benefits = s.skill_benefits.clone();
    cfg.economics.potion_loadout = Some(s.potion_loadout.clone());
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
    persist_settings(&state, &updated)?;
    Ok(updated.dev_mode)
}

#[tauri::command]
fn toggle_pause(state: State<'_, AppState>) -> Result<SessionSnapshot, String> {
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    eng.toggle_manual_pause();
    Ok(eng.snapshot())
}

fn stage_telemetry_if_opted_in(
    store: &SessionStore,
    s: &PersistedSettings,
    run: &CompletedRun,
    pre_snap: &SessionSnapshot,
) {
    if !s.telemetry_consent.any_enabled() {
        return;
    }
    let active_binds = store
        .get_active_keybind_profile()
        .map(|p| p.bindings)
        .unwrap_or_default();
    let ctx = TelemetryBuildContext {
        hp_potion_name: &s.potion_loadout.hp_potion_name,
        mp_potion_name: &s.potion_loadout.mp_potion_name,
        completed_quest_count: s.completed_quest_ids.len(),
        keybinds: &active_binds,
    };
    if let Some(payload) = build_opt_in_payload(&s.telemetry_consent, Some(run), pre_snap, &ctx) {
        if let Ok(json) = serde_json::to_string(&payload) {
            let cats = payload.categories.join(",");
            let _ = store.enqueue_telemetry(now_epoch_ms(), &cats, &json);
        }
    }
}

#[tauri::command]
fn reset_session(state: State<'_, AppState>) -> Result<SessionSnapshot, String> {
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    let pre_snap = eng.snapshot();
    if let Some(run) = eng.finish_and_reset() {
        if let Ok(store) = state.store.lock() {
            let _ = store.insert_run(&run);
            if let Ok(s) = state.settings.lock() {
                stage_telemetry_if_opted_in(&store, &s, &run, &pre_snap);
            }
            if let Ok(runs) = store.list_runs(500) {
                eng.diagnostics_mut().saved_runs_count = runs.len();
            }
        }
    }
    Ok(eng.snapshot())
}

#[tauri::command]
fn save_run_to_db_cmd(state: State<'_, AppState>) -> Result<Vec<CompletedRun>, String> {
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    let pre_snap = eng.snapshot();
    let run = eng.archive_current_run();
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.insert_run(&run).map_err(|e| e.to_string())?;
    if let Ok(s) = state.settings.lock() {
        stage_telemetry_if_opted_in(&store, &s, &run, &pre_snap);
    }
    let runs = store.list_runs(100).map_err(|e| e.to_string())?;
    eng.diagnostics_mut().saved_runs_count = runs.len();
    Ok(runs)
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
    persist_settings(&state, &updated)?;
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
    persist_settings(&state, &updated)?;
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    apply_settings_to_engine(&mut eng, &updated);
    Ok(eng.snapshot())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SkillBenefitsArgs {
    crit_damage_mult: f64,
    drain_hp_per_cast: f64,
    mp_eater_enabled: bool,
    mp_eater_max_restore: u32,
    cleric_heal_enabled: bool,
    magic_guard_enabled: bool,
    #[serde(default)]
    improved_hp_recovery_bonus_pct: f64,
    #[serde(default)]
    improved_mp_recovery_bonus_pct: f64,
    #[serde(default)]
    improved_mp_recovery_bonus: u32,
    #[serde(default)]
    soul_arrow_enabled: bool,
    #[serde(default)]
    nimble_recovery_enabled: bool,
    #[serde(default)]
    basic_attacks_per_min: f64,
}

#[tauri::command]
fn update_skill_benefits(
    state: State<'_, AppState>,
    args: SkillBenefitsArgs,
) -> Result<SessionSnapshot, String> {
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.skill_benefits = SkillBenefitsProfile {
            crit_damage_mult: args.crit_damage_mult.clamp(1.0, 3.0),
            drain_hp_per_cast: args.drain_hp_per_cast.max(0.0),
            mp_eater_enabled: args.mp_eater_enabled && args.mp_eater_max_restore > 0,
            mp_eater_max_restore: args.mp_eater_max_restore.min(5_000),
            cleric_heal_enabled: args.cleric_heal_enabled,
            magic_guard_enabled: args.magic_guard_enabled,
            improved_hp_recovery_bonus_pct: args.improved_hp_recovery_bonus_pct.clamp(0.0, 80.0),
            improved_mp_recovery_bonus_pct: args.improved_mp_recovery_bonus_pct.clamp(0.0, 50.0),
            improved_mp_recovery_bonus: args.improved_mp_recovery_bonus.min(120),
            soul_arrow_enabled: args.soul_arrow_enabled,
            nimble_recovery_enabled: args.nimble_recovery_enabled,
            basic_attacks_per_min: args.basic_attacks_per_min.clamp(0.0, 240.0),
        };
        s.clone()
    };
    persist_settings(&state, &updated)?;
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    apply_settings_to_engine(&mut eng, &updated);
    Ok(eng.snapshot())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PotionLoadoutArgs {
    hp_potion_name: String,
    hp_restore: u32,
    hp_price_mesos: u64,
    mp_potion_name: String,
    mp_restore: u32,
    mp_is_percent: bool,
    mp_restore_pct: f64,
    mp_price_mesos: u64,
}

#[tauri::command]
fn update_potion_loadout(
    state: State<'_, AppState>,
    args: PotionLoadoutArgs,
) -> Result<SessionSnapshot, String> {
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.potion_loadout = PotionLoadout {
            hp_potion_name: if args.hp_potion_name.trim().is_empty() {
                "Meat".to_string()
            } else {
                args.hp_potion_name
            },
            hp_restore: args.hp_restore.max(1),
            hp_price_mesos: args.hp_price_mesos,
            mp_potion_name: if args.mp_potion_name.trim().is_empty() {
                "Lemon".to_string()
            } else {
                args.mp_potion_name
            },
            mp_restore: args.mp_restore.max(1),
            mp_is_percent: args.mp_is_percent,
            mp_restore_pct: args.mp_restore_pct.clamp(1.0, 100.0),
            mp_price_mesos: args.mp_price_mesos,
        };
        s.clone()
    };
    persist_settings(&state, &updated)?;
    let mut eng = state.engine.lock().map_err(|e| e.to_string())?;
    apply_settings_to_engine(&mut eng, &updated);
    Ok(eng.snapshot())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionSettingsArgs {
    class_name: String,
    party_size: u8,
    auto_detect_party: bool,
    no_reset_on_map_change: bool,
    idle_pause_ms: u64,
    hud_opacity: Option<u8>,
    classic_theme: Option<bool>,
    dock_to_game: Option<bool>,
    auto_hide_on_blur: Option<bool>,
    auto_open_world_map: Option<bool>,
    buff_alert_enabled: Option<bool>,
}

#[tauri::command]
fn update_session_settings(
    state: State<'_, AppState>,
    args: SessionSettingsArgs,
) -> Result<SessionSnapshot, String> {
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        let trimmed = args.class_name.trim();
        if !trimmed.is_empty() {
            s.class_name = trimmed.to_string();
        }
        s.party_size = args.party_size.clamp(1, 6);
        s.auto_detect_party = args.auto_detect_party;
        s.no_reset_on_map_change = args.no_reset_on_map_change;
        s.idle_pause_ms = args.idle_pause_ms;
        if let Some(op) = args.hud_opacity {
            s.hud_opacity = op.clamp(45, 100);
        }
        if let Some(ct) = args.classic_theme {
            s.classic_theme = ct;
        }
        if let Some(dk) = args.dock_to_game {
            s.dock_to_game = dk;
        }
        if let Some(ah) = args.auto_hide_on_blur {
            s.auto_hide_on_blur = ah;
        }
        if let Some(wm) = args.auto_open_world_map {
            s.auto_open_world_map = wm;
        }
        if let Some(ba) = args.buff_alert_enabled {
            s.buff_alert_enabled = ba;
        }
        s.clone()
    };
    persist_settings(&state, &updated)?;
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
    let pre_snap = eng.snapshot();
    if let Some(run) = eng.set_map_name(map_name) {
        if let Ok(store) = state.store.lock() {
            let _ = store.insert_run(&run);
            if let Ok(s) = state.settings.lock() {
                stage_telemetry_if_opted_in(&store, &s, &run, &pre_snap);
            }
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

fn default_size_for_mode(mode: &str) -> (f64, f64, bool) {
    match mode {
        "mini" => (320.0, 50.0, false),
        "bar" => (840.0, 68.0, false),
        "card" => (456.0, 486.0, true),
        _ => (504.0, 780.0, true),
    }
}

fn is_legacy_default_size(mode: &str, w: f64, h: f64) -> bool {
    (mode == "bar" && (w - 528.0).abs() < 2.0 && (h - 56.0).abs() < 2.0)
        || (mode == "card" && (w - 416.0).abs() < 2.0 && (h - 392.0).abs() < 2.0)
}

#[tauri::command]
fn set_hud_window_mode(
    window: WebviewWindow,
    state: State<'_, AppState>,
    mode: String,
) -> Result<(), String> {
    let (def_w, def_h, decorated) = default_size_for_mode(&mode);
    let (w, h) = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.hud_mode = mode.clone();
        let chosen = s
            .custom_window_sizes
            .get(&mode)
            .copied()
            .filter(|&(cw, ch)| !is_legacy_default_size(&mode, cw, ch))
            .unwrap_or((def_w, def_h));
        let cloned = s.clone();
        drop(s);
        persist_settings(&state, &cloned)?;
        chosen
    };
    if let Ok(mut eng) = state.engine.lock() {
        eng.set_active_hud_mode(mode);
    }
    let _ = window.set_decorations(decorated);
    let _ = window.set_size(Size::Logical(LogicalSize::new(w, h)));
    let _ = window.set_always_on_top(true);
    Ok(())
}

#[tauri::command]
fn save_window_size(
    state: State<'_, AppState>,
    mode: String,
    width: f64,
    height: f64,
) -> Result<(), String> {
    if width < 180.0 || height < 36.0 {
        return Ok(());
    }
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.custom_window_sizes.insert(mode, (width, height));
        s.clone()
    };
    persist_settings(&state, &updated)?;
    Ok(())
}

#[tauri::command]
fn sync_window_docking(window: WebviewWindow, state: State<'_, AppState>) -> Result<(), String> {
    let (dock, auto_hide) = {
        let s = state.settings.lock().map_err(|e| e.to_string())?;
        (s.dock_to_game, s.auto_hide_on_blur)
    };
    if !dock && !auto_hide {
        return Ok(());
    }
    if let Some(p) = query_game_window_placement("MapleStory", std::process::id()) {
        if auto_hide {
            if p.game_or_overlay_focused {
                let _ = window.show();
            } else {
                let _ = window.hide();
                return Ok(());
            }
        }
        if dock {
            let dock_x = p.x.saturating_add(p.w as i32).saturating_add(2);
            let _ = window.set_position(Position::Physical(PhysicalPosition::new(dock_x, p.y)));
        }
    }
    Ok(())
}

#[tauri::command]
fn search_map_buddy_cmd(
    state: State<'_, AppState>,
    query: String,
) -> Result<MapBuddyResponse, String> {
    let snap = state
        .engine
        .lock()
        .map_err(|e| e.to_string())?
        .snapshot();
    let (done, active) = {
        let s = state.settings.lock().map_err(|e| e.to_string())?;
        (s.completed_quest_ids.clone(), s.in_progress_quest_ids.clone())
    };
    Ok(query_map_buddy_with_state(
        &query,
        snap.level,
        &snap.class_name,
        &snap.map_name,
        &done,
        &active,
    ))
}

#[tauri::command]
fn get_safe_sell_items(state: State<'_, AppState>) -> Result<Vec<SafeSellItem>, String> {
    let done = state
        .settings
        .lock()
        .map_err(|e| e.to_string())?
        .completed_quest_ids
        .clone();
    Ok(compute_safe_sell_list(&done))
}

#[tauri::command]
fn toggle_quest_completed(
    state: State<'_, AppState>,
    quest_id: String,
) -> Result<Vec<SafeSellItem>, String> {
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        if let Some(pos) = s.completed_quest_ids.iter().position(|id| id == &quest_id) {
            s.completed_quest_ids.remove(pos);
        } else {
            s.completed_quest_ids.push(quest_id.clone());
            s.in_progress_quest_ids.retain(|id| id != &quest_id);
        }
        s.clone()
    };
    persist_settings(&state, &updated)?;
    Ok(compute_safe_sell_list(&updated.completed_quest_ids))
}

#[tauri::command]
fn toggle_quest_in_progress_cmd(
    state: State<'_, AppState>,
    quest_id: String,
) -> Result<Vec<String>, String> {
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        if let Some(pos) = s.in_progress_quest_ids.iter().position(|id| id == &quest_id) {
            s.in_progress_quest_ids.remove(pos);
        } else if !s.completed_quest_ids.contains(&quest_id) {
            s.in_progress_quest_ids.push(quest_id);
        }
        s.clone()
    };
    persist_settings(&state, &updated)?;
    Ok(updated.in_progress_quest_ids)
}

#[tauri::command]
fn clear_synced_quests_cmd(state: State<'_, AppState>) -> Result<Vec<SafeSellItem>, String> {
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.completed_quest_ids.clear();
        s.in_progress_quest_ids.clear();
        s.clone()
    };
    persist_settings(&state, &updated)?;
    Ok(compute_safe_sell_list(&updated.completed_quest_ids))
}

#[tauri::command]
fn scan_quest_window_cmd(state: State<'_, AppState>, mode: String) -> Result<String, String> {
    let mut bufs = state.buffers.lock().map_err(|e| e.to_string())?;
    let clean_mode = match mode.as_str() {
        "completed" => "completed",
        "in_progress" => "in_progress",
        _ => "auto",
    };
    bufs.pending_quest_scan_mode = Some(clean_mode.to_string());
    bufs.last_quest_scan_report = None;
    let tab_label = if clean_mode == "completed" {
        "Completed"
    } else if clean_mode == "in_progress" {
        "In Progress / Available"
    } else {
        "Quest Log"
    };
    Ok(format!(
        "Scanning MapleStory {} tab (Q) via WinRT OCR...",
        tab_label
    ))
}

#[tauri::command]
fn get_last_quest_scan_cmd(
    state: State<'_, AppState>,
) -> Result<Option<QuestScanReport>, String> {
    let bufs = state.buffers.lock().map_err(|e| e.to_string())?;
    Ok(bufs.last_quest_scan_report.clone())
}

#[derive(Debug, Serialize)]
struct HitCalcResult {
    acc_for_100: u32,
    hit_rate_pct: f64,
}

#[tauri::command]
fn calc_hit_rate_cmd(
    player_lv: u8,
    player_acc: u32,
    mob_lv: u8,
    mob_avoid: u32,
) -> HitCalcResult {
    HitCalcResult {
        acc_for_100: calc_accuracy_for_100_hit(player_lv, mob_lv, mob_avoid),
        hit_rate_pct: calc_hit_rate_pct(player_lv, player_acc, mob_lv, mob_avoid),
    }
}

#[tauri::command]
fn list_keybind_profiles_cmd(state: State<'_, AppState>) -> Result<Vec<KeybindProfile>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.list_keybind_profiles().map_err(|e| e.to_string())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveKeybindArgs {
    profile_name: String,
    class_name: String,
    is_active: bool,
    bindings: KeybindMap,
}

#[tauri::command]
fn save_keybind_profile_cmd(
    state: State<'_, AppState>,
    args: SaveKeybindArgs,
) -> Result<Vec<KeybindProfile>, String> {
    let lv = state
        .engine
        .lock()
        .ok()
        .map(|e| e.snapshot().level)
        .unwrap_or(1);
    let cur_s = state.settings.lock().ok().map(|s| s.clone());
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let profile = KeybindProfile {
        id: None,
        profile_name: args.profile_name,
        class_name: args.class_name,
        is_active: args.is_active,
        bindings: args.bindings,
        updated_at_ms: now_epoch_ms(),
    };
    let out = store
        .upsert_keybind_profile(&profile)
        .map_err(|e| e.to_string())?;
    if let Some(ref cfg) = cur_s {
        let _ = sync_character_slot_to_store(&store, cfg, lv);
    }
    Ok(out)
}

#[tauri::command]
fn activate_keybind_profile_cmd(
    state: State<'_, AppState>,
    id: i64,
) -> Result<Vec<KeybindProfile>, String> {
    let lv = state
        .engine
        .lock()
        .ok()
        .map(|e| e.snapshot().level)
        .unwrap_or(1);
    let cur_s = state.settings.lock().ok().map(|s| s.clone());
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let out = store
        .set_active_keybind_profile(id)
        .map_err(|e| e.to_string())?;
    if let Some(ref cfg) = cur_s {
        let _ = sync_character_slot_to_store(&store, cfg, lv);
    }
    Ok(out)
}

#[tauri::command]
fn delete_keybind_profile_cmd(
    state: State<'_, AppState>,
    id: i64,
) -> Result<Vec<KeybindProfile>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.delete_keybind_profile(id).map_err(|e| e.to_string())
}

#[tauri::command]
fn scan_key_config_cmd(state: State<'_, AppState>) -> Result<String, String> {
    let mut bufs = state.buffers.lock().map_err(|e| e.to_string())?;
    bufs.pending_key_scan = true;
    Ok("Scanning open Key Config (\\) / QuickSlot screen...".to_string())
}

#[tauri::command]
fn get_last_key_scan_cmd(state: State<'_, AppState>) -> Result<Option<KeybindScanReport>, String> {
    let bufs = state.buffers.lock().map_err(|e| e.to_string())?;
    Ok(bufs.last_key_scan_report.clone())
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TelemetryConsentArgs {
    opt_in_exp_rates: bool,
    opt_in_economy: bool,
    opt_in_drops_etcs: bool,
    opt_in_build_keybinds: bool,
    opt_in_parser_diagnostics: bool,
    ingest_endpoint: String,
}

#[tauri::command]
fn update_telemetry_consent_cmd(
    state: State<'_, AppState>,
    args: TelemetryConsentArgs,
) -> Result<TelemetryConsent, String> {
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        if s.telemetry_consent.anonymous_client_id == "anon-local-seed"
            || s.telemetry_consent.anonymous_client_id.trim().is_empty()
        {
            s.telemetry_consent.anonymous_client_id = fresh_anon_id();
        }
        s.telemetry_consent.opt_in_exp_rates = args.opt_in_exp_rates;
        s.telemetry_consent.opt_in_economy = args.opt_in_economy;
        s.telemetry_consent.opt_in_drops_etcs = args.opt_in_drops_etcs;
        s.telemetry_consent.opt_in_build_keybinds = args.opt_in_build_keybinds;
        s.telemetry_consent.opt_in_parser_diagnostics = args.opt_in_parser_diagnostics;
        s.telemetry_consent.ingest_endpoint = args.ingest_endpoint.trim().to_string();
        s.clone()
    };
    persist_settings(&state, &updated)?;
    Ok(updated.telemetry_consent)
}

#[tauri::command]
fn rotate_anonymous_id_cmd(state: State<'_, AppState>) -> Result<TelemetryConsent, String> {
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.telemetry_consent.anonymous_client_id = fresh_anon_id();
        s.clone()
    };
    persist_settings(&state, &updated)?;
    Ok(updated.telemetry_consent)
}

#[tauri::command]
fn preview_telemetry_payload_cmd(
    state: State<'_, AppState>,
) -> Result<Option<TelemetryPayload>, String> {
    let snap = state
        .engine
        .lock()
        .map_err(|e| e.to_string())?
        .snapshot();
    let s = state.settings.lock().map_err(|e| e.to_string())?.clone();
    let binds = state
        .store
        .lock()
        .map_err(|e| e.to_string())?
        .get_active_keybind_profile()
        .map(|p| p.bindings)
        .unwrap_or_default();
    let ctx = TelemetryBuildContext {
        hp_potion_name: &s.potion_loadout.hp_potion_name,
        mp_potion_name: &s.potion_loadout.mp_potion_name,
        completed_quest_count: s.completed_quest_ids.len(),
        keybinds: &binds,
    };
    Ok(build_opt_in_payload(&s.telemetry_consent, None, &snap, &ctx))
}

#[tauri::command]
fn list_telemetry_outbox_cmd(
    state: State<'_, AppState>,
) -> Result<Vec<QueuedTelemetryRecord>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.list_telemetry_outbox(50).map_err(|e| e.to_string())
}

#[tauri::command]
fn clear_telemetry_outbox_cmd(state: State<'_, AppState>) -> Result<(), String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    store.clear_telemetry_outbox().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_click_through(
    window: WebviewWindow,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<bool, String> {
    if let Err(err) = window.set_ignore_cursor_events(enabled) {
        record_diag(&state.logger, "MCM-HK-502", format!("{err}"));
        return Err(err.to_string());
    }
    if let Ok(mut eng) = state.engine.lock() {
        eng.set_click_through(enabled);
    }
    Ok(enabled)
}

fn overlay_shortcuts() -> (Shortcut, Shortcut, Shortcut, Shortcut, Shortcut, Shortcut) {
    let mods = Some(Modifiers::CONTROL | Modifiers::SHIFT);
    (
        Shortcut::new(mods, Code::KeyL),
        Shortcut::new(mods, Code::KeyM),
        Shortcut::new(mods, Code::KeyP),
        Shortcut::new(mods, Code::KeyR),
        Shortcut::new(mods, Code::KeyV),
        Shortcut::new(mods, Code::KeyC),
    )
}

fn apply_global_shortcuts(
    app: &AppHandle,
    enabled: bool,
    logger_arc: Option<&Arc<Mutex<DiagnosticLogger>>>,
) {
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    if !enabled {
        return;
    }
    let (sc_l, sc_m, sc_p, sc_r, sc_v, sc_c) = overlay_shortcuts();
    for sc in [sc_l, sc_m, sc_p, sc_r, sc_v, sc_c] {
        if let Err(err) = gs.register(sc) {
            if let Some(lg) = logger_arc {
                record_diag(lg, "MCM-HK-501", format!("{sc:?}: {err}"));
            }
        }
    }
}

#[tauri::command]
fn set_hotkeys_enabled_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    enabled: bool,
) -> Result<bool, String> {
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.hotkeys_enabled = enabled;
        s.clone()
    };
    persist_settings(&state, &updated)?;
    apply_global_shortcuts(&app, enabled, Some(&state.logger));
    Ok(enabled)
}

fn open_or_toggle_web_overlay(
    app: &AppHandle,
    target_url: Option<String>,
    logger_arc: Option<&Arc<Mutex<DiagnosticLogger>>>,
) -> Result<bool, String> {
    let explicit_url = target_url
        .as_ref()
        .map(|u| u.trim().to_string())
        .filter(|u| !u.is_empty());
    let resolved = match explicit_url.as_ref() {
        Some(u) if u.starts_with("http://") || u.starts_with("https://") => u.clone(),
        Some(u) => format!("https://{u}"),
        None => "https://maplestory.watch/".to_string(),
    };
    let parsed = match Url::parse(&resolved) {
        Ok(u) => u,
        Err(err) => {
            if let Some(lg) = logger_arc {
                record_diag(lg, "MCM-WEB-601", format!("URL '{resolved}': {err}"));
            }
            return Err(err.to_string());
        }
    };

    if let Some(win) = app.get_webview_window("web-overlay") {
        if explicit_url.is_some() {
            let _ = win.navigate(parsed);
            let _ = win.show();
            let _ = win.set_always_on_top(true);
            let _ = win.set_focus();
            return Ok(true);
        }
        let vis = win.is_visible().unwrap_or(false);
        if vis {
            let _ = win.hide();
            return Ok(false);
        }
        let _ = win.show();
        let _ = win.set_always_on_top(true);
        let _ = win.set_focus();
        return Ok(true);
    }

    let win = match WebviewWindowBuilder::new(app, "web-overlay", WebviewUrl::External(parsed))
        .title("MCM Pop-Browser — MesoWatch · MeowDB · Cozy (Ctrl+Shift+M to Hide)")
        .inner_size(980.0, 680.0)
        .min_inner_size(420.0, 320.0)
        .resizable(true)
        .decorations(true)
        .always_on_top(true)
        .build()
    {
        Ok(w) => w,
        Err(err) => {
            if let Some(lg) = logger_arc {
                record_diag(lg, "MCM-WEB-602", format!("{err}"));
            }
            return Err(err.to_string());
        }
    };

    let win_for_close = win.clone();
    win.on_window_event(move |ev| {
        if let WindowEvent::CloseRequested { api, .. } = ev {
            api.prevent_close();
            let _ = win_for_close.hide();
        }
    });
    Ok(true)
}

#[tauri::command]
async fn toggle_web_overlay_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    target_url: Option<String>,
) -> Result<bool, String> {
    let logger_c = Arc::clone(&state.logger);
    open_or_toggle_web_overlay(&app, target_url, Some(&logger_c))
}

#[tauri::command]
fn list_characters_cmd(state: State<'_, AppState>) -> Result<Vec<CharacterSummary>, String> {
    let lv = state
        .engine
        .lock()
        .ok()
        .map(|e| e.snapshot().level)
        .unwrap_or(1);
    let cur_s = state.settings.lock().map_err(|e| e.to_string())?.clone();
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let _ = sync_character_slot_to_store(&store, &cur_s, lv);
    Ok(store
        .load_setting::<Vec<CharacterSummary>>(CHAR_INDEX_KEY)
        .ok()
        .flatten()
        .unwrap_or_default())
}

#[tauri::command]
fn switch_character_cmd(
    state: State<'_, AppState>,
    name: String,
) -> Result<PersistedSettings, String> {
    perform_character_switch(&state.engine, &state.store, &state.settings, &name, false)
}

#[tauri::command]
fn delete_character_cmd(
    state: State<'_, AppState>,
    name: String,
) -> Result<Vec<CharacterSummary>, String> {
    let target = sanitize_char_name(&name);
    let active = state
        .settings
        .lock()
        .map_err(|e| e.to_string())?
        .active_character
        .clone();
    if active.eq_ignore_ascii_case(&target) {
        return Err("Switch to another character before deleting the active one.".to_string());
    }
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let mut idx: Vec<CharacterSummary> = store
        .load_setting(CHAR_INDEX_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    idx.retain(|c| !c.name.eq_ignore_ascii_case(&target));
    store
        .save_setting(CHAR_INDEX_KEY, &idx)
        .map_err(|e| e.to_string())?;
    Ok(idx)
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpsertMarketWatchArgs {
    id: Option<String>,
    item_name: String,
    watch_kind: String,
    target_mesos: u64,
    market_url: String,
    last_seen_mesos: Option<u64>,
    notes: String,
}

#[tauri::command]
fn list_market_watches_cmd(state: State<'_, AppState>) -> Result<Vec<MarketWatchItem>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    Ok(store
        .load_setting::<Vec<MarketWatchItem>>(MARKET_WATCH_KEY)
        .ok()
        .flatten()
        .unwrap_or_default())
}

#[tauri::command]
fn upsert_market_watch_cmd(
    state: State<'_, AppState>,
    args: UpsertMarketWatchArgs,
) -> Result<Vec<MarketWatchItem>, String> {
    let trimmed_name = args.item_name.trim().to_string();
    if trimmed_name.is_empty() {
        return Err("Item name cannot be empty.".to_string());
    }
    let kind = if args.watch_kind == "sell_above" {
        "sell_above".to_string()
    } else {
        "buy_below".to_string()
    };
    let now = now_epoch_ms();
    let id = args
        .id
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| format!("mw-{now}"));
    let triggered = match args.last_seen_mesos {
        Some(seen) if kind == "sell_above" => seen >= args.target_mesos,
        Some(seen) => seen <= args.target_mesos,
        None => false,
    };
    let item = MarketWatchItem {
        id: id.clone(),
        item_name: trimmed_name,
        watch_kind: kind,
        target_mesos: args.target_mesos,
        market_url: args.market_url.trim().to_string(),
        last_seen_mesos: args.last_seen_mesos,
        triggered,
        notes: args.notes.trim().to_string(),
        updated_at_ms: now,
    };

    let store = state.store.lock().map_err(|e| e.to_string())?;
    let mut list: Vec<MarketWatchItem> = store
        .load_setting(MARKET_WATCH_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    if let Some(existing) = list.iter_mut().find(|w| w.id == id) {
        *existing = item;
    } else {
        list.insert(0, item);
    }
    store
        .save_setting(MARKET_WATCH_KEY, &list)
        .map_err(|e| e.to_string())?;
    Ok(list)
}

#[tauri::command]
fn delete_market_watch_cmd(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<MarketWatchItem>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let mut list: Vec<MarketWatchItem> = store
        .load_setting(MARKET_WATCH_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    list.retain(|w| w.id != id);
    store
        .save_setting(MARKET_WATCH_KEY, &list)
        .map_err(|e| e.to_string())?;
    Ok(list)
}

#[tauri::command]
fn ack_market_watch_alert_cmd(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<MarketWatchItem>, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let mut list: Vec<MarketWatchItem> = store
        .load_setting(MARKET_WATCH_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    if let Some(w) = list.iter_mut().find(|w| w.id == id) {
        w.triggered = false;
    }
    store
        .save_setting(MARKET_WATCH_KEY, &list)
        .map_err(|e| e.to_string())?;
    Ok(list)
}

#[tauri::command]
fn scan_market_screen_cmd(state: State<'_, AppState>) -> Result<String, String> {
    let mut bufs = state.buffers.lock().map_err(|e| e.to_string())?;
    bufs.pending_market_scan = true;
    bufs.last_market_scan_report = None;
    Ok("Scanning visible Free Market / Trade frame for watched item prices...".to_string())
}

#[tauri::command]
fn get_last_market_scan_cmd(
    state: State<'_, AppState>,
) -> Result<Option<MarketScanReport>, String> {
    let bufs = state.buffers.lock().map_err(|e| e.to_string())?;
    Ok(bufs.last_market_scan_report.clone())
}

#[tauri::command]
fn check_market_text_cmd(
    state: State<'_, AppState>,
    raw_text: String,
) -> Result<MarketScanReport, String> {
    let store = state.store.lock().map_err(|e| e.to_string())?;
    let mut list: Vec<MarketWatchItem> = store
        .load_setting(MARKET_WATCH_KEY)
        .ok()
        .flatten()
        .unwrap_or_default();
    let rep = evaluate_market_watch_ocr(&raw_text, &mut list, now_epoch_ms());
    if rep.matched_items.is_empty() {
        record_diag(
            &state.logger,
            "MCM-PRC-303",
            "Manual listing text check matched 0 watched items",
        );
    }
    let _ = store.save_setting(MARKET_WATCH_KEY, &list);
    Ok(rep)
}

#[tauri::command]
fn scan_hovered_item_cmd(state: State<'_, AppState>, open_browser: bool) -> Result<String, String> {
    let mut bufs = state.buffers.lock().map_err(|e| e.to_string())?;
    bufs.pending_pricer_scan = true;
    bufs.auto_open_pricer_browser = open_browser;
    bufs.last_priced_item = None;
    bufs.last_pricer_status =
        "Scanning hovered MapleStory item tooltip via WinRT OCR...".to_string();
    Ok(bufs.last_pricer_status.clone())
}

#[derive(Debug, Serialize)]
struct PricerPollState {
    item: Option<ParsedItemTooltip>,
    status: String,
}

#[tauri::command]
fn get_last_priced_item_cmd(state: State<'_, AppState>) -> Result<PricerPollState, String> {
    let bufs = state.buffers.lock().map_err(|e| e.to_string())?;
    Ok(PricerPollState {
        item: bufs.last_priced_item.clone(),
        status: bufs.last_pricer_status.clone(),
    })
}

#[tauri::command]
async fn price_item_by_name_cmd(
    app: AppHandle,
    state: State<'_, AppState>,
    item_text: String,
    open_browser: bool,
) -> Result<Option<ParsedItemTooltip>, String> {
    let (done, pref_site) = {
        let s = state.settings.lock().map_err(|e| e.to_string())?;
        (
            s.completed_quest_ids.clone(),
            s.preferred_pricer_site.clone(),
        )
    };
    let parsed = parse_item_tooltip_ocr(&item_text, &done);
    if let Some(ref p) = parsed {
        if let Some(ref code) = p.diagnostic_code {
            record_diag(&state.logger, code, format!("Item '{}'", p.raw_title));
        }
        if let Ok(mut b) = state.buffers.lock() {
            b.last_priced_item = Some(p.clone());
            b.last_pricer_status = format!("Matched: {}", p.canonical_name);
        }
        if open_browser {
            let url = resolve_pricer_url(p, &pref_site);
            let lg = Arc::clone(&state.logger);
            let _ = open_or_toggle_web_overlay(&app, Some(url), Some(&lg));
        }
    } else {
        record_diag(
            &state.logger,
            "MCM-PRC-301",
            format!("Empty or noise item input: '{item_text}'"),
        );
    }
    Ok(parsed)
}

#[tauri::command]
fn set_preferred_pricer_site_cmd(
    state: State<'_, AppState>,
    site: String,
) -> Result<String, String> {
    let clean = match site.as_str() {
        "meso_dot_watch" | "cozy" | "meowdb" => site,
        _ => "mesowatch".to_string(),
    };
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.preferred_pricer_site = clean.clone();
        s.clone()
    };
    persist_settings(&state, &updated)?;
    Ok(clean)
}

#[tauri::command]
fn save_pop_browser_bookmarks_cmd(
    state: State<'_, AppState>,
    bookmarks: Vec<PopBrowserBookmark>,
) -> Result<Vec<PopBrowserBookmark>, String> {
    let cleaned: Vec<PopBrowserBookmark> = bookmarks
        .into_iter()
        .filter(|b| !b.label.trim().is_empty() && !b.url.trim().is_empty())
        .take(12)
        .collect();
    let final_list = if cleaned.is_empty() {
        default_pop_bookmarks()
    } else {
        cleaned
    };
    let updated = {
        let mut s = state.settings.lock().map_err(|e| e.to_string())?;
        s.pop_browser_bookmarks = final_list.clone();
        s.clone()
    };
    persist_settings(&state, &updated)?;
    Ok(final_list)
}

#[tauri::command]
fn list_diagnostic_logs_cmd(state: State<'_, AppState>) -> Result<Vec<DiagnosticLogEntry>, String> {
    let lg = state.logger.lock().map_err(|e| e.to_string())?;
    Ok(lg.entries_newest_first())
}

#[tauri::command]
fn clear_diagnostic_logs_cmd(state: State<'_, AppState>) -> Result<(), String> {
    let mut lg = state.logger.lock().map_err(|e| e.to_string())?;
    lg.clear();
    Ok(())
}

#[tauri::command]
fn get_error_catalog_cmd() -> Vec<ErrorCodeSpec> {
    error_catalog()
}

#[tauri::command]
fn get_log_file_path_cmd() -> String {
    default_log_path().display().to_string()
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
    let mut loaded_settings: PersistedSettings = store_inst
        .load_setting(SETTINGS_KEY)
        .ok()
        .flatten()
        .or_else(|| store_inst.load_setting("mcm_settings_v2").ok().flatten())
        .or_else(|| store_inst.load_setting("mcm_settings_v1").ok().flatten())
        .unwrap_or_default();
    if loaded_settings.telemetry_consent.anonymous_client_id == "anon-local-seed"
        || loaded_settings
            .telemetry_consent
            .anonymous_client_id
            .trim()
            .is_empty()
    {
        loaded_settings.telemetry_consent.anonymous_client_id = fresh_anon_id();
    }
    let _ = sync_character_slot_to_store(&store_inst, &loaded_settings, 1);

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
    eng_inst.set_character_name(&loaded_settings.active_character, false);
    eng_inst.set_active_hud_mode(&loaded_settings.hud_mode);

    let engine = Arc::new(Mutex::new(eng_inst));
    let store = Arc::new(Mutex::new(store_inst));
    let settings = Arc::new(Mutex::new(loaded_settings));
    let logger = Arc::new(Mutex::new(DiagnosticLogger::new(250)));
    if !sqlite_on_disk {
        record_diag(
            &logger,
            "MCM-DB-401",
            "Opened in-memory SQLite fallback (sessions.db unavailable)",
        );
    }
    let buffers = Arc::new(Mutex::new(CaptureBuffers {
        last_status_roi: None,
        last_minimap_roi: None,
        pending_full_snapshot: false,
        pending_meso_scan: false,
        pending_key_scan: false,
        pending_quest_scan_mode: None,
        pending_market_scan: false,
        pending_pricer_scan: false,
        auto_open_pricer_browser: false,
        last_meso_status: String::new(),
        last_key_scan_report: None,
        last_quest_scan_report: None,
        last_market_scan_report: None,
        last_priced_item: None,
        last_pricer_status: String::new(),
        last_snapshot_path: None,
    }));
    let simulator_mode = Arc::new(Mutex::new(using_sim));
    let app_handle_slot: Arc<Mutex<Option<AppHandle>>> = Arc::new(Mutex::new(None));

    let bg_engine = Arc::clone(&engine);
    let bg_store = Arc::clone(&store);
    let bg_settings = Arc::clone(&settings);
    let bg_buffers = Arc::clone(&buffers);
    let bg_logger = Arc::clone(&logger);
    let bg_app_slot = Arc::clone(&app_handle_slot);
    thread::spawn(move || {
        let parser = StatusRowParser::default();
        let mut gate = MapChangeGate::default();
        let mut status_ocr_gate = MapChangeGate::new(1);
        let mut buff_ocr_gate = MapChangeGate::new(1);
        let mut world_map_gate = MapChangeGate::new(2);
        let mut win_ocr = WinRtMapOcr::new().ok();
        let ocr_ready = win_ocr
            .as_ref()
            .map(|o| o.is_engine_available())
            .unwrap_or(false);
        if !using_sim && !ocr_ready {
            record_diag(
                &bg_logger,
                "MCM-OCR-201",
                "WinRT OcrEngine unavailable (install English OCR pack in Windows Settings)",
            );
        }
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
                let need_ign_probe = tick_count % 8 == 1;
                if (reading.quality != ReadQuality::Valid || need_ign_probe)
                    && status_ocr_gate.should_run_ocr(&status_roi)
                {
                    if let Some(ocr) = win_ocr.as_mut() {
                        let ocr_t0 = Instant::now();
                        if let Some(raw_hud) = ocr.read_hud_mask(&status_roi) {
                            let ocr_us = ocr_t0.elapsed().as_micros() as u64;
                            let ocr_read =
                                parse_ocr_status_reading(&raw_hud, ts, ocr_us, fallback_lv);
                            if reading.quality != ReadQuality::Valid
                                && ocr_read.quality != ReadQuality::Rejected
                            {
                                reading = ocr_read;
                                parser_src = "WinRT HUD Mask";
                            } else if reading.character_name.is_none() {
                                reading.character_name = ocr_read.character_name;
                            }
                        }
                    }
                }
                let auto_switch_ign = if let Ok(mut eng) = bg_engine.lock() {
                    {
                        let d = eng.diagnostics_mut();
                        d.window_attached = true;
                        d.capture_method = source.capture_method_label().to_string();
                        d.hud_parser_source = parser_src.to_string();
                        d.status_roi_size = Some((status_roi.width, status_roi.height));
                    }
                    eng.set_roi_preview(&status_roi, win_title.clone());
                    eng.ingest(&reading);
                    let snap = eng.snapshot();
                    if snap.character_auto_detected {
                        Some(snap.character_name)
                    } else {
                        None
                    }
                } else {
                    None
                };
                if let Some(ign) = auto_switch_ign {
                    let cur_char = bg_settings
                        .lock()
                        .ok()
                        .map(|s| s.active_character.clone())
                        .unwrap_or_default();
                    if !ign.eq_ignore_ascii_case(&cur_char) {
                        let _ = perform_character_switch(
                            &bg_engine,
                            &bg_store,
                            &bg_settings,
                            &ign,
                            true,
                        );
                        record_diag(
                            &bg_logger,
                            "MCM-DB-403",
                            format!("Auto-switched character profile to '{ign}'"),
                        );
                    }
                }
                if reading.quality == ReadQuality::Rejected && !using_sim {
                    record_diag(
                        &bg_logger,
                        "MCM-OCR-202",
                        format!("Status strip rejected: '{}'", reading.raw_text),
                    );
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
                drop(eng);
                if !using_sim && win_title.is_none() {
                    record_diag(
                        &bg_logger,
                        "MCM-CAP-101",
                        "Searching for visible MapleStoryClass window",
                    );
                }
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
                                        let pre_snap = eng.snapshot();
                                        if let Some(run) = eng.set_map_name(matched.name) {
                                            if let Ok(st) = bg_store.lock() {
                                                let _ = st.insert_run(&run);
                                                if let Ok(cfg_s) = bg_settings.lock() {
                                                    stage_telemetry_if_opted_in(
                                                        &st, &cfg_s, &run, &pre_snap,
                                                    );
                                                }
                                                if let Ok(runs) = st.list_runs(500) {
                                                    eng.diagnostics_mut().saved_runs_count =
                                                        runs.len();
                                                }
                                            }
                                        }
                                    }
                                }
                            } else {
                                if !raw_trimmed.is_empty() {
                                    record_diag(
                                        &bg_logger,
                                        "MCM-OCR-204",
                                        format!("Unmatched minimap OCR '{raw_trimmed}'"),
                                    );
                                }
                                if let Ok(mut eng) = bg_engine.lock() {
                                    eng.diagnostics_mut().minimap_raw_ocr = raw_trimmed;
                                }
                            }
                        }
                    }
                }
                if let Ok(mut bufs) = bg_buffers.lock() {
                    bufs.last_minimap_roi = Some(minimap_roi);
                }
            }

            // Lightweight top-right Buff & Potion Cooldown countdown OCR (tiny 340x52 strip).
            let (check_buffs, check_wm) = bg_settings
                .lock()
                .ok()
                .map(|s| (s.buff_alert_enabled, s.auto_open_world_map))
                .unwrap_or((true, false));

            if check_buffs && tick_count % 2 == 0 {
                if let Some(buff_mask) = source.capture_buff_bar() {
                    let bright = buff_mask.pixels.iter().filter(|&&v| v >= 180).count();
                    if bright < 10 {
                        if let Ok(mut eng) = bg_engine.lock() {
                            eng.set_detected_buff_secs(Vec::new());
                        }
                    } else if buff_ocr_gate.should_run_ocr(&buff_mask) {
                        if let Some(ocr) = win_ocr.as_mut() {
                            if let Some(raw_buffs) = ocr.read_hud_mask(&buff_mask) {
                                let secs = parse_buff_countdown_ocr(&raw_buffs);
                                if let Ok(mut eng) = bg_engine.lock() {
                                    eng.set_detected_buff_secs(secs);
                                }
                            }
                        }
                    }
                }
            }

            // Detect party size every 3 ticks; check World Map ONLY if explicitly toggled ON.
            if tick_count % 3 == 0 {
                if let Some(detected_party) = source.capture_party_size() {
                    if let Ok(mut eng) = bg_engine.lock() {
                        eng.set_auto_party_size(detected_party);
                    }
                }
                if check_wm {
                    if let Some(full) = source.capture_full_frame() {
                        let wm_h = ((full.height * 22) / 100).max(32).min(full.height);
                        if let Ok(top_band) = full.crop(Rect::new(0, 0, full.width, wm_h)) {
                            if world_map_gate.should_run_ocr(&top_band) {
                                let is_wm = win_ocr
                                    .as_mut()
                                    .and_then(|o| o.read_title(&top_band))
                                    .map(|txt| txt.to_ascii_lowercase().contains("world map"))
                                    .unwrap_or(false);
                                if let Ok(mut eng) = bg_engine.lock() {
                                    eng.diagnostics_mut().world_map_open = is_wm;
                                }
                            }
                        }
                    }
                }
            }

            // Handle on-demand snapshot, Meso, Key Config, Quest, Market, or Auto-Pricer OCR.
            let (
                want_full,
                want_mesos,
                want_keys,
                want_quest_mode,
                want_market,
                want_pricer,
                pricer_open_web,
            ) = bg_buffers
                .lock()
                .map(|mut b| {
                    let f = b.pending_full_snapshot;
                    let m = b.pending_meso_scan;
                    let k = b.pending_key_scan;
                    let q = b.pending_quest_scan_mode.take();
                    let mk = b.pending_market_scan;
                    let pr = b.pending_pricer_scan;
                    let pw = b.auto_open_pricer_browser;
                    b.pending_full_snapshot = false;
                    b.pending_meso_scan = false;
                    b.pending_key_scan = false;
                    b.pending_market_scan = false;
                    b.pending_pricer_scan = false;
                    b.auto_open_pricer_browser = false;
                    (f, m, k, q, mk, pr, pw)
                })
                .unwrap_or((false, false, false, None, false, false, false));
            if want_full
                || want_mesos
                || want_keys
                || want_quest_mode.is_some()
                || want_market
                || want_pricer
            {
                if let Some(full) = source.capture_full_frame() {
                    if want_full {
                        let dir = calibration_dir();
                        let _ = std::fs::create_dir_all(&dir);
                        let _ = full.save_png(dir.join("full_client.png"));
                    }
                    if want_mesos {
                        let mut status_msg = "Inventory MESO label not visible".to_string();
                        if let Some(ocr) = win_ocr.as_mut() {
                            if let Some(raw_screen) = ocr.read_title(&full) {
                                if let Some(mesos) = extract_mesos_from_ocr_text(&raw_screen) {
                                    if let Ok(mut eng) = bg_engine.lock() {
                                        let in_town = is_town_map(&eng.snapshot().map_name);
                                        eng.observe_mesos(mesos, in_town);
                                    }
                                    status_msg = format!("Synced: {} mesos", mesos);
                                } else {
                                    record_diag(
                                        &bg_logger,
                                        "MCM-OCR-205",
                                        "Inventory MESO digits not found in frame",
                                    );
                                }
                            }
                        }
                        if let Ok(mut b) = bg_buffers.lock() {
                            b.last_meso_status = status_msg;
                        }
                    }
                    if want_keys {
                        let raw_screen = win_ocr
                            .as_mut()
                            .and_then(|o| o.read_title(&full))
                            .unwrap_or_default();
                        if let Ok(st) = bg_store.lock() {
                            let mut active_prof =
                                st.get_active_keybind_profile().unwrap_or_default();
                            let rep = parse_key_settings_ocr(&raw_screen, &active_prof.bindings);
                            if !rep.changes.is_empty() {
                                active_prof.bindings = rep.merged.clone();
                                active_prof.updated_at_ms = now_epoch_ms();
                                let _ = st.upsert_keybind_profile(&active_prof);
                            } else {
                                record_diag(
                                    &bg_logger,
                                    "MCM-OCR-205",
                                    "Key Config scan matched 0 action bindings",
                                );
                            }
                            if let Ok(mut b) = bg_buffers.lock() {
                                b.last_key_scan_report = Some(rep);
                            }
                        }
                    }
                    if let Some(q_mode) = want_quest_mode {
                        let raw_screen = win_ocr
                            .as_mut()
                            .and_then(|o| o.read_title(&full))
                            .unwrap_or_default();
                        let cur_lv = bg_engine
                            .lock()
                            .ok()
                            .map(|e| e.snapshot().level)
                            .unwrap_or(1);
                        let mut rep_out = QuestScanReport::default();
                        let mut saved_cfg: Option<PersistedSettings> = None;
                        if let Ok(mut s) = bg_settings.lock() {
                            let s_ref = &mut *s;
                            rep_out = apply_quest_ocr_scan(
                                &raw_screen,
                                &q_mode,
                                &mut s_ref.completed_quest_ids,
                                &mut s_ref.in_progress_quest_ids,
                            );
                            if rep_out.newly_added_count > 0 {
                                saved_cfg = Some(s_ref.clone());
                            }
                        }
                        if rep_out.matched_ids.is_empty() {
                            record_diag(
                                &bg_logger,
                                "MCM-OCR-205",
                                format!("Quest Log ({q_mode}) scan matched 0 known quests"),
                            );
                        }
                        if let Some(ref cfg) = saved_cfg {
                            if let Ok(st) = bg_store.lock() {
                                let _ = sync_character_slot_to_store(&st, cfg, cur_lv);
                            }
                        }
                        if let Ok(mut b) = bg_buffers.lock() {
                            b.last_quest_scan_report = Some(rep_out);
                        }
                    }
                    if want_market {
                        let raw_screen = win_ocr
                            .as_mut()
                            .and_then(|o| o.read_title(&full))
                            .unwrap_or_default();
                        let mut m_rep = MarketScanReport::default();
                        if let Ok(st) = bg_store.lock() {
                            let mut watches: Vec<MarketWatchItem> = st
                                .load_setting(MARKET_WATCH_KEY)
                                .ok()
                                .flatten()
                                .unwrap_or_default();
                            let now = now_epoch_ms();
                            m_rep = evaluate_market_watch_ocr(&raw_screen, &mut watches, now);
                            let _ = st.save_setting(MARKET_WATCH_KEY, &watches);
                        }
                        if m_rep.matched_items.is_empty() {
                            record_diag(
                                &bg_logger,
                                "MCM-PRC-303",
                                "Market Watch screen OCR found 0 watched items with prices",
                            );
                        }
                        if let Ok(mut b) = bg_buffers.lock() {
                            b.last_market_scan_report = Some(m_rep);
                        }
                    }
                    if want_pricer {
                        let (done_quests, pref_site) = bg_settings
                            .lock()
                            .ok()
                            .map(|s| {
                                (
                                    s.completed_quest_ids.clone(),
                                    s.preferred_pricer_site.clone(),
                                )
                            })
                            .unwrap_or_else(|| (Vec::new(), default_pricer_site()));
                        let tooltip_roi = detect_item_tooltip_roi(&full);
                        let cropped = tooltip_roi.and_then(|r| full.crop(r).ok());
                        let target_img = cropped.as_ref().unwrap_or(&full);
                        let raw_tip = win_ocr
                            .as_mut()
                            .and_then(|o| o.read_title(target_img))
                            .unwrap_or_default();
                        if let Some(parsed) = parse_item_tooltip_ocr(&raw_tip, &done_quests) {
                            if let Some(ref code) = parsed.diagnostic_code {
                                record_diag(
                                    &bg_logger,
                                    code,
                                    format!("Tooltip OCR raw title '{}'", parsed.raw_title),
                                );
                            }
                            let url = resolve_pricer_url(&parsed, &pref_site);
                            let status = format!(
                                "✓ {} ({:.0}% match){}",
                                parsed.canonical_name,
                                parsed.match_confidence * 100.0,
                                if tooltip_roi.is_some() {
                                    " · Tooltip Box Locked"
                                } else {
                                    ""
                                }
                            );
                            if let Ok(mut b) = bg_buffers.lock() {
                                b.last_priced_item = Some(parsed);
                                b.last_pricer_status = status;
                            }
                            if pricer_open_web {
                                let app_opt =
                                    bg_app_slot.lock().ok().and_then(|g| g.as_ref().cloned());
                                if let Some(app_h) = app_opt {
                                    let lg_c = Arc::clone(&bg_logger);
                                    thread::spawn(move || {
                                        let _ = open_or_toggle_web_overlay(
                                            &app_h,
                                            Some(url),
                                            Some(&lg_c),
                                        );
                                    });
                                }
                            }
                        } else {
                            record_diag(
                                &bg_logger,
                                "MCM-PRC-301",
                                "No item tooltip text detected in MapleStory frame",
                            );
                            if let Ok(mut b) = bg_buffers.lock() {
                                b.last_pricer_status =
                                    "[MCM-PRC-301] Hover cursor over an item in MapleStory first."
                                        .to_string();
                            }
                        }
                    }
                } else {
                    record_diag(
                        &bg_logger,
                        "MCM-CAP-104",
                        "Full-frame capture returned None during on-demand scan",
                    );
                    if let Some(q_mode) = want_quest_mode {
                        if let Ok(mut b) = bg_buffers.lock() {
                            b.last_quest_scan_report = Some(QuestScanReport {
                                mode: q_mode,
                                detected_tab: "None".to_string(),
                                message:
                                    "[MCM-CAP-104] MapleStory not found — open Quest Log (Q) first."
                                        .to_string(),
                                ..QuestScanReport::default()
                            });
                        }
                    }
                    if want_market {
                        if let Ok(mut b) = bg_buffers.lock() {
                            b.last_market_scan_report = Some(MarketScanReport {
                                message:
                                    "[MCM-CAP-104] MapleStory not found — open FM or paste text."
                                        .to_string(),
                                ..MarketScanReport::default()
                            });
                        }
                    }
                    if want_pricer {
                        if let Ok(mut b) = bg_buffers.lock() {
                            b.last_pricer_status =
                                "[MCM-CAP-104] MapleStory window not visible — hover item in-game."
                                    .to_string();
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

    let (startup_mode, startup_hotkeys) = settings
        .lock()
        .ok()
        .map(|s| {
            let (dw, dh, dec) = default_size_for_mode(&s.hud_mode);
            let (w, h) = s
                .custom_window_sizes
                .get(&s.hud_mode)
                .copied()
                .unwrap_or((dw, dh));
            ((w, h, dec), s.hotkeys_enabled)
        })
        .unwrap_or(((504.0, 780.0, true), true));

    let (sc_lock, sc_meow, sc_pause, sc_reset, sc_view, sc_price) = overlay_shortcuts();
    let hk_engine = Arc::clone(&engine);
    let hk_store = Arc::clone(&store);
    let hk_settings = Arc::clone(&settings);
    let hk_buffers = Arc::clone(&buffers);
    let hk_logger = Arc::clone(&logger);
    let setup_logger = Arc::clone(&logger);
    let setup_app_slot = Arc::clone(&app_handle_slot);

    tauri::Builder::default()
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(move |app, shortcut, event| {
                    if event.state != ShortcutState::Pressed {
                        return;
                    }
                    if shortcut == &sc_lock {
                        let next = hk_engine
                            .lock()
                            .map(|mut e| {
                                let n = !e.click_through();
                                e.set_click_through(n);
                                n
                            })
                            .unwrap_or(false);
                        if let Some(win) = app.get_webview_window("main") {
                            if let Err(err) = win.set_ignore_cursor_events(next) {
                                record_diag(&hk_logger, "MCM-HK-502", format!("{err}"));
                            }
                        }
                    } else if shortcut == &sc_meow {
                        let app_c = app.clone();
                        let lg_c = Arc::clone(&hk_logger);
                        thread::spawn(move || {
                            let _ = open_or_toggle_web_overlay(&app_c, None, Some(&lg_c));
                        });
                    } else if shortcut == &sc_price {
                        if let Ok(mut b) = hk_buffers.lock() {
                            b.pending_pricer_scan = true;
                            b.auto_open_pricer_browser = true;
                            b.last_pricer_status =
                                "Scanning hovered item -> MesoWatch...".to_string();
                        };
                    } else if shortcut == &sc_pause {
                        if let Ok(mut eng) = hk_engine.lock() {
                            eng.toggle_manual_pause();
                        };
                    } else if shortcut == &sc_reset {
                        if let Ok(mut eng) = hk_engine.lock() {
                            let pre_snap = eng.snapshot();
                            if let Some(run) = eng.finish_and_reset() {
                                if let Ok(st) = hk_store.lock() {
                                    let _ = st.insert_run(&run);
                                    if let Ok(s) = hk_settings.lock() {
                                        stage_telemetry_if_opted_in(&st, &s, &run, &pre_snap);
                                    }
                                    if let Ok(runs) = st.list_runs(500) {
                                        eng.diagnostics_mut().saved_runs_count = runs.len();
                                    }
                                }
                            }
                        };
                    } else if shortcut == &sc_view {
                        let next_info = hk_settings.lock().ok().map(|mut s| {
                            let next_mode = match s.hud_mode.as_str() {
                                "expanded" => "card",
                                "card" => "bar",
                                "bar" => "mini",
                                _ => "expanded",
                            }
                            .to_string();
                            s.hud_mode = next_mode.clone();
                            let (dw, dh, dec) = default_size_for_mode(&next_mode);
                            let (w, h) = s
                                .custom_window_sizes
                                .get(&next_mode)
                                .copied()
                                .filter(|&(cw, ch)| !is_legacy_default_size(&next_mode, cw, ch))
                                .unwrap_or((dw, dh));
                            (next_mode, w, h, dec, s.clone())
                        });
                        if let Some((next_mode, w, h, dec, cloned_s)) = next_info {
                            let lv = hk_engine
                                .lock()
                                .ok()
                                .map(|mut eng| {
                                    eng.set_active_hud_mode(next_mode);
                                    eng.snapshot().level
                                })
                                .unwrap_or(1);
                            if let Ok(st) = hk_store.lock() {
                                let _ = sync_character_slot_to_store(&st, &cloned_s, lv);
                            }
                            if let Some(win) = app.get_webview_window("main") {
                                let _ = win.set_decorations(dec);
                                let _ = win.set_size(Size::Logical(LogicalSize::new(w, h)));
                                let _ = win.set_always_on_top(true);
                            }
                        }
                    }
                })
                .build(),
        )
        .setup(move |app| {
            if let Ok(mut slot) = setup_app_slot.lock() {
                *slot = Some(app.handle().clone());
            }
            if let Some(win) = app.get_webview_window("main") {
                let sz = LogicalSize::new(startup_mode.0, startup_mode.1);
                let _ = win.set_decorations(startup_mode.2);
                let _ = win.set_size(Size::Logical(sz));
                let _ = win.set_always_on_top(true);
                let app_exit = app.handle().clone();
                win.on_window_event(move |ev| {
                    if matches!(ev, WindowEvent::Destroyed) {
                        app_exit.exit(0);
                    }
                });
            }
            apply_global_shortcuts(app.handle(), startup_hotkeys, Some(&setup_logger));
            Ok(())
        })
        .manage(AppState {
            engine,
            store,
            settings,
            buffers,
            logger,
            simulator_mode,
        })
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            get_settings,
            set_dev_mode,
            toggle_pause,
            reset_session,
            save_run_to_db_cmd,
            update_ammo_profile,
            update_critical_recovery,
            update_skill_benefits,
            update_potion_loadout,
            update_session_settings,
            set_map_name,
            snapshot_inventory_mesos,
            save_calibration_snapshot,
            set_hud_window_mode,
            save_window_size,
            sync_window_docking,
            set_click_through,
            set_hotkeys_enabled_cmd,
            toggle_web_overlay_cmd,
            list_characters_cmd,
            switch_character_cmd,
            delete_character_cmd,
            list_market_watches_cmd,
            upsert_market_watch_cmd,
            delete_market_watch_cmd,
            ack_market_watch_alert_cmd,
            scan_market_screen_cmd,
            get_last_market_scan_cmd,
            check_market_text_cmd,
            scan_hovered_item_cmd,
            get_last_priced_item_cmd,
            price_item_by_name_cmd,
            set_preferred_pricer_site_cmd,
            save_pop_browser_bookmarks_cmd,
            list_diagnostic_logs_cmd,
            clear_diagnostic_logs_cmd,
            get_error_catalog_cmd,
            get_log_file_path_cmd,
            search_map_buddy_cmd,
            get_safe_sell_items,
            toggle_quest_completed,
            toggle_quest_in_progress_cmd,
            clear_synced_quests_cmd,
            scan_quest_window_cmd,
            get_last_quest_scan_cmd,
            calc_hit_rate_cmd,
            list_keybind_profiles_cmd,
            save_keybind_profile_cmd,
            activate_keybind_profile_cmd,
            delete_keybind_profile_cmd,
            scan_key_config_cmd,
            get_last_key_scan_cmd,
            update_telemetry_consent_cmd,
            rotate_anonymous_id_cmd,
            preview_telemetry_payload_cmd,
            list_telemetry_outbox_cmd,
            clear_telemetry_outbox_cmd,
            list_history,
            map_summaries,
            export_csv,
            is_simulator_mode,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Maple Classic Meter");
}
