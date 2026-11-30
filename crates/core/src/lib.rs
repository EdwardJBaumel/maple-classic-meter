pub mod character;
pub mod diagnostics;
pub mod economics;
pub mod exp_table;
pub mod frame;
pub mod gamedb;
pub mod glyph;
pub mod inventory;
pub mod keybinds;
pub mod maps;
pub mod pricer;
pub mod replay;
pub mod session;
pub mod status_row;
#[cfg(feature = "storage")]
pub mod storage;
pub mod telemetry;
pub mod viewport;

pub use character::{parse_skill_sheet_lines, parse_stat_sheet_lines, CharacterProfile, SkillRank};
pub use diagnostics::{
    error_catalog, lookup_error_spec, DiagnosticLogEntry, DiagnosticLogger, ErrorCodeSpec,
    ErrorSeverity, ErrorSubsystem,
};
pub use economics::{
    AmmoProfile, CriticalRecoveryProfile, EconomicsConfig, EconomicsEngine, EconomicsTotals,
    PotionLoadout, SkillBenefitsProfile, VitalsEvent,
};
pub use exp_table::{cumulative_exp, exp_to_next, validate_exp_reading, ExpValidation};
pub use frame::{hamming_distance, Frame, LumaImage, Rect};
pub use gamedb::{
    apply_quest_ocr_scan, calc_accuracy_for_100_hit, calc_hit_rate_pct, compute_safe_sell_list,
    find_portal_route, match_quests_from_ocr, query_map_buddy, query_map_buddy_with_state,
    EtcQuestUsage, MapBuddyResponse, MapInfo, MonsterInfo, QuestInfo, QuestRequirement,
    QuestScanReport, SafeSellItem, SpotRecommendation,
};
pub use glyph::{FilterMode, GlyphBank, GlyphSpan, LineRead, ScaleCalibration};
pub use inventory::{
    evaluate_market_watch_ocr, extract_mesos_from_ocr_text, EtcCatalog, EtcDiffReport,
    EtcItemEntry, EtcSnapshot, MarketScanReport, MarketWatchItem, MesoSnapshotEvent, MesoTracker,
};
pub use keybinds::{
    parse_key_settings_ocr, KeybindChange, KeybindMap, KeybindProfile, KeybindScanReport,
};
pub use maps::{is_town_map, match_classic_map, resolve_map_title, MapChangeGate, MapMatch};
pub use pricer::{
    build_price_check_links, detect_item_tooltip_roi, parse_item_tooltip_ocr, ParsedItemTooltip,
    PriceCheckLinks,
};
pub use replay::{render_status_fixture, run_replay_suite, RenderProfile, ReplayReport};
pub use session::{
    CompletedRun, DevDiagnostics, FrameSource, InspectorSnapshot, MapOcrProvider, RateSample,
    RunState, SessionConfig, SessionEngine, SessionSnapshot,
};
pub use status_row::{
    expand_exp_box_to_status_row, extract_character_name_from_status_ocr,
    extract_classic_hud_text_mask, normalize_status_ocr_text, parse_buff_countdown_ocr,
    parse_ocr_status_reading, ReadQuality, StatusReading, StatusRowParser,
};
#[cfg(feature = "storage")]
pub use storage::{MapSummary, SessionStore};
pub use telemetry::{
    build_opt_in_payload, QueuedTelemetryRecord, TelemetryBuildContext, TelemetryConsent,
    TelemetryPayload,
};
pub use viewport::{
    bottom_status_search_band, detect_active_viewport, detect_party_panel_luma,
    detect_party_size_from_bgra, diagnose_frame_health, estimate_ui_scale, locate_status_text_band,
    minimap_title_search_band, party_hud_search_band, top_right_buff_search_band,
    CaptureFrameHealth, DisplayGeometry, GeometryKey, PartyDetection, PartyTracker,
    ViewportCalibration, ViewportCalibrator, WindowMode,
};
