#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::exp_table::{infer_levels_from_exp_and_pct, validate_exp_reading, ExpValidation};
use crate::frame::{LumaImage, Rect};
use crate::glyph::{GlyphBank, GlyphSpan, ScaleCalibration};

/// Horizontal expansion factor (in digit heights) to capture HP and MP alongside EXP
/// on the unified MapleStory Classic bottom status row (`LV | HP | MP | EXP`).
pub const STATUS_ROW_LEFT_HEIGHTS: f32 = 72.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReadQuality {
    Valid,
    Partial,
    Rejected,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusReading {
    pub timestamp_ms: u64,
    pub level: Option<u8>,
    pub hp: Option<u32>,
    pub hp_max: Option<u32>,
    pub mp: Option<u32>,
    pub mp_max: Option<u32>,
    pub exp: Option<u64>,
    pub exp_pct: Option<f64>,
    pub exp_validation: Option<ExpValidation>,
    pub quality: ReadQuality,
    pub confidence: f32,
    pub parse_us: u64,
    pub calibration: ScaleCalibration,
    pub raw_text: String,
    pub spans: Vec<GlyphSpan>,
}

/// Computes the unified bottom status-row ROI from a located EXP box by expanding left
/// by `STATUS_ROW_LEFT_HEIGHTS` digit heights (clamped to the window bounds).
pub fn expand_exp_box_to_status_row(exp_rect: Rect, frame_w: u32, frame_h: u32) -> Rect {
    let digit_h = exp_rect.h.max(7) as f32;
    let expand_left = (digit_h * STATUS_ROW_LEFT_HEIGHTS).round() as u32;
    let new_x = exp_rect.x.saturating_sub(expand_left);
    let right = (exp_rect.x + exp_rect.w).min(frame_w);
    let pad_y = (digit_h * 0.4).round() as u32;
    let new_y = exp_rect.y.saturating_sub(pad_y);
    let bottom = (exp_rect.y + exp_rect.h + pad_y).min(frame_h);
    Rect::new(
        new_x,
        new_y,
        right.saturating_sub(new_x),
        bottom.saturating_sub(new_y),
    )
}

/// Single-pass parser for the bottom status strip (`LV | HP[cur/max] | MP[cur/max] | EXP[cur (pct%)]`).
#[derive(Debug, Clone)]
pub struct StatusRowParser {
    bank: GlyphBank,
}

impl Default for StatusRowParser {
    fn default() -> Self {
        Self::new(GlyphBank::classic_status_default())
    }
}

impl StatusRowParser {
    pub fn new(bank: GlyphBank) -> Self {
        Self { bank }
    }

    pub fn glyph_bank(&self) -> &GlyphBank {
        &self.bank
    }

    /// Parse a single cropped status-row grayscale image in one pass.
    pub fn parse(
        &self,
        roi: &LumaImage,
        timestamp_ms: u64,
        fallback_level: Option<u8>,
    ) -> StatusReading {
        #[cfg(not(target_arch = "wasm32"))]
        let start = Instant::now();
        let line = self.bank.read_line(roi);
        let parsed = parse_status_tokens(&line.text, fallback_level);
        #[cfg(not(target_arch = "wasm32"))]
        let parse_us = start.elapsed().as_micros() as u64;
        #[cfg(target_arch = "wasm32")]
        let parse_us = 0u64;

        let quality = match parsed.exp_validation {
            Some(ExpValidation::Valid { .. }) | Some(ExpValidation::PercentageOnly { .. }) => {
                if parsed.hp.is_some() && parsed.mp.is_some() {
                    ReadQuality::Valid
                } else {
                    ReadQuality::Partial
                }
            }
            Some(ExpValidation::Mismatch { .. }) | Some(ExpValidation::InvalidLevel) => {
                ReadQuality::Rejected
            }
            None => {
                if parsed.hp.is_some() || parsed.mp.is_some() {
                    ReadQuality::Partial
                } else {
                    ReadQuality::Rejected
                }
            }
        };

        StatusReading {
            timestamp_ms,
            level: parsed.level,
            hp: parsed.hp,
            hp_max: parsed.hp_max,
            mp: parsed.mp,
            mp_max: parsed.mp_max,
            exp: parsed.exp,
            exp_pct: parsed.exp_pct,
            exp_validation: parsed.exp_validation,
            quality,
            confidence: line.mean_confidence,
            parse_us,
            calibration: line.calibration,
            raw_text: line.text,
            spans: line.spans,
        }
    }
}

struct ParsedTokens {
    level: Option<u8>,
    hp: Option<u32>,
    hp_max: Option<u32>,
    mp: Option<u32>,
    mp_max: Option<u32>,
    exp: Option<u64>,
    exp_pct: Option<f64>,
    exp_validation: Option<ExpValidation>,
}

/// Parses recognized tokens from a Classic status row like:
/// `"49 [2450/2500] [680/800] 245,120 [37.41%]"` or `"58 [3100/3200] [900/1000] [42.15%]"`
fn parse_status_tokens(raw: &str, fallback_level: Option<u8>) -> ParsedTokens {
    let tokens: Vec<&str> = raw.split_whitespace().collect();
    let mut level: Option<u8> = None;
    let mut vitals: Vec<(u32, u32)> = Vec::new();
    let mut exp_raw: Option<u64> = None;
    let mut exp_pct: Option<f64> = None;

    for (idx, tok) in tokens.iter().enumerate() {
        let stripped = tok.trim_matches(|c| c == '[' || c == ']');
        // 1. Percentage token like `[37.41%]` or `37.41%`
        if let Some(pct_str) = stripped.strip_suffix('%') {
            if let Ok(v) = pct_str.replace(',', ".").parse::<f64>() {
                if (0.0..=100.0).contains(&v) {
                    exp_pct = Some(v);
                    continue;
                }
            }
        }
        // 2. Vitals `[cur/max]` token
        if let Some((left, right)) = stripped.split_once('/') {
            let l_clean: String = left.chars().filter(|c| c.is_ascii_digit()).collect();
            let r_clean: String = right.chars().filter(|c| c.is_ascii_digit()).collect();
            if let (Ok(cur), Ok(max)) = (l_clean.parse::<u32>(), r_clean.parse::<u32>()) {
                if max > 0 && cur <= max {
                    vitals.push((cur, max));
                    continue;
                }
            }
        }
        // 3. Standalone integer: first small integer before vitals is LV; after vitals is EXP
        let digits: String = stripped.chars().filter(|c| c.is_ascii_digit()).collect();
        if digits.is_empty() {
            continue;
        }
        if idx == 0 && vitals.is_empty() && level.is_none() {
            if let Ok(lv) = digits.parse::<u8>() {
                if (1..=100).contains(&lv) {
                    level = Some(lv);
                    continue;
                }
            }
        }
        if let Ok(val) = digits.parse::<u64>() {
            exp_raw = Some(val);
        }
    }

    let (hp, hp_max) = vitals
        .first()
        .map(|&(c, m)| (Some(c), Some(m)))
        .unwrap_or((None, None));
    let (mp, mp_max) = vitals
        .get(1)
        .map(|&(c, m)| (Some(c), Some(m)))
        .unwrap_or((None, None));

    // Resolve level: parsed LV badge -> inferred uniquely from (exp, pct) -> caller fallback.
    let mut resolved_level = level.or(fallback_level);
    if resolved_level.is_none() {
        if let (Some(e), Some(p)) = (exp_raw, exp_pct) {
            let candidates = infer_levels_from_exp_and_pct(e, p);
            if candidates.len() == 1 {
                resolved_level = Some(candidates[0]);
            }
        }
    }

    let (exp_validation, final_exp) = match resolved_level {
        Some(lv) if exp_raw.is_some() || exp_pct.is_some() => {
            let v = validate_exp_reading(lv, exp_raw, exp_pct);
            let computed = match v {
                ExpValidation::PercentageOnly { computed_exp } => Some(computed_exp),
                ExpValidation::Valid { .. } => exp_raw,
                _ => None,
            };
            (Some(v), computed)
        }
        _ => (None, exp_raw),
    };

    ParsedTokens {
        level: resolved_level,
        hp,
        hp_max,
        mp,
        mp_max,
        exp: final_exp,
        exp_pct,
        exp_validation,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_unified_status_row_in_single_pass() {
        let parser = StatusRowParser::default();
        let line = "49 [2450/2500] [680/800] 245,120 [37.41%]";
        let img = parser.glyph_bank().render_line(line, 15, 245, 6, 4, 1);

        let reading = parser.parse(&img, 1_000, None);
        assert_eq!(reading.quality, ReadQuality::Valid);
        assert_eq!(reading.level, Some(49));
        assert_eq!(reading.hp, Some(2450));
        assert_eq!(reading.hp_max, Some(2500));
        assert_eq!(reading.mp, Some(680));
        assert_eq!(reading.mp_max, Some(800));
        assert_eq!(reading.exp, Some(245_120));
        assert_eq!(reading.exp_pct, Some(37.41));
    }

    #[test]
    fn rejects_mismatched_exp_percentage() {
        let parser = StatusRowParser::default();
        // 245,120 / 655,200 is 37.41%, NOT 12.00%
        let bad = "49 [2450/2500] [680/800] 245,120 [12.00%]";
        let img = parser.glyph_bank().render_line(bad, 15, 245, 6, 4, 1);

        let reading = parser.parse(&img, 2_000, None);
        assert_eq!(reading.quality, ReadQuality::Rejected);
        assert!(matches!(
            reading.exp_validation,
            Some(ExpValidation::Mismatch { .. })
        ));
    }

    #[test]
    fn handles_high_level_percentage_only_bar() {
        let parser = StatusRowParser::default();
        // Lv 58 cap is 1,087,536 -> 50.00% = 543,768
        let pct_only = "58 [3100/3200] [900/1000] [50.00%]";
        let img = parser.glyph_bank().render_line(pct_only, 15, 245, 6, 4, 1);

        let reading = parser.parse(&img, 3_000, None);
        assert_eq!(reading.quality, ReadQuality::Valid);
        assert_eq!(reading.exp, Some(543_768));
    }
}
