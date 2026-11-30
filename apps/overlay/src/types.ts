export type RunState = "Idle" | "Running" | "AutoPaused" | "ManuallyPaused";
export type ReadQuality = "Valid" | "Partial" | "Rejected";
export type HudMode = "expanded" | "card" | "bar" | "mini";
export type HudPlugin = "grind" | "map-buddy" | "timers";
export type QuestScanMode = "completed" | "in_progress" | "auto";

export interface RateSample {
  elapsed_secs: number;
  exp_per_hr: number;
  net_mesos_per_hr: number;
}

export interface EconomicsTotals {
  hp_potions_used: number;
  mp_potions_used: number;
  skill_heals_detected: number;
  hp_potion_cost: number;
  mp_potion_cost: number;
  hp_restored_by_potions?: number;
  mp_restored_by_potions?: number;
  hits_taken?: number;
  total_hp_lost?: number;
  estimated_casts: number;
  ammo_cost: number;
  expected_crit_recovery_procs?: number;
  expected_crit_recovery_hp?: number;
  expected_crit_recovery_mesos_saved?: number;
  stat_offset_credit_applied?: number;
}

export type VitalsEvent =
  | { HpPotion: { delta: number; matched_name: string; cost_mesos: number } }
  | { MpPotion: { delta: number; matched_name: string; cost_mesos: number } }
  | { SkillHeal: { delta: number; pct_of_max: number } }
  | { PassiveRegen: { hp_delta: number; mp_delta: number } }
  | { AmmoCast: { casts: number; mp_spent: number; cost_mesos: number } };

export interface InspectorSnapshot {
  raw_text: string;
  quality: ReadQuality;
  confidence: number;
  parse_us: number;
  scale_factor: number;
  filter_mode: string;
  glyph_count: number;
  valid_frames: number;
  rejected_frames: number;
  spikes_rejected?: number;
  captured_window_title?: string | null;
  roi_preview_data_url?: string | null;
}

export interface DevDiagnostics {
  capture_backend: string;
  capture_method: string;
  window_attached: boolean;
  ocr_available: boolean;
  hud_parser_source: string;
  status_roi_size: [number, number] | null;
  minimap_roi_size: [number, number] | null;
  minimap_raw_ocr: string;
  minimap_match_score: number;
  minimap_preview_data_url: string | null;
  tick_count: number;
  loop_interval_ms: number;
  meso_synced: boolean;
  last_meso_balance: number | null;
  last_meso_status: string;
  sqlite_ok: boolean;
  saved_runs_count: number;
  world_map_open?: boolean;
}

export interface SessionSnapshot {
  state: RunState;
  map_name: string;
  in_town?: boolean;
  character_name?: string;
  character_auto_detected?: boolean;
  click_through?: boolean;
  active_hud_mode?: HudMode;
  class_name?: string;
  party_size?: number;
  auto_detect_party?: boolean;
  no_reset_on_map_change?: boolean;
  idle_pause_ms?: number;
  crit_dps_multiplier?: number;
  level: number;
  hp: number;
  hp_max: number;
  mp: number;
  mp_max: number;
  exp: number;
  exp_cap: number;
  exp_pct: number;
  active_secs: number;
  exp_gained: number;
  exp_per_hr: number;
  rolling_5m_exp_per_hr: number;
  time_to_level_secs: number | null;
  estimated_kills_per_hr: number | null;
  gross_mesos: number;
  gross_mesos_per_hr: number;
  potion_cost: number;
  potion_cost_per_hr: number;
  hp_potion_cost_per_hr?: number;
  mp_potion_cost_per_hr?: number;
  mesos_per_hp?: number;
  mesos_per_mp?: number;
  hits_taken?: number;
  hits_per_min?: number;
  total_hp_lost?: number;
  avg_damage_per_hit?: number;
  detected_buff_secs?: number[];
  ammo_cost: number;
  ammo_cost_per_hr: number;
  etc_value: number;
  net_mesos: number;
  net_mesos_per_hr: number;
  economics: EconomicsTotals;
  recent_events: VitalsEvent[];
  sparkline: RateSample[];
  inspector: InspectorSnapshot;
  diagnostics?: DevDiagnostics;
}

