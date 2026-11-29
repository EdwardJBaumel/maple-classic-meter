use mcm_core::{
    render_status_fixture, run_replay_suite, AmmoProfile, DisplayGeometry, Frame, ReadQuality,
    RenderProfile, SessionConfig, SessionEngine, StatusReading, StatusRowParser,
    ViewportCalibration, ViewportCalibrator,
};
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct InspectOutput {
    reading: StatusReading,
    calibration: Option<ViewportCalibration>,
    used_full_frame_calibrator: bool,
}

/// Runs the full 24-case deterministic CV + economics replay suite right inside the browser.
#[wasm_bindgen]
pub fn run_replay_suite_json() -> String {
    let report = run_replay_suite();
    serde_json::to_string(&report).unwrap_or_else(|_| "{}".to_string())
}

/// Generates a synthetic status-row RGBA frame at 2x bilinear-filtered scale for instant browser testing.
#[wasm_bindgen]
pub fn render_sample_frame_rgba(text: &str) -> Vec<u8> {
    let parser = StatusRowParser::default();
    let luma = render_status_fixture(parser.glyph_bank(), text, RenderProfile::Filtered2x);
    luma.to_rgba_frame(0).rgba
}

/// Stateful browser-side Maple Classic Meter engine powered by the exact same Rust `mcm-core`
/// CV pipeline, resolution/pillarbox calibrator, and economics state machine as the native `.exe`.
#[wasm_bindgen]
pub struct WasmMeterEngine {
    parser: StatusRowParser,
    calibrator: ViewportCalibrator,
    session: SessionEngine,
}

#[wasm_bindgen]
impl WasmMeterEngine {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let mut cfg = SessionConfig::default();
        cfg.economics.ammo = AmmoProfile::lucky_seven_kumbi();
        cfg.avg_mob_exp = Some(107.0);
        let mut session = SessionEngine::new(cfg);
        session.set_map_name("Forgotten Hollow");
        Self {
            parser: StatusRowParser::default(),
            calibrator: ViewportCalibrator::new(),
            session,
        }
    }

    /// Ingests an RGBA frame from browser `getDisplayMedia()` canvas or uploaded PNG,
    /// parses `LV + HP + MP + EXP` (auto-detecting full game window vs cropped strip),
    /// advances the session state machine, and returns JSON `SessionSnapshot`.
    pub fn ingest_rgba_frame(
        &mut self,
        rgba: &[u8],
        width: u32,
        height: u32,
        timestamp_ms: f64,
        fallback_level: Option<u8>,
        parse_us_hint: u32,
    ) -> Result<String, JsValue> {
        let ts = timestamp_ms.max(0.0) as u64;
        let frame = Frame::new(width, height, rgba.to_vec(), ts)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        let luma = frame.to_luma();

        let mut reading = if width >= 320 && height >= 240 {
            let geom = DisplayGeometry {
                client_x: 0,
                client_y: 0,
                client_w: width,
                client_h: height,
                monitor_x: 0,
                monitor_y: 0,
                monitor_w: width,
                monitor_h: height,
                dpi_scale: 1.0,
            };
            if self.calibrator.needs_recalibration(&geom) {
                self.calibrator
                    .calibrate_and_parse(&luma, &geom, &self.parser, ts, fallback_level)
                    .map(|(_, r)| r)
                    .unwrap_or_else(|| self.parser.parse(&luma, ts, fallback_level))
            } else if let Some(cal) = self.calibrator.locked() {
                if let Ok(roi) = luma.crop(cal.status_row_roi) {
                    let r = self.parser.parse(&roi, ts, fallback_level);
                    if r.quality == ReadQuality::Rejected {
                        self.calibrator
                            .calibrate_and_parse(&luma, &geom, &self.parser, ts, fallback_level)
                            .map(|(_, r2)| r2)
                            .unwrap_or(r)
                    } else {
                        r
                    }
                } else {
                    self.parser.parse(&luma, ts, fallback_level)
                }
            } else {
                self.parser.parse(&luma, ts, fallback_level)
            }
        } else {
            self.parser.parse(&luma, ts, fallback_level)
        };

        if reading.parse_us == 0 {
            reading.parse_us = parse_us_hint as u64;
        }
        self.session.ingest(&reading);
        serde_json::to_string(&self.session.snapshot())
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// Inspects a single uploaded PNG/canvas frame without mutating session state.
    pub fn inspect_rgba_frame(
        &mut self,
        rgba: &[u8],
        width: u32,
        height: u32,
        fallback_level: Option<u8>,
        parse_us_hint: u32,
    ) -> Result<String, JsValue> {
        let frame = Frame::new(width, height, rgba.to_vec(), 0)
            .map_err(|e| JsValue::from_str(&e.to_string()))?;
        let luma = frame.to_luma();

        let (mut reading, calibration, used_full) = if width >= 320 && height >= 240 {
            let geom = DisplayGeometry {
                client_x: 0,
                client_y: 0,
                client_w: width,
                client_h: height,
                monitor_x: 0,
                monitor_y: 0,
                monitor_w: width,
                monitor_h: height,
                dpi_scale: 1.0,
            };
            let mut temp_cal = ViewportCalibrator::new();
            if let Some((cal, r)) =
                temp_cal.calibrate_and_parse(&luma, &geom, &self.parser, 0, fallback_level)
            {
                (r, Some(cal), true)
            } else {
                (self.parser.parse(&luma, 0, fallback_level), None, false)
            }
        } else {
            (self.parser.parse(&luma, 0, fallback_level), None, false)
        };

        if reading.parse_us == 0 {
            reading.parse_us = parse_us_hint as u64;
        }
        let out = InspectOutput {
            reading,
            calibration,
            used_full_frame_calibrator: used_full,
        };
        serde_json::to_string(&out).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    pub fn get_snapshot(&self) -> String {
        serde_json::to_string(&self.session.snapshot()).unwrap_or_else(|_| "{}".to_string())
    }

    pub fn toggle_pause(&mut self) -> String {
        self.session.toggle_manual_pause();
        self.get_snapshot()
    }

    pub fn reset_session(&mut self) -> String {
        let finished = self.session.finish_and_reset();
        serde_json::to_string(&serde_json::json!({
            "snapshot": self.session.snapshot(),
            "completed_run": finished,
        }))
        .unwrap_or_else(|_| "{}".to_string())
    }

    pub fn set_map_name(&mut self, map_name: &str) -> String {
        let finished = self.session.set_map_name(map_name);
        serde_json::to_string(&serde_json::json!({
            "snapshot": self.session.snapshot(),
            "completed_run": finished,
        }))
        .unwrap_or_else(|_| "{}".to_string())
    }

    pub fn update_ammo_profile(
        &mut self,
        enabled: bool,
        skill_name: &str,
        mp_per_cast: u32,
        mesos_per_cast: f64,
        refund_rate: f64,
    ) -> String {
        let mut cfg = self.session.config().clone();
        cfg.economics.ammo = AmmoProfile {
            enabled,
            skill_name: skill_name.to_string(),
            mp_per_cast: mp_per_cast.max(1),
            mesos_per_cast: mesos_per_cast.max(0.0),
            refund_rate: refund_rate.clamp(0.0, 0.9),
            max_casts_per_tick: 8,
        };
        self.session.set_config(cfg);
        self.get_snapshot()
    }
}

impl Default for WasmMeterEngine {
    fn default() -> Self {
        Self::new()
    }
}
