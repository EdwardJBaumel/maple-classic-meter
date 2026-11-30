use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::economics::{EconomicsConfig, EconomicsEngine, EconomicsTotals, VitalsEvent};
use crate::exp_table::exp_to_next;
use crate::frame::{LumaImage, Rect};
use crate::inventory::{MesoSnapshotEvent, MesoTracker};
use crate::maps::is_town_map;
use crate::status_row::{ReadQuality, StatusReading};

/// Platform-agnostic frame capture trait implemented by `capture-win` and `capture-mock`.
pub trait FrameSource: Send {
    fn capture_status_row(&mut self) -> Option<(LumaImage, u64)>;
    fn capture_minimap_title(&mut self) -> Option<LumaImage> {
        None
    }
    fn capture_inventory_mesos(&mut self) -> Option<LumaImage> {
        None
    }
    fn capture_party_size(&mut self) -> Option<u8> {
        None
    }
    fn capture_buff_bar(&mut self) -> Option<LumaImage> {
        None
    }
    fn capture_full_frame(&mut self) -> Option<LumaImage> {
        None
    }
    fn window_title(&self) -> Option<String> {
        None
    }
    fn capture_method_label(&self) -> &'static str {
        "Mock"
    }
}

/// Platform-agnostic lightweight OCR trait for map names (WinRT `Windows.Media.Ocr` on Windows).
pub trait MapOcrProvider: Send {
    fn read_title(&mut self, minimap_title_roi: &LumaImage) -> Option<String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RunState {
    Idle,
    Running,
    AutoPaused,
    ManuallyPaused,
}

fn default_true() -> bool {
    true
}

fn default_char_name() -> String {
    "Default".to_string()
}

fn default_hud_mode() -> String {
    "expanded".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionConfig {
    pub idle_pause_ms: u64,
    pub rolling_window_ms: u64,
    pub no_reset_on_map_change: bool,
    pub economics: EconomicsConfig,
    /// Optional average mob EXP on current map to estimate kills/hr.
    pub avg_mob_exp: Option<f64>,
    pub class_name: String,
    pub party_size: u8,
    /// Auto-detect party size from Classic party HUD HP bars when true.
    #[serde(default = "default_true")]
    pub auto_detect_party: bool,
    /// Optional single-tick EXP jump threshold requiring 2-frame confirmation (rejects OCR spikes).
    #[serde(default)]
    pub max_unconfirmed_exp_jump: Option<u64>,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            idle_pause_ms: 15_000,
            rolling_window_ms: 300_000, // 5 minutes
            no_reset_on_map_change: false,
            economics: EconomicsConfig::default(),
            avg_mob_exp: None,
            class_name: "Night Walker".to_string(),
            party_size: 1,
            auto_detect_party: true,
            max_unconfirmed_exp_jump: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateSample {
    pub elapsed_secs: u64,
    pub exp_per_hr: f64,
    pub net_mesos_per_hr: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompletedRun {
    pub id: Option<i64>,
    pub started_at_ms: u64,
    pub ended_at_ms: u64,
    pub active_secs: u64,
    pub map_name: String,
    pub level_start: u8,
    pub level_end: u8,
    pub class_name: String,
    pub party_size: u8,
    pub exp_gained: u64,
    pub exp_per_hr: f64,
    pub gross_mesos: u64,
    pub potion_cost: u64,
    pub ammo_cost: u64,
    pub etc_value: u64,
    pub net_mesos_per_hr: f64,
    pub notes: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InspectorSnapshot {
    pub raw_text: String,
    pub quality: ReadQuality,
    pub confidence: f32,
    pub parse_us: u64,
    pub scale_factor: f32,
    pub filter_mode: String,
    pub glyph_count: usize,
    pub last_roi: Option<Rect>,
    pub valid_frames: u64,
    pub rejected_frames: u64,
    #[serde(default)]
    pub spikes_rejected: u64,
    #[serde(default)]
    pub captured_window_title: Option<String>,
    #[serde(default)]
    pub roi_preview_data_url: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DevDiagnostics {
    pub capture_backend: String,
    pub capture_method: String,
    pub window_attached: bool,
    pub ocr_available: bool,
    pub hud_parser_source: String,
    pub status_roi_size: Option<(u32, u32)>,
    pub minimap_roi_size: Option<(u32, u32)>,
    pub minimap_raw_ocr: String,
    pub minimap_match_score: f32,
    pub minimap_preview_data_url: Option<String>,
    pub tick_count: u64,
    pub loop_interval_ms: u64,
    pub meso_synced: bool,
    pub last_meso_balance: Option<u64>,
    pub last_meso_status: String,
    pub sqlite_ok: bool,
    pub saved_runs_count: usize,
    #[serde(default)]
    pub world_map_open: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionSnapshot {
    pub state: RunState,
    pub map_name: String,
    pub in_town: bool,
    #[serde(default = "default_char_name")]
    pub character_name: String,
    #[serde(default)]
    pub character_auto_detected: bool,
    #[serde(default)]
    pub click_through: bool,
    #[serde(default = "default_hud_mode")]
    pub active_hud_mode: String,
    pub class_name: String,
    pub party_size: u8,
    pub auto_detect_party: bool,
    pub no_reset_on_map_change: bool,
    pub idle_pause_ms: u64,
    pub crit_dps_multiplier: f64,
    pub level: u8,
    pub hp: u32,
    pub hp_max: u32,
    pub mp: u32,
    pub mp_max: u32,
    pub exp: u64,
    pub exp_cap: u64,
    pub exp_pct: f64,
    pub active_secs: u64,
    pub exp_gained: u64,
    pub exp_per_hr: f64,
    pub rolling_5m_exp_per_hr: f64,
    pub time_to_level_secs: Option<u64>,
    pub estimated_kills_per_hr: Option<f64>,
    pub gross_mesos: u64,
    pub gross_mesos_per_hr: f64,
    pub potion_cost: u64,
    pub potion_cost_per_hr: f64,
    #[serde(default)]
    pub hp_potion_cost_per_hr: f64,
    #[serde(default)]
    pub mp_potion_cost_per_hr: f64,
    #[serde(default)]
    pub mesos_per_hp: f64,
    #[serde(default)]
    pub mesos_per_mp: f64,
    #[serde(default)]
    pub hits_taken: u32,
    #[serde(default)]
    pub hits_per_min: f64,
    #[serde(default)]
    pub total_hp_lost: u64,
    #[serde(default)]
    pub avg_damage_per_hit: f64,
    #[serde(default)]
    pub detected_buff_secs: Vec<u32>,
    pub ammo_cost: u64,
    pub ammo_cost_per_hr: f64,
    pub etc_value: u64,
    pub net_mesos: i64,
    pub net_mesos_per_hr: f64,
    pub economics: EconomicsTotals,
    pub recent_events: Vec<VitalsEvent>,
    pub sparkline: Vec<RateSample>,
    pub inspector: InspectorSnapshot,
    #[serde(default)]
    pub diagnostics: DevDiagnostics,
}

#[derive(Debug, Clone)]
struct ExpPoint {
    active_ms: u64,
    cumulative_exp_gained: u64,
}

/// Core session state machine combining validated EXP readings, HP/MP economics,
/// snapshot-only inventory mesos/ETC value, auto-pause, and rolling rate analytics.
#[derive(Debug, Clone)]
pub struct SessionEngine {
    config: SessionConfig,
    state: RunState,
    map_name: String,
    maps_visited: Vec<String>,
    started_at_ms: Option<u64>,
    last_tick_ms: Option<u64>,
    last_exp_gain_ms: Option<u64>,
    active_ms: u64,

    level_start: u8,
    current_level: u8,
    last_exp: Option<u64>,
    current_exp_pct: f64,
    exp_gained: u64,

    hp: u32,
    hp_max: u32,
    mp: u32,
    mp_max: u32,

    economics: EconomicsEngine,
    mesos: MesoTracker,
    etc_value: u64,

    rolling_points: VecDeque<ExpPoint>,
    sparkline: VecDeque<RateSample>,
    last_sparkline_sec: u64,

    valid_frames: u64,
    rejected_frames: u64,
    spikes_rejected: u64,
    pending_spike_exp: Option<(u8, u64)>,
    character_name: String,
    character_auto_detected: bool,
    pending_char_name: Option<(String, u8)>,
    click_through: bool,
    active_hud_mode: String,
    last_window_title: Option<String>,
    last_roi_preview: Option<String>,
    detected_buff_secs: Vec<u32>,
    last_inspector: InspectorSnapshot,
    last_diagnostics: DevDiagnostics,
}

impl SessionEngine {
    pub fn new(config: SessionConfig) -> Self {
        let econ = EconomicsEngine::new(config.economics.clone());
        Self {
            config,
            state: RunState::Idle,
            map_name: "Unknown Map".to_string(),
            maps_visited: Vec::new(),
            started_at_ms: None,
            last_tick_ms: None,
            last_exp_gain_ms: None,
            active_ms: 0,
            level_start: 1,
            current_level: 1,
            last_exp: None,
            current_exp_pct: 0.0,
            exp_gained: 0,
            hp: 0,
            hp_max: 0,
            mp: 0,
            mp_max: 0,
            economics: econ,
            mesos: MesoTracker::default(),
            etc_value: 0,
            rolling_points: VecDeque::with_capacity(512),
            sparkline: VecDeque::with_capacity(120),
            last_sparkline_sec: 0,
            valid_frames: 0,
            rejected_frames: 0,
            spikes_rejected: 0,
            pending_spike_exp: None,
            character_name: "Default".to_string(),
            character_auto_detected: false,
            pending_char_name: None,
            click_through: false,
            active_hud_mode: "expanded".to_string(),
            last_window_title: None,
            last_roi_preview: None,
            detected_buff_secs: Vec::new(),
            last_inspector: InspectorSnapshot {
                raw_text: String::new(),
                quality: ReadQuality::Rejected,
                confidence: 0.0,
                parse_us: 0,
                scale_factor: 1.0,
                filter_mode: "Sharp".to_string(),
                glyph_count: 0,
                last_roi: None,
                valid_frames: 0,
                rejected_frames: 0,
                spikes_rejected: 0,
                captured_window_title: None,
                roi_preview_data_url: None,
            },
            last_diagnostics: DevDiagnostics::default(),
        }
    }

    pub fn diagnostics_mut(&mut self) -> &mut DevDiagnostics {
        &mut self.last_diagnostics
    }

    pub fn config(&self) -> &SessionConfig {
        &self.config
    }

    pub fn set_config(&mut self, config: SessionConfig) {
        self.economics.set_config(config.economics.clone());
        self.config = config;
    }

    pub fn set_session_options(
        &mut self,
        class_name: String,
        party_size: u8,
        auto_detect_party: bool,
        no_reset_on_map_change: bool,
        idle_pause_ms: u64,
    ) {
        let trimmed = class_name.trim();
        if !trimmed.is_empty() {
            self.config.class_name = trimmed.to_string();
        }
        self.config.party_size = party_size.clamp(1, 6);
        self.config.auto_detect_party = auto_detect_party;
        self.config.no_reset_on_map_change = no_reset_on_map_change;
        self.config.idle_pause_ms = idle_pause_ms;
    }

    pub fn set_auto_party_size(&mut self, detected: u8) {
        if self.config.auto_detect_party {
            self.config.party_size = detected.clamp(1, 6);
        }
    }

    pub fn set_character_name(&mut self, name: impl Into<String>, auto_detected: bool) {
        let next = name.into();
        let trimmed = next.trim();
        if !trimmed.is_empty() {
            self.character_name = trimmed.to_string();
            self.character_auto_detected = auto_detected;
            self.pending_char_name = None;
        }
    }

    pub fn set_click_through(&mut self, enabled: bool) {
        self.click_through = enabled;
    }

    pub fn click_through(&self) -> bool {
        self.click_through
    }

    pub fn set_active_hud_mode(&mut self, mode: impl Into<String>) {
        self.active_hud_mode = mode.into();
    }

    pub fn set_roi_preview(&mut self, roi: &LumaImage, window_title: Option<String>) {
        self.last_window_title = window_title;
        self.last_roi_preview = roi.encode_png_data_url();
        self.last_inspector.captured_window_title = self.last_window_title.clone();
        self.last_inspector.roi_preview_data_url = self.last_roi_preview.clone();
    }

    pub fn set_map_name(&mut self, map_name: impl Into<String>) -> Option<CompletedRun> {
        let next = map_name.into();
        if next.is_empty() || next == self.map_name {
            return None;
        }
        let entering_town = is_town_map(&next);
        if self.map_name == "Unknown Map" || self.map_name == "Detecting map..." {
            self.map_name = next.clone();
            if !self.maps_visited.contains(&next) {
                self.maps_visited.push(next);
            }
            if entering_town && self.state == RunState::Running {
                self.state = RunState::AutoPaused;
            }
            return None;
        }
        if self.config.no_reset_on_map_change {
            if !self.maps_visited.contains(&next) {
                self.maps_visited.push(next);
            }
            self.map_name = self.maps_visited.join(" / ");
            if entering_town && self.state == RunState::Running {
                self.state = RunState::AutoPaused;
            }
            return None;
        }
        let finished = self.finish_and_reset();
        self.map_name = next.clone();
        self.maps_visited = vec![next];
        if entering_town {
            self.state = RunState::AutoPaused;
        }
        finished
    }

    /// Evaluates inactivity auto-pause even when frames are temporarily unavailable
    /// (e.g. during alt-tab, portal fade, or minimized game window).
    pub fn tick_idle(&mut self, now_ms: u64) {
        if self.state != RunState::Running || self.config.idle_pause_ms == 0 {
            return;
        }
        let reference = self.last_exp_gain_ms.or(self.started_at_ms);
        if let Some(last) = reference {
            if now_ms.saturating_sub(last) >= self.config.idle_pause_ms {
                self.state = RunState::AutoPaused;
            }
        }
    }

    pub fn set_etc_value(&mut self, value: u64) {
        self.etc_value = value;
    }

    pub fn toggle_manual_pause(&mut self) {
        self.state = match self.state {
            RunState::Running => RunState::ManuallyPaused,
            RunState::ManuallyPaused | RunState::AutoPaused | RunState::Idle => RunState::Running,
        };
    }

    pub fn start(&mut self) {
        if self.state != RunState::Running {
            self.state = RunState::Running;
        }
    }

    pub fn observe_mesos(&mut self, mesos: u64, in_town_or_trade: bool) -> MesoSnapshotEvent {
        self.mesos.observe_value(mesos, in_town_or_trade)
    }

    /// Ingest a single parsed status-row reading and advance the state machine.
    pub fn ingest(&mut self, reading: &StatusReading) -> Vec<VitalsEvent> {
        if reading.quality == ReadQuality::Rejected {
            self.rejected_frames += 1;
            self.update_inspector(reading);
            return Vec::new();
        }
        self.valid_frames += 1;
        self.update_inspector(reading);

        let now = reading.timestamp_ms;
        if let Some(ref ign) = reading.character_name {
            if ign.eq_ignore_ascii_case(&self.character_name) {
                self.pending_char_name = None;
            } else {
                let confirmed = match self.pending_char_name.as_mut() {
                    Some((prev, cnt)) if prev.eq_ignore_ascii_case(ign) => {
                        *cnt = cnt.saturating_add(1);
                        *cnt >= 3
                    }
                    _ => {
                        self.pending_char_name = Some((ign.clone(), 1));
                        false
                    }
                };
                if confirmed {
                    self.character_name = ign.clone();
                    self.character_auto_detected = true;
                    self.pending_char_name = None;
                }
            }
        }
        if let Some(hp) = reading.hp {
            self.hp = hp;
        }
        if let Some(hp_max) = reading.hp_max {
            self.hp_max = hp_max;
        }
        if let Some(mp) = reading.mp {
            self.mp = mp;
        }
        if let Some(mp_max) = reading.mp_max {
            self.mp_max = mp_max;
        }

        // Compute EXP delta (supporting raw EXP + Lv 57+ percentage-only bars + level-ups)
        let mut gained_this_tick: u64 = 0;
        if let Some(lv) = reading.level {
            if self.started_at_ms.is_none() {
                self.level_start = lv;
                self.current_level = lv;
            }
            let effective_exp = reading.exp.or_else(|| {
                reading.exp_pct.and_then(|pct| {
                    exp_to_next(lv)
                        .map(|cap| ((pct.clamp(0.0, 100.0) / 100.0) * cap as f64).round() as u64)
                })
            });
            if let Some(curr_exp) = effective_exp {
                if let Some(prev_exp) = self.last_exp {
                    let mut candidate_gain = 0u64;
                    let mut next_level = self.current_level;
                    if lv == self.current_level {
                        if curr_exp > prev_exp {
                            candidate_gain = curr_exp - prev_exp;
                        }
                    } else if lv == self.current_level.saturating_add(1) {
                        // Level-up transition: remainder of old level + progress into new level.
                        if let Some(old_cap) = exp_to_next(self.current_level) {
                            candidate_gain = old_cap.saturating_sub(prev_exp) + curr_exp;
                        }
                        next_level = lv;
                    }

                    let spike_limit = self.config.max_unconfirmed_exp_jump;
                    let is_spike = spike_limit.map(|lim| candidate_gain > lim).unwrap_or(false);
                    if is_spike {
                        let confirmed = matches!(
                            self.pending_spike_exp,
                            Some((p_lv, p_exp)) if p_lv == lv && curr_exp >= p_exp
                        );
                        if confirmed {
                            gained_this_tick = candidate_gain;
                            self.current_level = next_level;
                            self.last_exp = Some(curr_exp);
                            self.pending_spike_exp = None;
                        } else {
                            // Hold suspicious single-tick EXP jump for 2-frame confirmation.
                            self.pending_spike_exp = Some((lv, curr_exp));
                            self.spikes_rejected += 1;
                            self.last_inspector.spikes_rejected = self.spikes_rejected;
                        }
                    } else {
                        self.pending_spike_exp = None;
                        gained_this_tick = candidate_gain;
                        self.current_level = next_level;
                        self.last_exp = Some(curr_exp);
                    }
                } else {
                    self.current_level = lv;
                    self.last_exp = Some(curr_exp);
                }
            }
            if let Some(pct) = reading.exp_pct {
                self.current_exp_pct = pct;
            } else if let (Some(e), Some(cap)) = (effective_exp, exp_to_next(self.current_level)) {
                self.current_exp_pct = (e as f64 / cap as f64) * 100.0;
            }
        }

        if self.started_at_ms.is_none() {
            self.started_at_ms = Some(now);
            self.last_tick_ms = Some(now);
            if self.state == RunState::Idle && !is_town_map(&self.map_name) {
                self.state = RunState::Running;
            }
        }

        // Advance active clock and auto-pause logic (inactivity + town safe-zone pause)
        let dt_ms = self
            .last_tick_ms
            .map(|prev| now.saturating_sub(prev))
            .unwrap_or(0)
            .min(5_000);
        self.last_tick_ms = Some(now);

        if self.state != RunState::ManuallyPaused {
            if gained_this_tick > 0 {
                self.state = RunState::Running;
                self.last_exp_gain_ms = Some(now);
                self.exp_gained += gained_this_tick;
                self.active_ms += dt_ms;
            } else if is_town_map(&self.map_name) {
                self.state = RunState::AutoPaused;
            } else if self.state == RunState::Running {
                let reference = self.last_exp_gain_ms.or(self.started_at_ms);
                let idle_for = reference.map(|last| now.saturating_sub(last)).unwrap_or(0);
                if self.config.idle_pause_ms > 0 && idle_for >= self.config.idle_pause_ms {
                    self.state = RunState::AutoPaused;
                } else {
                    self.active_ms += dt_ms;
                }
            }
        }

        let is_active = self.state == RunState::Running;
        let events = self.economics.observe_vitals(
            reading.hp,
            reading.hp_max,
            reading.mp,
            reading.mp_max,
            is_active,
        );

        // Update rolling 5-min window & sparkline
        if is_active {
            self.rolling_points.push_back(ExpPoint {
                active_ms: self.active_ms,
                cumulative_exp_gained: self.exp_gained,
            });
            let cutoff = self.active_ms.saturating_sub(self.config.rolling_window_ms);
            while self
                .rolling_points
                .front()
                .map(|p| p.active_ms < cutoff)
                .unwrap_or(false)
            {
                self.rolling_points.pop_front();
            }

            let secs = self.active_ms / 1_000;
            if secs >= self.last_sparkline_sec + 5 || self.sparkline.is_empty() {
                self.last_sparkline_sec = secs;
                let snap = self.snapshot();
                if self.sparkline.len() >= 90 {
                    self.sparkline.pop_front();
                }
                self.sparkline.push_back(RateSample {
                    elapsed_secs: secs,
                    exp_per_hr: snap.rolling_5m_exp_per_hr,
                    net_mesos_per_hr: snap.net_mesos_per_hr,
                });
            }
        }

        events
    }

    pub fn snapshot(&self) -> SessionSnapshot {
        let active_secs = self.active_ms / 1_000;
        let hours = (self.active_ms as f64) / 3_600_000.0;
        let exp_per_hr = if hours > 1e-6 {
            self.exp_gained as f64 / hours
        } else {
            0.0
        };

        let rolling_5m_exp_per_hr = match (self.rolling_points.front(), self.rolling_points.back())
        {
            (Some(first), Some(last)) if last.active_ms > first.active_ms => {
                let d_exp = last
                    .cumulative_exp_gained
                    .saturating_sub(first.cumulative_exp_gained);
                let d_hr = (last.active_ms - first.active_ms) as f64 / 3_600_000.0;
                d_exp as f64 / d_hr
            }
            _ => exp_per_hr,
        };

        let exp_cap = exp_to_next(self.current_level).unwrap_or(1);
        let curr_exp = self.last_exp.unwrap_or(0);
        let remaining_exp = exp_cap.saturating_sub(curr_exp);
        let ttl_rate = if rolling_5m_exp_per_hr > 1.0 {
            rolling_5m_exp_per_hr
        } else {
            exp_per_hr
        };
        let time_to_level_secs = if ttl_rate > 1.0 {
            Some(((remaining_exp as f64 / ttl_rate) * 3600.0).round() as u64)
        } else {
            None
        };

        let estimated_kills_per_hr = self
            .config
            .avg_mob_exp
            .filter(|&m| m > 0.0)
            .map(|m| exp_per_hr / m);

        let econ = self.economics.totals().clone();
        let gross_mesos = self.mesos.total_looted();
        let potion_cost = econ.total_potion_cost();
        let ammo_cost = econ.ammo_cost;
        let net_mesos =
            (gross_mesos as i64 + self.etc_value as i64) - (potion_cost as i64 + ammo_cost as i64);

        let gross_mesos_per_hr = if hours > 1e-6 {
            gross_mesos as f64 / hours
        } else {
            0.0
        };
        let potion_cost_per_hr = if hours > 1e-6 {
            potion_cost as f64 / hours
        } else {
            0.0
        };
        let hp_net_cost = econ
            .hp_potion_cost
            .saturating_sub(econ.stat_offset_credit_applied);
        let hp_potion_cost_per_hr = if hours > 1e-6 {
            hp_net_cost as f64 / hours
        } else {
            0.0
        };
        let mp_potion_cost_per_hr = if hours > 1e-6 {
            econ.mp_potion_cost as f64 / hours
        } else {
            0.0
        };
        let item_bonus = self
            .config
            .economics
            .skill_benefits
            .improved_hp_recovery_bonus_pct;
        let mesos_per_hp = if econ.hp_restored_by_potions > 0 {
            hp_net_cost as f64 / econ.hp_restored_by_potions as f64
        } else {
            self.config
                .economics
                .potion_loadout
                .as_ref()
                .map(|l| l.mesos_per_hp(item_bonus))
                .unwrap_or(self.config.economics.fallback_meso_per_hp)
        };
        let mp_item_bonus = self
            .config
            .economics
            .skill_benefits
            .improved_mp_recovery_bonus_pct;
        let mesos_per_mp = if econ.mp_restored_by_potions > 0 {
            econ.mp_potion_cost as f64 / econ.mp_restored_by_potions as f64
        } else {
            self.config
                .economics
                .potion_loadout
                .as_ref()
                .map(|l| l.mesos_per_mp(self.mp_max.max(150), mp_item_bonus))
                .unwrap_or(self.config.economics.fallback_meso_per_mp)
        };
        let hits_taken = econ.hits_taken;
        let total_hp_lost = econ.total_hp_lost;
        let mins = (self.active_ms as f64) / 60_000.0;
        let hits_per_min = if mins > 1e-4 {
            hits_taken as f64 / mins
        } else {
            0.0
        };
        let avg_damage_per_hit = if hits_taken > 0 {
            total_hp_lost as f64 / hits_taken as f64
        } else {
            0.0
        };
        let ammo_cost_per_hr = if hours > 1e-6 {
            ammo_cost as f64 / hours
        } else {
            0.0
        };
        let net_mesos_per_hr = if hours > 1e-6 {
            net_mesos as f64 / hours
        } else {
            0.0
        };

        let in_town = is_town_map(&self.map_name);
        let crit_dps_multiplier = self.config.economics.effective_crit_dps_multiplier();

        let mut diagnostics = self.last_diagnostics.clone();
        if let Some(bal) = self.mesos.last_mesos() {
            diagnostics.meso_synced = true;
            diagnostics.last_meso_balance = Some(bal);
        }

        SessionSnapshot {
            state: self.state,
            map_name: self.map_name.clone(),
            in_town,
            character_name: self.character_name.clone(),
            character_auto_detected: self.character_auto_detected,
            click_through: self.click_through,
            active_hud_mode: self.active_hud_mode.clone(),
            class_name: self.config.class_name.clone(),
            party_size: self.config.party_size,
            auto_detect_party: self.config.auto_detect_party,
            no_reset_on_map_change: self.config.no_reset_on_map_change,
            idle_pause_ms: self.config.idle_pause_ms,
            crit_dps_multiplier,
            level: self.current_level,
            hp: self.hp,
            hp_max: self.hp_max,
            mp: self.mp,
            mp_max: self.mp_max,
            exp: curr_exp,
            exp_cap,
            exp_pct: self.current_exp_pct,
            active_secs,
            exp_gained: self.exp_gained,
            exp_per_hr,
            rolling_5m_exp_per_hr,
            time_to_level_secs,
            estimated_kills_per_hr,
            gross_mesos,
            gross_mesos_per_hr,
            potion_cost,
            potion_cost_per_hr,
            hp_potion_cost_per_hr,
            mp_potion_cost_per_hr,
            mesos_per_hp,
            mesos_per_mp,
            hits_taken,
            hits_per_min,
            total_hp_lost,
            avg_damage_per_hit,
            detected_buff_secs: self.detected_buff_secs.clone(),
            ammo_cost,
            ammo_cost_per_hr,
            etc_value: self.etc_value,
            net_mesos,
            net_mesos_per_hr,
            economics: econ,
            recent_events: self.economics.recent_events().to_vec(),
            sparkline: self.sparkline.iter().cloned().collect(),
            inspector: self.last_inspector.clone(),
            diagnostics,
        }
    }

    pub fn set_detected_buff_secs(&mut self, secs: Vec<u32>) {
        self.detected_buff_secs = secs;
    }

    pub fn archive_current_run(&self) -> CompletedRun {
        let snap = self.snapshot();
        CompletedRun {
            id: None,
            started_at_ms: self.started_at_ms.unwrap_or(0),
            ended_at_ms: self.last_tick_ms.unwrap_or(0),
            active_secs: snap.active_secs.max(1),
            map_name: snap.map_name,
            level_start: self.level_start,
            level_end: self.current_level,
            class_name: self.config.class_name.clone(),
            party_size: self.config.party_size,
            exp_gained: snap.exp_gained,
            exp_per_hr: snap.exp_per_hr,
            gross_mesos: snap.gross_mesos,
            potion_cost: snap.potion_cost,
            ammo_cost: snap.ammo_cost,
            etc_value: snap.etc_value,
            net_mesos_per_hr: snap.net_mesos_per_hr,
            notes: if self.character_name == "Default" {
                String::new()
            } else {
                self.character_name.clone()
            },
        }
    }

    pub fn finish_and_reset(&mut self) -> Option<CompletedRun> {
        let snap = self.snapshot();
        let has_activity = snap.exp_gained > 0
            || snap.gross_mesos > 0
            || snap.potion_cost > 0
            || snap.hits_taken > 0;
        let run = if snap.active_secs > 0 && has_activity {
            Some(self.archive_current_run())
        } else {
            None
        };

        self.started_at_ms = None;
        self.last_tick_ms = None;
        self.last_exp_gain_ms = None;
        self.active_ms = 0;
        self.level_start = self.current_level;
        self.last_exp = None;
        self.pending_spike_exp = None;
        self.exp_gained = 0;
        self.etc_value = 0;
        self.economics.reset();
        self.mesos.reset();
        self.rolling_points.clear();
        self.sparkline.clear();
        self.last_sparkline_sec = 0;
        self.state = RunState::Idle;
        run
    }

    fn update_inspector(&mut self, reading: &StatusReading) {
        self.last_inspector = InspectorSnapshot {
            raw_text: reading.raw_text.clone(),
            quality: reading.quality,
            confidence: reading.confidence,
            parse_us: reading.parse_us,
            scale_factor: reading.calibration.scale_factor,
            filter_mode: format!("{:?}", reading.calibration.filter_mode),
            glyph_count: reading.spans.len(),
            last_roi: reading.spans.first().map(|s| s.rect),
            valid_frames: self.valid_frames,
            rejected_frames: self.rejected_frames,
            spikes_rejected: self.spikes_rejected,
            captured_window_title: self.last_window_title.clone(),
            roi_preview_data_url: self.last_roi_preview.clone(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economics::AmmoProfile;
    use crate::status_row::StatusRowParser;

    #[test]
    fn session_handles_level_up_auto_pause_and_net_mesos() {
        let mut cfg = SessionConfig::default();
        cfg.economics.ammo = AmmoProfile::lucky_seven_kumbi();
        cfg.avg_mob_exp = Some(107.0); // Echopus
        let mut engine = SessionEngine::new(cfg);
        engine.set_map_name("Forgotten Hollow");
        engine.observe_mesos(1_000_000, false);

        let parser = StatusRowParser::default();
        let make = |text: &str, ts: u64| {
            let img = parser.glyph_bank().render_line(text, 12, 245, 5, 3, 1);
            parser.parse(&img, ts, None)
        };

        // Tick 0: Lv 49 near level-up (cap = 655,200; 655,000 = 99.97%)
        engine.ingest(&make("49 [2200/2500] [700/800] 655,000 [99.97%]", 0));
        // Tick 1 (+10s): Level-up to 50 with 300 EXP -> total gained = 200 + 300 = 500 EXP; -32 MP (2 casts = 600 mesos); +250 HP (Orange Potion = 150 mesos)
        engine.ingest(&make("50 [2450/2500] [668/800] 300 [0.04%]", 5_000));
        engine.observe_mesos(1_002_500, false);

        let snap = engine.snapshot();
        assert_eq!(snap.level, 50);
        assert_eq!(snap.exp_gained, 500);
        assert_eq!(snap.gross_mesos, 2_500);
        assert_eq!(snap.potion_cost, 150);
        assert_eq!(snap.ammo_cost, 600);
        assert_eq!(snap.net_mesos, 1_750);

        // Idle for >15s without EXP -> auto-pause
        engine.ingest(&make("50 [2450/2500] [668/800] 300 [0.04%]", 22_000));
        assert_eq!(engine.snapshot().state, RunState::AutoPaused);

        // Entering a town also auto-pauses immediately
        engine.set_map_name("Henesys");
        assert_eq!(engine.snapshot().state, RunState::AutoPaused);
        assert!(engine.snapshot().in_town);
    }

    #[test]
    fn tick_idle_pauses_even_without_new_frames() {
        let mut engine = SessionEngine::new(SessionConfig::default());
        engine.set_map_name("Forgotten Hollow");
        let parser = StatusRowParser::default();
        let img = parser.glyph_bank().render_line(
            "49 [2400/2500] [700/800] 100,000 [15.26%]",
            12,
            245,
            5,
            3,
            1,
        );
        engine.ingest(&parser.parse(&img, 1_000, None));
        assert_eq!(engine.snapshot().state, RunState::Running);
        engine.tick_idle(20_000);
        assert_eq!(engine.snapshot().state, RunState::AutoPaused);
    }

    #[test]
    fn exp_spike_guard_blocks_single_frame_glitch_and_accepts_confirmed_jump() {
        let cfg = SessionConfig {
            max_unconfirmed_exp_jump: Some(25_000),
            ..Default::default()
        };
        let mut engine = SessionEngine::new(cfg);
        let parser = StatusRowParser::default();
        let make = |text: &str, ts: u64| {
            let img = parser.glyph_bank().render_line(text, 12, 245, 5, 3, 1);
            parser.parse(&img, ts, None)
        };

        engine.ingest(&make("49 [2400/2500] [700/800] 100,000 [15.26%]", 0));
        // Single-frame OCR glitch (+400,000 EXP) must be held, not applied
        engine.ingest(&make("49 [2400/2500] [700/800] 500,000 [76.31%]", 1_000));
        assert_eq!(engine.snapshot().exp_gained, 0);
        assert_eq!(engine.snapshot().inspector.spikes_rejected, 1);

        // Next frame returns to real EXP (+107) -> glitch completely ignored
        engine.ingest(&make("49 [2400/2500] [700/800] 100,107 [15.28%]", 2_000));
        assert_eq!(engine.snapshot().exp_gained, 107);

        // Legit quest reward (+50,000 EXP) confirmed by 2 consecutive frames -> accepted
        engine.ingest(&make("49 [2400/2500] [700/800] 150,107 [22.91%]", 3_000));
        assert_eq!(engine.snapshot().exp_gained, 107);
        engine.ingest(&make("49 [2400/2500] [700/800] 150,107 [22.91%]", 4_000));
        assert_eq!(engine.snapshot().exp_gained, 50_107);
    }

    #[test]
    fn character_name_switch_requires_three_matching_ocr_frames() {
        use crate::status_row::parse_ocr_status_reading;
        let mut engine = SessionEngine::new(SessionConfig::default());
        assert_eq!(engine.snapshot().character_name, "Default");

        let mk = |ign: &str, ts: u64| {
            let line = format!("LV. 49 {ign} HP [2400/2500] MP [700/800] EXP 100,000 [15.26%]");
            parse_ocr_status_reading(&line, ts, 200, None)
        };

        engine.ingest(&mk("NightLordEd", 1_000));
        assert_eq!(engine.snapshot().character_name, "Default");
        // Single-frame OCR noise resets candidate instead of switching
        engine.ingest(&mk("NightLordEo", 2_000));
        assert_eq!(engine.snapshot().character_name, "Default");

        // 3 consecutive matching reads confirm character switch
        engine.ingest(&mk("NightLordEd", 3_000));
        engine.ingest(&mk("NightLordEd", 4_000));
        assert_eq!(engine.snapshot().character_name, "Default");
        engine.ingest(&mk("NightLordEd", 5_000));
        assert_eq!(engine.snapshot().character_name, "NightLordEd");
        assert!(engine.snapshot().character_auto_detected);
    }
}