export interface CompletedRun {
  id: number | null;
  started_at_ms: number;
  ended_at_ms: number;
  active_secs: number;
  map_name: string;
  level_start: number;
  level_end: number;
  class_name: string;
  party_size: number;
  exp_gained: number;
  exp_per_hr: number;
  gross_mesos: number;
  potion_cost: number;
  ammo_cost: number;
  etc_value: number;
  net_mesos_per_hr: number;
  notes: string;
}

export interface AmmoConfigInput {
  enabled: boolean;
  skill_name: string;
  mp_per_cast: number;
  mesos_per_cast: number;
  refund_rate: number;
}

export interface CritRecoveryInput {
  enabled: boolean;
  crit_chance: number;
  hits_per_cast: number;
  proc_chance: number;
  avg_heal_hp: number;
  use_expected_offset_credit: boolean;
}

export interface SkillBenefitsInput {
  crit_damage_mult: number;
  drain_hp_per_cast: number;
  mp_eater_enabled: boolean;
  mp_eater_max_restore: number;
  cleric_heal_enabled: boolean;
  magic_guard_enabled: boolean;
  improved_hp_recovery_bonus_pct: number;
  improved_mp_recovery_bonus_pct: number;
  improved_mp_recovery_bonus: number;
  soul_arrow_enabled: boolean;
  nimble_recovery_enabled: boolean;
  basic_attacks_per_min?: number;
}

export interface PotionLoadoutInput {
  hp_potion_name: string;
  hp_restore: number;
  hp_price_mesos: number;
  mp_potion_name: string;
  mp_restore: number;
  mp_is_percent: boolean;
  mp_restore_pct: number;
  mp_price_mesos: number;
}

export interface SessionSettingsInput {
  class_name: string;
  party_size: number;
  auto_detect_party: boolean;
  no_reset_on_map_change: boolean;
  idle_pause_ms: number;
  hud_opacity: number;
  dev_mode?: boolean;
  classic_theme?: boolean;
  dock_to_game?: boolean;
  auto_hide_on_blur?: boolean;
  auto_open_world_map?: boolean;
  buff_alert_enabled?: boolean;
}

export interface PersistedSettings {
  ammo: AmmoConfigInput;
  crit_recovery: CritRecoveryInput;
  skill_benefits: SkillBenefitsInput;
  potion_loadout?: PotionLoadoutInput;
  class_name: string;
  party_size: number;
  auto_detect_party: boolean;
  no_reset_on_map_change: boolean;
  idle_pause_ms: number;
  hud_opacity: number;
  dev_mode?: boolean;
  hud_mode?: HudMode;
  custom_window_sizes?: Record<string, [number, number]>;
  classic_theme?: boolean;
  dock_to_game?: boolean;
  auto_hide_on_blur?: boolean;
  auto_open_world_map?: boolean;
  active_character?: string;
  hotkeys_enabled?: boolean;
  preferred_pricer_site?: PricerSiteId;
  pop_browser_bookmarks?: PopBrowserBookmark[];
  buff_alert_enabled?: boolean;
  completed_quest_ids?: string[];
  in_progress_quest_ids?: string[];
  telemetry_consent?: TelemetryConsent;
}

export interface CharacterSummary {
  name: string;
  class_name: string;
  last_level: number;
  completed_quests_count: number;
  in_progress_quests_count: number;
  keybind_profile_name: string;
  updated_at_ms: number;
}

export interface MarketWatchItem {
  id: string;
  item_name: string;
  watch_kind: "buy_below" | "sell_above";
  target_mesos: number;
  market_url: string;
  last_seen_mesos: number | null;
  triggered: boolean;
  notes: string;
  updated_at_ms: number;
}

export interface MarketWatchInput {
  id?: string;
  item_name: string;
  watch_kind: "buy_below" | "sell_above";
  target_mesos: number;
  market_url: string;
  last_seen_mesos?: number | null;
  notes: string;
}

export interface MarketScanReport {
  checked_count: number;
  matched_items: string[];
  triggered_alerts: string[];
  message: string;
}

export type PricerSiteId = "mesowatch" | "meso_dot_watch" | "cozy" | "meowdb";

export interface PopBrowserBookmark {
  label: string;
  url: string;
}

export interface PriceCheckLinks {
  mesowatch_url: string;
  meso_dot_watch_url: string;
  cozy_url: string;
  meowdb_url: string;
}

