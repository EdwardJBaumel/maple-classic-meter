use serde::{Deserialize, Serialize};

use crate::keybinds::KeybindMap;
use crate::session::{CompletedRun, SessionSnapshot};

/// Granular, privacy-first opt-in player data consent settings.
/// Every category defaults to `false` (strictly opt-in; zero data collected unless enabled).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryConsent {
    pub anonymous_client_id: String,
    #[serde(default)]
    pub opt_in_exp_rates: bool,
    #[serde(default)]
    pub opt_in_economy: bool,
    #[serde(default)]
    pub opt_in_drops_etcs: bool,
    #[serde(default)]
    pub opt_in_build_keybinds: bool,
    #[serde(default)]
    pub opt_in_parser_diagnostics: bool,
    #[serde(default)]
    pub ingest_endpoint: String,
}

impl Default for TelemetryConsent {
    fn default() -> Self {
        Self {
            anonymous_client_id: "anon-local-seed".to_string(),
            opt_in_exp_rates: false,
            opt_in_economy: false,
            opt_in_drops_etcs: false,
            opt_in_build_keybinds: false,
            opt_in_parser_diagnostics: false,
            ingest_endpoint: String::new(),
        }
    }
}

impl TelemetryConsent {
    pub fn any_enabled(&self) -> bool {
        self.opt_in_exp_rates
            || self.opt_in_economy
            || self.opt_in_drops_etcs
            || self.opt_in_build_keybinds
            || self.opt_in_parser_diagnostics
    }

