#[cfg(not(target_arch = "wasm32"))]
use std::time::Instant;

use serde::{Deserialize, Serialize};

use crate::exp_table::{infer_levels_from_exp_and_pct, validate_exp_reading, ExpValidation};
use crate::frame::{LumaImage, Rect};
use crate::glyph::{FilterMode, GlyphBank, GlyphSpan, ScaleCalibration};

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
    #[serde(default)]
    pub character_name: Option<String>,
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
            character_name: None,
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

/// Strips MapleStory Classic's colored HP (red), MP (blue), and EXP (yellow/green) gauge fills
/// plus flat white chat boxes from a raw BGRA bottom-HUD crop, preserving ONLY:
/// 1. Outlined neutral-white HUD digits (`[HP/Max]`, `[MP/Max]`, `EXP [pct%]`), and
/// 2. Outlined gold/yellow `LV` badge digits in the leftmost 20% of the status bar.
pub fn extract_classic_hud_text_mask(bgra: &[u8], width: u32, height: u32) -> LumaImage {
    let total = width as usize * height as usize;
    if width < 4 || height < 4 || bgra.len() < total * 4 {
        return LumaImage::filled(width.max(1), height.max(1), 12);
    }

    let mut luma = vec![0u8; total];
    for i in 0..total {
        let b = bgra[i * 4] as u32;
        let g = bgra[i * 4 + 1] as u32;
        let r = bgra[i * 4 + 2] as u32;
        luma[i] = ((77 * r + 150 * g + 29 * b) >> 8) as u8;
    }

    let lv_zone_x = (width * 20) / 100;
    let mut out = vec![12u8; total];

    for y in 0..height {
        for x in 0..width {
            let idx = (y as usize) * (width as usize) + (x as usize);
            let b = bgra[idx * 4];
            let g = bgra[idx * 4 + 1];
            let r = bgra[idx * 4 + 2];

            let max_c = r.max(g).max(b);
            let min_c = r.min(g).min(b);
            let chroma = max_c.saturating_sub(min_c);

            let is_white_cand = r >= 200 && g >= 200 && b >= 200 && chroma <= 38;
            let is_gold_lv_cand =
                x <= lv_zone_x && r >= 205 && g >= 145 && b <= 110 && r.saturating_sub(b) >= 105;

            if !is_white_cand && !is_gold_lv_cand {
                continue;
            }

            // Require a dark 1px outline / drop-shadow neighbor within 2px (rejects flat white chat boxes).
            let y0 = y.saturating_sub(2);
            let y1 = (y + 2).min(height - 1);
            let x0 = x.saturating_sub(2);
            let x1 = (x + 2).min(width - 1);
            let mut has_dark_outline = false;
            'nbr: for ny in y0..=y1 {
                let row_off = (ny as usize) * (width as usize);
                for nx in x0..=x1 {
                    if luma[row_off + (nx as usize)] <= 105 {
                        has_dark_outline = true;
                        break 'nbr;
                    }
                }
            }

            if has_dark_outline {
                out[idx] = 248;
            }
        }
    }

    LumaImage {
        width,
        height,
        pixels: out,
    }
}

/// Parses raw OS OCR output (`Windows.Media.Ocr` / Apple Vision) from a color-masked Classic
/// status bar into a cross-validated `StatusReading`.
pub fn parse_ocr_status_reading(
    raw_ocr: &str,
    timestamp_ms: u64,
    parse_us: u64,
    fallback_level: Option<u8>,
) -> StatusReading {
    let character_name = extract_character_name_from_status_ocr(raw_ocr);
    let cleaned = normalize_status_ocr_text(raw_ocr);
    let parsed = parse_status_tokens(&cleaned, fallback_level);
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
            if parsed.hp.is_some() && parsed.mp.is_some() {
                ReadQuality::Partial
            } else {
                ReadQuality::Rejected
            }
        }
    };
    let confidence = match quality {
        ReadQuality::Valid => 0.96,
        ReadQuality::Partial => 0.78,
        ReadQuality::Rejected => 0.0,
    };

    StatusReading {
        timestamp_ms,
        level: parsed.level,
        character_name,
        hp: parsed.hp,
        hp_max: parsed.hp_max,
        mp: parsed.mp,
        mp_max: parsed.mp_max,
        exp: parsed.exp,
        exp_pct: parsed.exp_pct,
        exp_validation: parsed.exp_validation,
        quality,
        confidence,
        parse_us,
        calibration: ScaleCalibration {
            scale_factor: 1.0,
            median_glyph_height: 10.0,
            filter_mode: FilterMode::Sharp,
            edge_sharpness: 1.0,
        },
        raw_text: cleaned,
        spans: Vec::new(),
    }
}