export interface ParsedItemTooltip {
  canonical_name: string;
  raw_title: string;
  category: string;
  match_confidence: number;
  scrolled_plus: number | null;
  upgrades_available: number | null;
  req_level: number | null;
  weapon_attack: number | null;
  magic_attack: number | null;
  stat_summary: string[];
  npc_price: number | null;
  quest_safe_to_sell: boolean | null;
  quest_remaining_qty: number;
  diagnostic_code: string | null;
  links: PriceCheckLinks;
}

export interface PricerPollState {
  item: ParsedItemTooltip | null;
  status: string;
}

export type ErrorSeverity = "Info" | "Warn" | "Error";
export type ErrorSubsystem =
  | "Capture"
  | "Ocr"
  | "Pricer"
  | "Database"
  | "Hotkeys"
  | "PopBrowser";

export interface ErrorCodeSpec {
  code: string;
  severity: ErrorSeverity;
  subsystem: ErrorSubsystem;
  title: string;
  remediation: string;
}

export interface DiagnosticLogEntry {
  seq: number;
  timestamp_ms: number;
  code: string;
  severity: ErrorSeverity;
  subsystem: ErrorSubsystem;
  title: string;
  detail: string;
  remediation: string;
  occurrences: number;
}

export interface KeybindMap {
  inventory: string;
  world_map: string;
  equip: string;
  stats: string;
  skills: string;
  key_config: string;
  primary_attack: string;
  jump: string;
  pickup: string;
  hp_potion: string;
  mp_potion: string;
  mana_elixir: string;
  haste: string;
  booster: string;
  soul_arrow: string;
  magic_guard: string;
  meditation: string;
  bless: string;
  rage: string;
}

export interface KeybindProfile {
  id: number | null;
  profile_name: string;
  class_name: string;
  is_active: boolean;
  bindings: KeybindMap;
  updated_at_ms: number;
}

export interface KeybindChange {
  action: string;
  key_label: string;
}

export interface KeybindScanReport {
  detected_window: boolean;
  changes: KeybindChange[];
  merged: KeybindMap;
  message: string;
}

export interface TelemetryConsent {
  anonymous_client_id: string;
  opt_in_exp_rates: boolean;
  opt_in_economy: boolean;
  opt_in_drops_etcs: boolean;
  opt_in_build_keybinds: boolean;
  opt_in_parser_diagnostics: boolean;
  ingest_endpoint: string;
}

export interface QueuedTelemetryRecord {
  id: number;
  created_at_ms: number;
  categories_csv: string;
  payload_json: string;
  uploaded: boolean;
}

export interface MonsterInfo {
  name: string;
  level: number;
  hp: number;
  exp: number;
  avoid: number;
  undead: boolean;
  weak_elements: string[];
  drops: string[];
  spawn_maps: string[];
  acc_for_100_hit: number;
  closest_route?: string[];
}

export interface MapInfo {
  name: string;
  region: string;
  monsters: string[];
  npcs: string[];
  portals: string[];
  terrain: string;
  route_from_current: string[];
}

export interface QuestRequirement {
  item_name: string;
  qty: number;
}

export interface QuestInfo {
  id: string;
  name: string;
  min_level: number;
  npc: string;
  region: string;
  requirements: QuestRequirement[];
  reward: string;
  completed: boolean;
  in_progress?: boolean;
}

export interface QuestScanReport {
  mode: string;
  detected_tab: string;
  matched_ids: string[];
  matched_names: string[];
  newly_added_count: number;
  total_completed: number;
  total_in_progress: number;
  message: string;
}

export interface SpotRecommendation {
  map_name: string;
  region: string;
  primary_mob: string;
  mob_level: number;
  mob_hp?: number;
  mob_exp: number;
  mob_avoid?: number;
  acc_needed: number;
  terrain: string;
  reason: string;
  score: number;
  route_from_current: string[];
}

export interface MapBuddyResponse {
  monsters: MonsterInfo[];
  maps: MapInfo[];
  quests: QuestInfo[];
  for_you: SpotRecommendation[];
  safe_sell?: SafeSellItem[];
}

export interface EtcQuestUsage {
  quest_id: string;
  quest_name: string;
  min_level: number;
  qty: number;
  completed: boolean;
}

export interface SafeSellItem {
  item_name: string;
  dropped_by: string;
  npc_price: number;
  total_needed: number;
  remaining_needed: number;
  safe_to_sell: boolean;
  usages: EtcQuestUsage[];
}

export interface HitCalcResult {
  acc_for_100: number;
  hit_rate_pct: number;
}