    pub fn enabled_categories(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.opt_in_exp_rates {
            out.push("exp_rates");
        }
        if self.opt_in_economy {
            out.push("economy");
        }
        if self.opt_in_drops_etcs {
            out.push("drops_etcs");
        }
        if self.opt_in_build_keybinds {
            out.push("build_keybinds");
        }
        if self.opt_in_parser_diagnostics {
            out.push("parser_diagnostics");
        }
        out
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExpRateShare {
    pub map_name: String,
    pub class_name: String,
    pub level_start: u8,
    pub level_end: u8,
    pub party_size: u8,
    pub active_secs: u64,
    pub exp_gained: u64,
    pub exp_per_hr: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EconomyShare {
    pub gross_mesos_per_hr: f64,
    pub hp_potion_cost_per_hr: f64,
    pub mp_potion_cost_per_hr: f64,
    pub mesos_per_hp: f64,
    pub mesos_per_mp: f64,
    pub ammo_cost_per_hr: f64,
    pub net_mesos_per_hr: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DropsEtcShare {
    pub map_name: String,
    pub etc_value_mesos: u64,
    pub completed_quest_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildKeybindShare {
    pub class_name: String,
    pub hp_potion_name: String,
    pub mp_potion_name: String,
    pub keybind_layout: KeybindMap,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiagnosticsShare {
    pub scale_factor: f32,
    pub capture_method: String,
    pub hud_parser_source: String,
    pub confidence: f32,
    pub valid_frames: u64,
    pub rejected_frames: u64,
}

/// Strictly scrubbed payload containing ONLY the sections explicitly opted into by the player.
/// Never includes character names, window titles, screenshots, or local filesystem paths.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TelemetryPayload {
    pub schema_version: u8,
    pub anonymous_client_id: String,
    pub categories: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub exp_rates: Option<ExpRateShare>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub economy: Option<EconomyShare>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub drops_etcs: Option<DropsEtcShare>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub build_keybinds: Option<BuildKeybindShare>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parser_diagnostics: Option<DiagnosticsShare>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QueuedTelemetryRecord {
    pub id: i64,
    pub created_at_ms: u64,
    pub categories_csv: String,
    pub payload_json: String,
    pub uploaded: bool,
}

pub struct TelemetryBuildContext<'a> {
    pub hp_potion_name: &'a str,
    pub mp_potion_name: &'a str,
    pub completed_quest_count: usize,
    pub keybinds: &'a KeybindMap,
}

/// Builds a scrubbed opt-in telemetry payload (`None` when all categories are opted out).
pub fn build_opt_in_payload(
    consent: &TelemetryConsent,
    run: Option<&CompletedRun>,
    snap: &SessionSnapshot,
    ctx: &TelemetryBuildContext<'_>,
) -> Option<TelemetryPayload> {
    if !consent.any_enabled() {
        return None;
    }

    let categories: Vec<String> = consent
        .enabled_categories()
        .into_iter()
        .map(|s| s.to_string())
        .collect();

    let exp_rates = if consent.opt_in_exp_rates {
        Some(if let Some(r) = run {
            ExpRateShare {
                map_name: r.map_name.clone(),
                class_name: r.class_name.clone(),
                level_start: r.level_start,
                level_end: r.level_end,
                party_size: r.party_size,
                active_secs: r.active_secs,
                exp_gained: r.exp_gained,
                exp_per_hr: r.exp_per_hr,
            }
        } else {
            ExpRateShare {
                map_name: snap.map_name.clone(),
                class_name: snap.class_name.clone(),
                level_start: snap.level,
                level_end: snap.level,
                party_size: snap.party_size,
                active_secs: snap.active_secs,
                exp_gained: snap.exp_gained,
                exp_per_hr: snap.exp_per_hr,
            }
        })
    } else {
        None
    };

    let economy = if consent.opt_in_economy {
        Some(EconomyShare {
            gross_mesos_per_hr: snap.gross_mesos_per_hr,
            hp_potion_cost_per_hr: snap.hp_potion_cost_per_hr,
            mp_potion_cost_per_hr: snap.mp_potion_cost_per_hr,
            mesos_per_hp: snap.mesos_per_hp,
            mesos_per_mp: snap.mesos_per_mp,
            ammo_cost_per_hr: snap.ammo_cost_per_hr,
            net_mesos_per_hr: snap.net_mesos_per_hr,
        })
    } else {
        None
    };

    let drops_etcs = if consent.opt_in_drops_etcs {
        Some(DropsEtcShare {
            map_name: snap.map_name.clone(),
            etc_value_mesos: snap.etc_value,
            completed_quest_count: ctx.completed_quest_count,
        })
    } else {
        None
    };

    let build_keybinds = if consent.opt_in_build_keybinds {
        Some(BuildKeybindShare {
            class_name: snap.class_name.clone(),
            hp_potion_name: ctx.hp_potion_name.to_string(),
            mp_potion_name: ctx.mp_potion_name.to_string(),
            keybind_layout: ctx.keybinds.clone(),
        })
    } else {
        None
    };

    let parser_diagnostics = if consent.opt_in_parser_diagnostics {
        Some(DiagnosticsShare {
            scale_factor: snap.inspector.scale_factor,
            capture_method: snap.diagnostics.capture_method.clone(),
            hud_parser_source: snap.diagnostics.hud_parser_source.clone(),
            confidence: snap.inspector.confidence,
            valid_frames: snap.inspector.valid_frames,
            rejected_frames: snap.inspector.rejected_frames,
        })
    } else {
        None
    };

    Some(TelemetryPayload {
        schema_version: 1,
        anonymous_client_id: consent.anonymous_client_id.clone(),
        categories,
        exp_rates,
        economy,
        drops_etcs,
        build_keybinds,
        parser_diagnostics,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session::{SessionConfig, SessionEngine};

    #[test]
    fn telemetry_is_none_by_default_and_scrubs_unselected_categories() {
        let eng = SessionEngine::new(SessionConfig::default());
        let snap = eng.snapshot();
        let binds = KeybindMap::default();
        let ctx = TelemetryBuildContext {
            hp_potion_name: "Meat",
            mp_potion_name: "Lemon",
            completed_quest_count: 2,
            keybinds: &binds,
        };

        let default_consent = TelemetryConsent::default();
        assert!(build_opt_in_payload(&default_consent, None, &snap, &ctx).is_none());

        let exp_only = TelemetryConsent {
            opt_in_exp_rates: true,
            ..TelemetryConsent::default()
        };
        let payload = build_opt_in_payload(&exp_only, None, &snap, &ctx).unwrap();
        assert!(payload.exp_rates.is_some());
        assert!(payload.economy.is_none());
        assert!(payload.drops_etcs.is_none());
        assert!(payload.build_keybinds.is_none());
        assert!(payload.parser_diagnostics.is_none());
    }
}