/// Extracts a MapleStory Classic character IGN (`3..=13` ASCII alphanumeric chars) from the
/// left portion of the bottom status strip (`"LV. 49 NightLordEd HP [2450/2500]..."`).
pub fn extract_character_name_from_status_ocr(raw: &str) -> Option<String> {
    let prefix_end = raw.find(['[', '(', '{', '/']).unwrap_or(raw.len());
    let prefix = &raw[..prefix_end];
    for raw_tok in prefix.split(|c: char| c.is_whitespace() || c == '|') {
        let tok = raw_tok.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        if !(3..=13).contains(&tok.len()) {
            continue;
        }
        if !tok.chars().all(|c| c.is_ascii_alphanumeric()) {
            continue;
        }
        let lower = tok.to_ascii_lowercase();
        match lower.as_str() {
            "lv" | "lvl" | "level" | "hp" | "mp" | "exp" => continue,
            _ => {}
        }
        if let Some(rest) = lower.strip_prefix("lv") {
            if rest.chars().all(|c| c.is_ascii_digit()) {
                continue;
            }
        }
        let alpha_count = tok.chars().filter(|c| c.is_ascii_alphabetic()).count();
        if alpha_count >= 2 {
            return Some(tok.to_string());
        }
    }
    None
}

/// Normalizes real MapleStory Classic OCR quirks (`"LV. 49"`, spaces around `/` or `%`, parens).
pub fn normalize_status_ocr_text(raw: &str) -> String {
    let mut s = raw
        .replace(['(', '{'], "[")
        .replace([')', '}'], "]")
        .replace('|', " ");
    for label in ["LV.", "Lv.", "lv.", "LV", "Lv", "HP", "MP", "EXP", "Exp"] {
        s = s.replace(label, " ");
    }
    // Collapse whitespace around `/` and before `%` so `2,450 / 2,500` -> `2,450/2,500`
    while s.contains(" /") {
        s = s.replace(" /", "/");
    }
    while s.contains("/ ") {
        s = s.replace("/ ", "/");
    }
    while s.contains(" %") {
        s = s.replace(" %", "%");
    }
    s.split_whitespace().collect::<Vec<_>>().join(" ")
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
        if stripped.chars().any(|c| c.is_ascii_alphabetic()) {
            continue;
        }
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
    let mut resolved_level = level;
    if resolved_level.is_none() {
        if let (Some(e), Some(p)) = (exp_raw, exp_pct) {
            let candidates = infer_levels_from_exp_and_pct(e, p);
            if candidates.len() == 1 {
                resolved_level = Some(candidates[0]);
            } else if let Some(fb) = fallback_level {
                if candidates.contains(&fb) {
                    resolved_level = Some(fb);
                } else if candidates.contains(&(fb.saturating_add(1))) {
                    resolved_level = Some(fb.saturating_add(1));
                }
            }
        }
    }
    if resolved_level.is_none() {
        resolved_level = fallback_level;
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

/// Parses live countdown numbers (in seconds, sorted ascending) from the top-right Classic World
/// buff & potion cooldown icon strip (`"8"`, `"19s"`, `"2m"`, `"140"`).
pub fn parse_buff_countdown_ocr(raw_text: &str) -> Vec<u32> {
    let mut out = Vec::new();
    let is_sep = |c: char| c.is_whitespace() || c == ',' || c == '|' || c == '/';
    for raw_tok in raw_text.split(is_sep) {
        let tok = raw_tok
            .trim_matches(|c: char| !c.is_ascii_alphanumeric())
            .to_ascii_lowercase();
        if tok.is_empty() {
            continue;
        }
        let secs = if let Some(mins_str) = tok.strip_suffix('m') {
            mins_str.parse::<u32>().ok().map(|m| m.saturating_mul(60))
        } else if let Some(sec_str) = tok.strip_suffix('s') {
            sec_str.parse::<u32>().ok()
        } else {
            tok.parse::<u32>().ok()
        };
        if let Some(s) = secs {
            if (1..=600).contains(&s) && !out.contains(&s) {
                out.push(s);
            }
        }
    }
    out.sort_unstable();
    out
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

    #[test]
    fn color_mask_strips_colored_bars_and_preserves_outlined_hud_digits() {
        let parser = StatusRowParser::default();
        let line = "49 [2450/2500] [680/800] 245,120 [37.41%]";
        let clean = parser.glyph_bank().render_line(line, 15, 245, 8, 6, 1);
        let w = clean.width;
        let h = clean.height;
        let mut bgra = vec![0u8; w as usize * h as usize * 4];

        // Paint bright red HP bar, blue MP bar, and yellow EXP bar behind non-text pixels,
        // while keeping dark 1px outline around white text and gold LV digits on the left.
        for y in 0..h {
            for x in 0..w {
                let idx = (y as usize * w as usize + x as usize) * 4;
                if clean.get(x, y) >= 200 {
                    if x < (w * 15) / 100 {
                        // Gold LV digits
                        bgra[idx] = 40;
                        bgra[idx + 1] = 205;
                        bgra[idx + 2] = 250;
                    } else {
                        // Neutral white HUD digits
                        bgra[idx] = 248;
                        bgra[idx + 1] = 248;
                        bgra[idx + 2] = 248;
                    }
                    bgra[idx + 3] = 255;
                } else {
                    // Check if adjacent to a digit -> dark 1px outline, otherwise bright colored bar!
                    let mut near_fg = false;
                    for dy in -1i32..=1 {
                        for dx in -1i32..=1 {
                            let nx = x as i32 + dx;
                            let ny = y as i32 + dy;
                            if nx >= 0
                                && ny >= 0
                                && (nx as u32) < w
                                && (ny as u32) < h
                                && clean.get(nx as u32, ny as u32) >= 200
                            {
                                near_fg = true;
                            }
                        }
                    }
                    if near_fg {
                        bgra[idx] = 20;
                        bgra[idx + 1] = 20;
                        bgra[idx + 2] = 20;
                    } else if x < w / 3 {
                        // Bright red HP bar fill (would blind grayscale thresholding!)
                        bgra[idx] = 45;
                        bgra[idx + 1] = 45;
                        bgra[idx + 2] = 235;
                    } else if x < (w * 2) / 3 {
                        // Bright blue MP bar fill
                        bgra[idx] = 240;
                        bgra[idx + 1] = 110;
                        bgra[idx + 2] = 40;
                    } else {
                        // Bright yellow-green EXP bar fill
                        bgra[idx] = 35;
                        bgra[idx + 1] = 230;
                        bgra[idx + 2] = 225;
                    }
                    bgra[idx + 3] = 255;
                }
            }
        }

        let masked = extract_classic_hud_text_mask(&bgra, w, h);
        let reading = parser.parse(&masked, 5_000, None);
        assert_eq!(reading.quality, ReadQuality::Valid);
        assert_eq!(reading.level, Some(49));
        assert_eq!(reading.hp, Some(2450));
        assert_eq!(reading.mp, Some(680));
        assert_eq!(reading.exp, Some(245_120));
    }

    #[test]
    fn ocr_status_parser_handles_real_labels_and_infers_level() {
        let r = parse_ocr_status_reading(
            "LV. 49 HP [2,450 / 2,500] MP (680 / 800) EXP 245,120 [37.41 %]",
            1_000,
            450,
            None,
        );
        assert_eq!(r.quality, ReadQuality::Valid);
        assert_eq!(r.level, Some(49));
        assert_eq!(r.hp, Some(2450));
        assert_eq!(r.mp, Some(680));
        assert_eq!(r.exp, Some(245_120));

        // Even if LV badge wasn't read, exact level is deduced from (EXP, %)
        let r2 = parse_ocr_status_reading(
            "[2,450 / 2,500] [680 / 800] 245,120 (37.41%)",
            2_000,
            400,
            Some(1),
        );
        assert_eq!(r2.quality, ReadQuality::Valid);
        assert_eq!(r2.level, Some(49));
    }

    #[test]
    fn buff_countdown_parser_extracts_seconds_and_minutes_cleanly() {
        let parsed = parse_buff_countdown_ocr("2m 45 8s 19s");
        assert_eq!(parsed, vec![8, 19, 45, 120]);
    }

    #[test]
    fn extracts_character_name_from_status_ocr_without_corrupting_exp() {
        let r1 = parse_ocr_status_reading(
            "LV. 49 NightLordEd HP [2,450 / 2,500] MP [680 / 800] EXP 245,120 [37.41%]",
            1_000,
            320,
            None,
        );
        assert_eq!(r1.quality, ReadQuality::Valid);
        assert_eq!(r1.character_name.as_deref(), Some("NightLordEd"));
        assert_eq!(r1.level, Some(49));
        assert_eq!(r1.exp, Some(245_120));

        // Alphanumeric IGN ("Mule42") on a Lv 58 percentage-only bar must not pollute EXP
        let r2 = parse_ocr_status_reading(
            "Lv.58 Mule42 [3100/3200] [900/1000] [50.00%]",
            2_000,
            290,
            None,
        );
        assert_eq!(r2.quality, ReadQuality::Valid);
        assert_eq!(r2.character_name.as_deref(), Some("Mule42"));
        assert_eq!(r2.level, Some(58));
        assert_eq!(r2.exp, Some(543_768));

        assert_eq!(
            extract_character_name_from_status_ocr("LV. 49 HP [2450/2500]"),
            None
        );
    }
}
