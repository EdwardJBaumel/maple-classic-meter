use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::frame::{LumaImage, Rect};

/// Canonical normalized grid dimensions for template matching.
const NORM_W: u32 = 8;
const NORM_H: u32 = 10;

#[derive(Debug, Error)]
pub enum GlyphError {
    #[error("failed to parse glyph pack JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("glyph '{ch}' has invalid bitmap dimensions")]
    InvalidGlyph { ch: char },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterMode {
    Sharp,
    BilinearFiltered,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ScaleCalibration {
    pub scale_factor: f32,
    pub median_glyph_height: f32,
    pub filter_mode: FilterMode,
    pub edge_sharpness: f32,
}

impl Default for ScaleCalibration {
    fn default() -> Self {
        Self {
            scale_factor: 1.0,
            median_glyph_height: 7.0,
            filter_mode: FilterMode::Sharp,
            edge_sharpness: 1.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlyphSpan {
    pub ch: char,
    pub rect: Rect,
    pub confidence: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineRead {
    pub text: String,
    pub spans: Vec<GlyphSpan>,
    pub mean_confidence: f32,
    pub calibration: ScaleCalibration,
}

/// Serializable font template pack so real extracted MapleStory Classic font bitmaps
/// can be loaded at runtime without recompiling.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlyphPackJson {
    pub name: String,
    pub glyphs: Vec<GlyphEntryJson>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlyphEntryJson {
    pub ch: char,
    pub rows: Vec<String>,
}

#[derive(Debug, Clone)]
struct GlyphTemplate {
    ch: char,
    width: u32,
    height: u32,
    aspect: f32,
    /// Relative vertical offset from row baseline (0.0 = top, 1.0 = bottom) to distinguish `.` / `,` from `-`.
    y_center_hint: Option<f32>,
    /// Zero-mean unit-norm normalized vector over NORM_W x NORM_H.
    norm_vec: Vec<f32>,
    /// Original raw binary bitmap (0 or 255) for synthetic fixture rendering.
    raw_bitmap: Vec<u8>,
}

/// Deterministic, zero-dependency bitmap-font recognizer supporting 1x/2x/fractional scales
/// and bilinear-filtered ("Default Ratio (Filter Applied)") UI rendering.
#[derive(Debug, Clone)]
pub struct GlyphBank {
    templates: Vec<GlyphTemplate>,
}

impl Default for GlyphBank {
    fn default() -> Self {
        Self::classic_status_default()
    }
}

impl GlyphBank {
    /// Built-in MapleStory Classic status-bar digit & punctuation template bank (5x7 base grid).
    pub fn classic_status_default() -> Self {
        let raw: &[(char, Option<f32>, &[&str])] = &[
            (
                '0',
                None,
                &[
                    ".###.", "#...#", "#..##", "#.#.#", "##..#", "#...#", ".###.",
                ],
            ),
            (
                '1',
                None,
                &[
                    "..#..", ".##..", "..#..", "..#..", "..#..", "..#..", ".###.",
                ],
            ),
            (
                '2',
                None,
                &[
                    ".###.", "#...#", "....#", "..##.", ".#...", "#....", "#####",
                ],
            ),
            (
                '3',
                None,
                &[
                    ".###.", "#...#", "....#", "..##.", "....#", "#...#", ".###.",
                ],
            ),
            (
                '4',
                None,
                &[
                    "...#.", "..##.", ".#.#.", "#..#.", "#####", "...#.", "...#.",
                ],
            ),
            (
                '5',
                None,
                &[
                    "#####", "#....", "####.", "....#", "....#", "#...#", ".###.",
                ],
            ),
            (
                '6',
                None,
                &[
                    ".###.", "#....", "####.", "#...#", "#...#", "#...#", ".###.",
                ],
            ),
            (
                '7',
                None,
                &[
                    "#####", "....#", "...#.", "..#..", ".#...", ".#...", ".#...",
                ],
            ),
            (
                '8',
                None,
                &[
                    ".###.", "#...#", "#...#", ".###.", "#...#", "#...#", ".###.",
                ],
            ),
            (
                '9',
                None,
                &[
                    ".###.", "#...#", "#...#", ".####", "....#", "....#", ".###.",
                ],
            ),
            (
                '/',
                None,
                &[
                    "....#", "...#.", "...#.", "..#..", ".#...", ".#...", "#....",
                ],
            ),
            (
                '[',
                None,
                &["###", "#..", "#..", "#..", "#..", "#..", "###"],
            ),
            (
                ']',
                None,
                &["###", "..#", "..#", "..#", "..#", "..#", "###"],
            ),
            (
                '%',
                None,
                &[
                    "##..#", "##.#.", "..#..", "..#..", ".#...", ".#.##", "#..##",
                ],
            ),
            ('.', Some(0.85), &["##", "##"]),
            (',', Some(0.85), &[".#", ".#", "#."]),
        ];

        let mut templates = Vec::with_capacity(raw.len());
        for &(ch, y_hint, rows) in raw {
            templates.push(build_template(ch, y_hint, rows).expect("built-in glyph is valid"));
        }
        Self { templates }
    }

    pub fn from_json(json_str: &str) -> Result<Self, GlyphError> {
        let pack: GlyphPackJson = serde_json::from_str(json_str)?;
        let mut templates = Vec::with_capacity(pack.glyphs.len());
        for entry in pack.glyphs {
            let row_refs: Vec<&str> = entry.rows.iter().map(|s| s.as_str()).collect();
            let y_hint = match entry.ch {
                '.' | ',' => Some(0.85),
                _ => None,
            };
            templates.push(build_template(entry.ch, y_hint, &row_refs)?);
        }
        Ok(Self { templates })
    }

    /// Render a clean synthetic string into a grayscale ROI using the built-in font.
    /// Used by the deterministic replay suite and calibration tests.
    pub fn render_line(
        &self,
        text: &str,
        bg: u8,
        fg: u8,
        pad_x: u32,
        pad_y: u32,
        spacing: u32,
    ) -> LumaImage {
        let row_h = 7u32;
        let mut total_w = pad_x * 2;
        for ch in text.chars() {
            if ch == ' ' {
                total_w += 4 + spacing;
            } else if let Some(t) = self.templates.iter().find(|t| t.ch == ch) {
                total_w += t.width + spacing;
            }
        }
        let img_w = total_w.max(pad_x * 2 + 1);
        let img_h = row_h + pad_y * 2;
        let mut img = LumaImage::filled(img_w, img_h, bg);

        let mut cursor_x = pad_x;
        for ch in text.chars() {
            if ch == ' ' {
                cursor_x += 4 + spacing;
                continue;
            }
            let Some(t) = self.templates.iter().find(|t| t.ch == ch) else {
                continue;
            };
            // Bottom-align punctuation (`.` and `,`) with the digit baseline.
            let y_off = pad_y + row_h.saturating_sub(t.height);
            for gy in 0..t.height {
                for gx in 0..t.width {
                    if t.raw_bitmap[(gy * t.width + gx) as usize] > 0 {
                        img.set(cursor_x + gx, y_off + gy, fg);
                    }
                }
            }
            cursor_x += t.width + spacing;
        }
        img
    }

    /// Read a single horizontal line of status digits/symbols from a grayscale ROI.
    pub fn read_line(&self, roi: &LumaImage) -> LineRead {
        if roi.width < 3 || roi.height < 3 {
            return LineRead {
                text: String::new(),
                spans: Vec::new(),
                mean_confidence: 0.0,
                calibration: ScaleCalibration::default(),
            };
        }

        // Adaptive foreground threshold: bright UI text over dark MapleStory status bar.
        let (min_v, max_v) = roi
            .pixels
            .iter()
            .fold((255u8, 0u8), |(mn, mx), &v| (mn.min(v), mx.max(v)));
        let contrast = max_v.saturating_sub(min_v);
        if contrast < 35 {
            return LineRead {
                text: String::new(),
                spans: Vec::new(),
                mean_confidence: 0.0,
                calibration: ScaleCalibration::default(),
            };
        }
        // Threshold sits ~48% up from background to foreground so blurred edges don't merge adjacent glyphs.
        let thresh = min_v.saturating_add(((contrast as u16 * 48) / 100) as u8);

        // Estimate edge sharpness to detect bilinear filtering ("Default Ratio (Filter Applied)").
        let mut mid_band = 0u32;
        let mut fg_count = 0u32;
        let low_mid = min_v.saturating_add(((contrast as u16 * 20) / 100) as u8);
        let high_mid = min_v.saturating_add(((contrast as u16 * 80) / 100) as u8);
        for &p in &roi.pixels {
            if p >= thresh {
                fg_count += 1;
            }
            if p > low_mid && p < high_mid {
                mid_band += 1;
            }
        }
        let edge_sharpness = if fg_count == 0 {
            1.0
        } else {
            (1.0 - (mid_band as f32 / (fg_count as f32 * 2.5)).min(1.0)).clamp(0.0, 1.0)
        };
        let filter_mode = if edge_sharpness < 0.72 {
            FilterMode::BilinearFiltered
        } else {
            FilterMode::Sharp
        };

        // Vertical column projection to segment glyphs horizontally.
        let mut col_has_fg = vec![false; roi.width as usize];
        for x in 0..roi.width {
            for y in 0..roi.height {
                if roi.get(x, y) >= thresh {
                    col_has_fg[x as usize] = true;
                    break;
                }
            }
        }

        let mut raw_boxes: Vec<Rect> = Vec::new();
        let mut x = 0u32;
        while x < roi.width {
            if !col_has_fg[x as usize] {
                x += 1;
                continue;
            }
            let x0 = x;
            while x < roi.width && col_has_fg[x as usize] {
                x += 1;
            }
            let x1 = x;
            // Tight vertical bounds within [x0, x1)
            let mut y0 = roi.height;
            let mut y1 = 0u32;
            for yy in 0..roi.height {
                for xx in x0..x1 {
                    if roi.get(xx, yy) >= thresh {
                        y0 = y0.min(yy);
                        y1 = y1.max(yy + 1);
                    }
                }
            }
            if y1 > y0 {
                raw_boxes.push(Rect::new(x0, y0, x1 - x0, y1 - y0));
            }
        }

        if raw_boxes.is_empty() {
            return LineRead {
                text: String::new(),
                spans: Vec::new(),
                mean_confidence: 0.0,
                calibration: ScaleCalibration {
                    filter_mode,
                    edge_sharpness,
                    ..ScaleCalibration::default()
                },
            };
        }

        // Compute median glyph height (ignoring tiny punctuation) to calibrate scale and baseline.
        let mut tall_heights: Vec<u32> =
            raw_boxes.iter().map(|b| b.h).filter(|&h| h >= 5).collect();
        if tall_heights.is_empty() {
            tall_heights = raw_boxes.iter().map(|b| b.h).collect();
        }
        tall_heights.sort_unstable();
        let median_h = tall_heights[tall_heights.len() / 2] as f32;
        let scale_factor = (median_h / 7.0).max(0.5);

        // Compute row vertical span from tall glyphs to measure punctuation vertical placement.
        let mut row_top = roi.height;
        let mut row_bot = 0u32;
        for b in &raw_boxes {
            if b.h as f32 >= median_h * 0.65 {
                row_top = row_top.min(b.y);
                row_bot = row_bot.max(b.y + b.h);
            }
        }
        if row_bot <= row_top {
            row_top = 0;
            row_bot = roi.height;
        }
        let row_span = (row_bot - row_top).max(1) as f32;

        // Classify each segmented box against templates.
        let mut spans = Vec::with_capacity(raw_boxes.len());
        let mut text = String::with_capacity(raw_boxes.len() + 4);
        let space_gap = (median_h * 0.45).max(3.0);

        for (i, &rect) in raw_boxes.iter().enumerate() {
            if i > 0 {
                let prev = raw_boxes[i - 1];
                let gap = rect.x.saturating_sub(prev.x + prev.w) as f32;
                if gap >= space_gap {
                    text.push(' ');
                }
            }
            let crop = roi.crop(rect).expect("segmented box is within ROI");
            let rel_h = rect.h as f32 / median_h.max(1.0);
            let y_center = ((rect.y as f32 + rect.h as f32 * 0.5) - row_top as f32) / row_span;

            let (best_ch, best_conf) = self.match_crop(&crop, rel_h, y_center, min_v, max_v);
            text.push(best_ch);
            spans.push(GlyphSpan {
                ch: best_ch,
                rect,
                confidence: best_conf,
            });
        }

        let mean_confidence = if spans.is_empty() {
            0.0
        } else {
            spans.iter().map(|s| s.confidence).sum::<f32>() / spans.len() as f32
        };

        LineRead {
            text,
            spans,
            mean_confidence,
            calibration: ScaleCalibration {
                scale_factor,
                median_glyph_height: median_h,
                filter_mode,
                edge_sharpness,
            },
        }
    }

    fn match_crop(
        &self,
        crop: &LumaImage,
        rel_height: f32,
        y_center: f32,
        min_v: u8,
        max_v: u8,
    ) -> (char, f32) {
        let is_small_punct = rel_height < 0.58;
        let crop_aspect = crop.width as f32 / crop.height.max(1) as f32;

        // Normalize intensity to [0, 1] before resizing so blurred and sharp fonts compare uniformly.
        let span = (max_v.saturating_sub(min_v)).max(1) as f32;
        let mut stretched = Vec::with_capacity(crop.pixels.len());
        for &p in &crop.pixels {
            let norm = ((p.saturating_sub(min_v) as f32 / span) * 255.0).round() as u8;
            stretched.push(norm);
        }
        let norm_img = LumaImage {
            width: crop.width,
            height: crop.height,
            pixels: stretched,
        }
        .resize_bilinear(NORM_W, NORM_H);
        let vec = normalize_vector(&norm_img.pixels);

        let mut best_ch = '?';
        let mut best_score = f32::NEG_INFINITY;

        for t in &self.templates {
            let tpl_is_punct = t.y_center_hint.is_some();
            if is_small_punct != tpl_is_punct {
                continue;
            }

            // Dot product of zero-mean unit-norm vectors = Pearson NCC in [-1, 1].
            let ncc: f32 = vec.iter().zip(t.norm_vec.iter()).map(|(a, b)| a * b).sum();

            // Gentle aspect-ratio and vertical-position consistency penalties.
            let aspect_penalty = ((crop_aspect - t.aspect).abs() * 0.14).min(0.35);
            let pos_penalty = t
                .y_center_hint
                .map(|hint| ((y_center - hint).abs() * 0.25).min(0.3))
                .unwrap_or(0.0);

            // For tiny 2x2 period vs 2x3 comma, height ratio is the strongest discriminator.
            let punct_bonus = if tpl_is_punct {
                let target_aspect = t.aspect;
                -((crop_aspect - target_aspect).abs() * 0.45)
            } else {
                0.0
            };

            let score = ncc - aspect_penalty - pos_penalty + punct_bonus;
            if score > best_score {
                best_score = score;
                best_ch = t.ch;
            }
        }

        let confidence = best_score.clamp(0.0, 1.0);
        (best_ch, confidence)
    }
}

fn build_template(
    ch: char,
    y_center_hint: Option<f32>,
    rows: &[&str],
) -> Result<GlyphTemplate, GlyphError> {
    if rows.is_empty() {
        return Err(GlyphError::InvalidGlyph { ch });
    }
    let width = rows[0].len() as u32;
    let height = rows.len() as u32;
    if width == 0 || rows.iter().any(|r| r.len() as u32 != width) {
        return Err(GlyphError::InvalidGlyph { ch });
    }
    let mut raw_bitmap = Vec::with_capacity((width * height) as usize);
    for row in rows {
        for b in row.bytes() {
            raw_bitmap.push(if b == b'#' { 255 } else { 0 });
        }
    }
    let img = LumaImage {
        width,
        height,
        pixels: raw_bitmap.clone(),
    };
    let resized = img.resize_bilinear(NORM_W, NORM_H);
    let norm_vec = normalize_vector(&resized.pixels);

    Ok(GlyphTemplate {
        ch,
        width,
        height,
        aspect: width as f32 / height as f32,
        y_center_hint,
        norm_vec,
        raw_bitmap,
    })
}

fn normalize_vector(pixels: &[u8]) -> Vec<f32> {
    let n = pixels.len() as f32;
    let mean = pixels.iter().map(|&p| p as f32).sum::<f32>() / n;
    let mut out: Vec<f32> = pixels.iter().map(|&p| p as f32 - mean).collect();
    let norm = out.iter().map(|v| v * v).sum::<f32>().sqrt();
    if norm > 1e-5 {
        for v in &mut out {
            *v /= norm;
        }
    } else {
        // Constant bright block (e.g. `.` period): assign uniform positive energy.
        let val = 1.0 / n.sqrt();
        out.fill(val);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_sharp_1x_2x_and_bilinear_filtered_lines_accurately() {
        let bank = GlyphBank::classic_status_default();
        let sample = "49 [2450/2500] [680/800] 245,120 [37.41%]";

        // 1x sharp
        let img1x = bank.render_line(sample, 18, 245, 4, 3, 1);
        let r1 = bank.read_line(&img1x);
        assert_eq!(r1.text, sample);
        assert_eq!(r1.calibration.filter_mode, FilterMode::Sharp);
        assert!(r1.mean_confidence > 0.80);

        // 2x sharp
        let img2x = img1x.scale_nearest(2);
        let r2 = bank.read_line(&img2x);
        assert_eq!(r2.text, sample);
        assert!((r2.calibration.scale_factor - 2.0).abs() < 0.25);

        // 2x bilinear blurred ("Default Ratio (Filter Applied)")
        let img_blur = img2x.apply_bilinear_filter_blur();
        let rb = bank.read_line(&img_blur);
        assert_eq!(rb.text, sample);
        assert_eq!(rb.calibration.filter_mode, FilterMode::BilinearFiltered);
    }
}
