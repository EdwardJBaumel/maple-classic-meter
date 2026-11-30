use serde::{Deserialize, Serialize};

use crate::frame::{LumaImage, Rect};
use crate::status_row::{ReadQuality, StatusReading, StatusRowParser};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WindowMode {
    Windowed,
    BorderlessFullscreen,
    ExclusiveFullscreen,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaptureFrameHealth {
    Healthy,
    /// All pixels near zero (classic DirectX exclusive-fullscreen BitBlt failure -> switch capture mode).
    BlackFrame,
    /// Flat single-color frame (loading screen, minimized, or completely covered).
    UniformOccluded,
}

/// Physical client geometry and monitor placement (supports negative coordinates on secondary monitors).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct DisplayGeometry {
    pub client_x: i32,
    pub client_y: i32,
    pub client_w: u32,
    pub client_h: u32,
    pub monitor_x: i32,
    pub monitor_y: i32,
    pub monitor_w: u32,
    pub monitor_h: u32,
    pub dpi_scale: f32,
}

impl DisplayGeometry {
    pub fn window_mode(&self) -> WindowMode {
        let covers_monitor = self.client_w >= self.monitor_w.saturating_sub(2)
            && self.client_h >= self.monitor_h.saturating_sub(2)
            && (self.client_x - self.monitor_x).abs() <= 2
            && (self.client_y - self.monitor_y).abs() <= 2;
        if covers_monitor {
            WindowMode::BorderlessFullscreen
        } else {
            WindowMode::Windowed
        }
    }

    /// Returns true if the game window has at least partial overlap with its monitor (not minimized/offscreen).
    pub fn is_visible_on_monitor(&self) -> bool {
        if self.client_w < 320 || self.client_h < 240 {
            return false;
        }
        let right = self.client_x.saturating_add(self.client_w as i32);
        let bottom = self.client_y.saturating_add(self.client_h as i32);
        let mon_right = self.monitor_x.saturating_add(self.monitor_w as i32);
        let mon_bottom = self.monitor_y.saturating_add(self.monitor_h as i32);
        right > self.monitor_x
            && self.client_x < mon_right
            && bottom > self.monitor_y
            && self.client_y < mon_bottom
    }

    pub fn signature(&self) -> GeometryKey {
        GeometryKey {
            client_w: self.client_w,
            client_h: self.client_h,
            dpi_milli: (self.dpi_scale * 1000.0).round() as u32,
            mode: self.window_mode(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct GeometryKey {
    pub client_w: u32,
    pub client_h: u32,
    pub dpi_milli: u32,
    pub mode: WindowMode,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ViewportCalibration {
    pub geometry: GeometryKey,
    /// Non-letterboxed / non-pillarboxed rendered MapleStory canvas inside the client area.
    pub active_viewport: Rect,
    /// Exact locked ROI of the bottom status text strip (`LV | HP | MP | EXP`) in client coordinates.
    pub status_row_roi: Rect,
    /// Proportional minimap title ROI anchored to the active viewport's top-left corner.
    pub minimap_title_roi: Rect,
    /// Estimated nominal UI scale factor based on active canvas height.
    pub expected_ui_scale: f32,
}

/// Checks whether a captured ROI is healthy, all-black (exclusive fullscreen BitBlt issue),
/// or flat/occluded.
pub fn diagnose_frame_health(img: &LumaImage) -> CaptureFrameHealth {
    if img.pixels.is_empty() {
        return CaptureFrameHealth::BlackFrame;
    }
    let (mut min_v, mut max_v) = (255u8, 0u8);
    for &p in &img.pixels {
        min_v = min_v.min(p);
        max_v = max_v.max(p);
    }
    if max_v <= 4 {
        CaptureFrameHealth::BlackFrame
    } else if max_v.saturating_sub(min_v) < 12 {
        CaptureFrameHealth::UniformOccluded
    } else {
        CaptureFrameHealth::Healthy
    }
}

/// Detects and strips black pillarboxes (ultrawide / 4:3 Default Ratio) and letterboxes
/// from a full client-area frame so ROI geometry works uniformly across all aspect ratios.
pub fn detect_active_viewport(frame: &LumaImage) -> Rect {
    if frame.width < 64 || frame.height < 64 {
        return Rect::new(0, 0, frame.width, frame.height);
    }

    let black_thresh = 8u8;
    let step_y = (frame.height / 48).max(1);
    let step_x = (frame.width / 64).max(1);

    let col_is_non_black = |x: u32| -> bool {
        let mut y = 0;
        while y < frame.height {
            if frame.get(x, y) > black_thresh {
                return true;
            }
            y += step_y;
        }
        false
    };

    let row_is_non_black = |y: u32| -> bool {
        let mut x = 0;
        while x < frame.width {
            if frame.get(x, y) > black_thresh {
                return true;
            }
            x += step_x;
        }
        false
    };

    let mut left = 0u32;
    while left < frame.width / 3 && !col_is_non_black(left) {
        left += 1;
    }
    let mut right = frame.width;
    while right > (frame.width * 2) / 3 && !col_is_non_black(right - 1) {
        right -= 1;
    }

    let mut top = 0u32;
    while top < frame.height / 4 && !row_is_non_black(top) {
        top += 1;
    }
    let mut bottom = frame.height;
    while bottom > (frame.height * 3) / 4 && !row_is_non_black(bottom - 1) {
        bottom -= 1;
    }

    let w = right.saturating_sub(left);
    let h = bottom.saturating_sub(top);
    if w < 320 || h < 240 {
        Rect::new(0, 0, frame.width, frame.height)
    } else {
        Rect::new(left, top, w, h)
    }
}

/// Estimates nominal MapleStory Classic UI scale (`1x` below 1440p, `2x` at 1440p, `3x` at 4K+).
pub fn estimate_ui_scale(active_h: u32) -> f32 {
    if active_h >= 2100 {
        3.0
    } else if active_h >= 1350 {
        2.0
    } else {
        1.0
    }
}

/// Computes the proportional bottom search strip inside an active viewport (no fixed 56px magic number).
pub fn bottom_status_search_band(active: Rect) -> Rect {
    let band_h = ((active.h as f32 * 0.14).round() as u32)
        .clamp(48, 240)
        .min(active.h);
    Rect::new(
        active.x,
        active.y + active.h.saturating_sub(band_h),
        active.w,
        band_h,
    )
}

/// Computes the proportional minimap title ROI anchored to the active viewport's top-left corner.
pub fn minimap_title_search_band(active: Rect) -> Rect {
    let scale = estimate_ui_scale(active.h);
    let w = ((260.0 * scale).round() as u32).min(active.w / 2);
    let h = ((44.0 * scale).round() as u32).min(active.h / 4);
    Rect::new(
        active.x,
        active.y,
        w.max(120).min(active.w),
        h.max(24).min(active.h),
    )
}

/// Computes the compact top-right buff & potion cooldown icon strip (`32x32` @ `1x`, `64x64` @ `2x`).
pub fn top_right_buff_search_band(active: Rect) -> Rect {
    let scale = estimate_ui_scale(active.h);
    let w = ((340.0 * scale).round() as u32)
        .max(140)
        .min(active.w / 2)
        .min(active.w);
    let h = ((52.0 * scale).round() as u32)
        .max(28)
        .min(active.h / 5)
        .min(active.h);
    let top_pad = ((3.0 * scale).round() as u32).min(active.h.saturating_sub(h));
    Rect::new(
        active.x + active.w.saturating_sub(w),
        active.y + top_pad,
        w,
        h,
    )
}

/// Locates the exact tight vertical band containing the status-row text inside the bottom search strip.
/// Uses bright-pixel horizontal projection so it adapts to 1x, 2x, 3x, and fractional UI heights.
pub fn locate_status_text_band(bottom_band: &LumaImage) -> Option<Rect> {
    if bottom_band.width < 32 || bottom_band.height < 9 {
        return None;
    }

    let (min_v, max_v) = bottom_band
        .pixels
        .iter()
        .fold((255u8, 0u8), |(mn, mx), &v| (mn.min(v), mx.max(v)));
    let contrast = max_v.saturating_sub(min_v);
    if contrast < 40 {
        return None;
    }
    let thresh = min_v.saturating_add(((contrast as u16 * 55) / 100) as u8);

    // Count bright foreground pixels per row across the strip
    let mut row_counts = vec![0u32; bottom_band.height as usize];
    for y in 0..bottom_band.height {
        let mut count = 0u32;
        for x in 0..bottom_band.width {
            if bottom_band.get(x, y) >= thresh {
                count += 1;
            }
        }
        row_counts[y as usize] = count;
    }

    let max_row_count = *row_counts.iter().max().unwrap_or(&0);
    if max_row_count < 8 {
        return None;
    }
    let row_active_thresh = (max_row_count / 5).max(3);

    // Collect contiguous active vertical bands and pick the strongest text-height band
    let mut bands: Vec<(u32, u32, u64)> = Vec::new();
    let mut y = 0u32;
    while y < bottom_band.height {
        if row_counts[y as usize] < row_active_thresh {
            y += 1;
            continue;
        }
        let y0 = y;
        let mut energy = 0u64;
        while y < bottom_band.height && row_counts[y as usize] >= row_active_thresh {
            energy += row_counts[y as usize] as u64;
            y += 1;
        }
        let y1 = y;
        let h = y1 - y0;
        // Text rows sit between 5px (1x) and 48px (4K 3x+ filtered) tall
        if (5..=56).contains(&h) {
            bands.push((y0, y1, energy));
        }
    }

    let &(y0, y1, _) = bands.iter().max_by_key(|b| b.2)?;
    let pad_y = ((y1 - y0) / 3).clamp(3, 12);
    let top = y0.saturating_sub(pad_y);
    let bot = (y1 + pad_y).min(bottom_band.height);

    // Tight horizontal bounds around the text inside [top, bot)
    let mut x0 = bottom_band.width;
    let mut x1 = 0u32;
    for yy in top..bot {
        for xx in 0..bottom_band.width {
            if bottom_band.get(xx, yy) >= thresh {
                x0 = x0.min(xx);
                x1 = x1.max(xx + 1);
            }
        }
    }
    if x1 <= x0 {
        return None;
    }
    let pad_x = ((y1 - y0) / 2).clamp(4, 16);
    let left = x0.saturating_sub(pad_x);
    let right = (x1 + pad_x).min(bottom_band.width);

    Some(Rect::new(left, top, right - left, bot - top))
}

/// Resolution-, DPI-, and windowed/fullscreen-aware calibrator.
/// Locks onto the exact status-row ROI once per window geometry and automatically re-calibrates
/// when the player resizes the window, toggles windowed <-> fullscreen, or drags across monitors.
#[derive(Debug, Default, Clone)]
pub struct ViewportCalibrator {
    locked: Option<ViewportCalibration>,
    recalibrations: u64,
}

impl ViewportCalibrator {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn locked(&self) -> Option<&ViewportCalibration> {
        self.locked.as_ref()
    }

    pub fn recalibration_count(&self) -> u64 {
        self.recalibrations
    }

    pub fn invalidate(&mut self) {
        self.locked = None;
    }

    /// Returns `true` if the current window geometry differs from the locked calibration
    /// (window resized, DPI changed, or switched between windowed and fullscreen).
    pub fn needs_recalibration(&self, geometry: &DisplayGeometry) -> bool {
        match &self.locked {
            None => true,
            Some(cal) => cal.geometry != geometry.signature(),
        }
    }

    /// Calibrates from a full client-area frame and parses the status row in one shot.
    /// Once calibrated, callers only need to capture the small locked `status_row_roi`
    /// until `needs_recalibration` returns `true` (e.g., on resize or fullscreen toggle).
    pub fn calibrate_and_parse(
        &mut self,
        full_frame: &LumaImage,
        geometry: &DisplayGeometry,
        parser: &StatusRowParser,
        timestamp_ms: u64,
        fallback_level: Option<u8>,
    ) -> Option<(ViewportCalibration, StatusReading)> {
        if !geometry.is_visible_on_monitor() {
            return None;
        }
        if diagnose_frame_health(full_frame) != CaptureFrameHealth::Healthy {
            return None;
        }

        let active = detect_active_viewport(full_frame);
        let search_band = bottom_status_search_band(active);
        let band_img = full_frame.crop(search_band).ok()?;
        let local_text_rect = locate_status_text_band(&band_img)?;

        let status_row_roi = Rect::new(
            search_band.x + local_text_rect.x,
            search_band.y + local_text_rect.y,
            local_text_rect.w,
            local_text_rect.h,
        );
        let roi_img = full_frame.crop(status_row_roi).ok()?;
        let reading = parser.parse(&roi_img, timestamp_ms, fallback_level);
        if reading.quality == ReadQuality::Rejected {
            return None;
        }

        let cal = ViewportCalibration {
            geometry: geometry.signature(),
            active_viewport: active,
            status_row_roi,
            minimap_title_roi: minimap_title_search_band(active),
            expected_ui_scale: estimate_ui_scale(active.h),
        };
        self.locked = Some(cal);
        self.recalibrations += 1;
        Some((cal, reading))
    }
}

/// Proportional ROI covering the right/upper-right party HP-bar HUD strip in Classic World.
pub fn party_hud_search_band(active_viewport: Rect) -> Rect {
    let w = ((active_viewport.w as f32) * 0.24).round().max(120.0) as u32;
    let h = ((active_viewport.h as f32) * 0.45).round().max(140.0) as u32;
    let x = active_viewport.x + active_viewport.w.saturating_sub(w);
    let y = active_viewport.y + ((active_viewport.h as f32) * 0.08).round() as u32;
    Rect::new(
        x,
        y,
        w.min(active_viewport.w),
        h.min(active_viewport.h.saturating_sub(y - active_viewport.y)),
    )
}

/// Clean-room party size detector from a BGRA party-HUD crop (zero OCR, <50 us).
/// Counts distinct stacked horizontal bright-red/pink HP-bar bands (`width >= 24px`)
/// belonging to teammates in the Classic party HUD; returns `1` (solo) through `6`.
pub fn detect_party_size_from_bgra(bgra: &[u8], width: u32, height: u32) -> Option<u8> {
    if width < 32 || height < 24 || bgra.len() < (width as usize) * (height as usize) * 4 {
        return None;
    }
    let min_bar_w = (width / 6).clamp(22, 60);
    let mut bar_rows = Vec::new();

    for y in 0..height {
        let mut run = 0u32;
        let mut max_run = 0u32;
        let row_off = (y as usize) * (width as usize) * 4;
        for x in 0..width {
            let idx = row_off + (x as usize) * 4;
            let b = bgra[idx] as i32;
            let g = bgra[idx + 1] as i32;
            let r = bgra[idx + 2] as i32;
            // Classic party HP bar fill: vivid red/crimson/pink (high R, low G & B)
            let is_hp_bar_px = r >= 175 && (r - g) >= 70 && (r - b) >= 60;
            if is_hp_bar_px {
                run += 1;
                if run > max_run {
                    max_run = run;
                }
            } else {
                run = 0;
            }
        }
        if max_run >= min_bar_w {
            bar_rows.push(y);
        }
    }

    if bar_rows.is_empty() {
        return Some(1);
    }

    // Cluster contiguous vertical rows into distinct teammate HP bars (ignoring 1px border noise).
    let mut distinct_bars = 0u8;
    let mut cluster_start = bar_rows[0];
    let mut prev_y = bar_rows[0];
    for &y in &bar_rows[1..] {
        if y > prev_y + 3 {
            if prev_y.saturating_sub(cluster_start) + 1 >= 3 {
                distinct_bars = distinct_bars.saturating_add(1);
            }
            cluster_start = y;
        }
        prev_y = y;
    }
    if prev_y.saturating_sub(cluster_start) + 1 >= 3 {
        distinct_bars = distinct_bars.saturating_add(1);
    }

    if distinct_bars == 0 {
        Some(1)
    } else {
        // Party HUD lists other party members (1..=5 bars) -> party size = bars + 1 (capped at 6).
        Some(distinct_bars.saturating_add(1).min(6))
    }
}

/// Result of a clean-room Classic World party-list frame scan (`67x11` HP-bar frames @ `17px` pitch).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartyDetection {
    pub size: u8,
    pub held: bool,
    pub panel_box: Option<Rect>,
}

fn candidate_party_scales(frame_h: u32) -> Vec<f32> {
    let default_s = (frame_h as f32 / 768.0).max(1.0);
    let ideal_s = if frame_h >= 1440 { 2.0 } else { 1.0 };
    let mut out = vec![default_s];
    for cand in [ideal_s, 1.0] {
        if out.iter().all(|&s| (s - cand).abs() > 0.02) {
            out.push(cand);
        }
    }
    out
}

fn matches_party_bar_frame(
    frame: &LumaImage,
    x: u32,
    y: u32,
    bw: u32,
    bh: u32,
    stroke: u32,
) -> bool {
    if x + bw > frame.width || y + bh > frame.height || bw < 40 || bh < 9 {
        return false;
    }
    let x_in0 = 2 * stroke;
    let x_in1 = bw.saturating_sub(2 * stroke);
    if x_in1 <= x_in0 + 8 {
        return false;
    }
    let span = x_in1 - x_in0;
    let need = ((span * 84) / 100).max(1);

    let mut top_ok = 0u32;
    let mut bot_ok = 0u32;
    let rim_hi = (stroke + 1).min(bh / 2);
    for dx in x_in0..x_in1 {
        let px = x + dx;
        let t_dark = (0..stroke).any(|ky| frame.get(px, y + ky) <= 90);
        let t_bright = (1..=rim_hi).any(|ky| frame.get(px, y + ky) >= 155);
        if t_dark && t_bright {
            top_ok += 1;
        }
        let by = y + bh - 1;
        let b_dark = (0..stroke).any(|ky| frame.get(px, by - ky) <= 90);
        let b_bright = (1..=rim_hi).any(|ky| frame.get(px, by - ky) >= 155);
        if b_dark && b_bright {
            bot_ok += 1;
        }
    }
    if top_ok < need || bot_ok < need {
        return false;
    }

    let y_in0 = (2 * stroke).min(bh / 2);
    let y_in1 = bh.saturating_sub(2 * stroke).max(y_in0 + 1);
    let v_span = y_in1 - y_in0;
    let v_need = ((v_span * 75) / 100).max(1);
    let mut sides_ok = 0u32;
    let rx = x + bw - 1;
    for dy in y_in0..y_in1 {
        let py = y + dy;
        let l_dark = (0..stroke).any(|kx| frame.get(x + kx, py) <= 95);
        let l_bright = (1..=stroke + 1).any(|kx| frame.get(x + kx, py) >= 150);
        let r_dark = (0..stroke).any(|kx| frame.get(rx - kx, py) <= 95);
        let r_bright = (1..=stroke + 1).any(|kx| frame.get(rx - kx, py) >= 150);
        if l_dark && l_bright && r_dark && r_bright {
            sides_ok += 1;
        }
    }
    sides_ok >= v_need
}

/// Scans `frame` (within optional `roi`) for MapleStory Classic World's `67x11` HP-bar frames
/// stacked in a single column at `17px` design pitch. Ignores player names and bar fill colors
/// so dead, low-HP, and greyed-out party members on other maps are still counted accurately.
pub fn detect_party_panel_luma(frame: &LumaImage, roi: Option<Rect>) -> Option<(u8, Rect)> {
    if frame.width < 120 || frame.height < 80 {
        return None;
    }
    let default_h = ((frame.height * 88) / 100).max(60);
    let region = roi.unwrap_or_else(|| Rect::new(0, 0, frame.width, default_h));
    let rx0 = region.x.min(frame.width);
    let ry0 = region.y.min(frame.height);
    let rx1 = region.x.saturating_add(region.w).min(frame.width);
    let ry1 = region.y.saturating_add(region.h).min(frame.height);
    if rx1 <= rx0 + 66 || ry1 <= ry0 + 28 {
        return None;
    }

    for s in candidate_party_scales(frame.height) {
        let bw = (67.0 * s).round() as u32;
        let bh = (11.0 * s).round() as u32;
        let pitch = (17.0 * s).round() as u32;
        let stroke = (s.ceil() as u32).max(1);
        if rx1 - rx0 < bw || ry1 - ry0 < pitch + bh {
            continue;
        }
        let x_in0 = 2 * stroke;
        let x_in1 = bw.saturating_sub(2 * stroke);
        let span = x_in1.saturating_sub(x_in0);
        let need = ((span * 84) / 100).max(1);
        let rim_hi = (stroke + 1).min(bh / 2);

        let mut bars: Vec<(u32, u32)> = Vec::new();
        let max_y = ry1 - bh;
        for y in ry0..=max_y {
            let mut run = 0u32;
            for x in rx0..rx1 {
                let t_dark = (0..stroke).any(|ky| frame.get(x, y + ky) <= 90);
                let t_bright = (1..=rim_hi).any(|ky| frame.get(x, y + ky) >= 155);
                if t_dark && t_bright {
                    run += 1;
                    if run >= need && x + 1 >= rx0 + x_in1 {
                        let cand_x = x + 1 - x_in1;
                        if cand_x >= rx0
                            && cand_x + bw <= rx1
                            && matches_party_bar_frame(frame, cand_x, y, bw, bh, stroke)
                            && !bars
                                .iter()
                                .any(|&(bx, by)| bx.abs_diff(cand_x) <= 3 && by.abs_diff(y) <= 3)
                        {
                            bars.push((cand_x, y));
                        }
                    }
                } else {
                    run = 0;
                }
            }
        }

        if bars.len() < 2 {
            continue;
        }
        bars.sort_by_key(|&(bx, by)| (by, bx));

        let pitch_tol = stroke + 2;
        let mut best_chain: Vec<(u32, u32)> = Vec::new();
        for i in 0..bars.len() {
            let mut chain = vec![bars[i]];
            for &cand in &bars[(i + 1)..] {
                let &(_, ly) = chain.last().unwrap();
                if cand.0.abs_diff(bars[i].0) <= 2 {
                    let dy = cand.1.saturating_sub(ly);
                    if dy.abs_diff(pitch) <= pitch_tol {
                        chain.push(cand);
                    }
                }
            }
            if chain.len() > best_chain.len() {
                best_chain = chain;
            }
        }

        if (2..=6).contains(&best_chain.len()) {
            let min_x = best_chain.iter().map(|b| b.0).min().unwrap_or(0);
            let min_y = best_chain.iter().map(|b| b.1).min().unwrap_or(0);
            let max_by = best_chain.iter().map(|b| b.1).max().unwrap_or(0) + bh;
            let bbox = Rect::new(min_x, min_y, bw, max_by.saturating_sub(min_y));
            return Some((best_chain.len() as u8, bbox));
        }
    }

    None
}

/// Stateful party-size tracker with cached ROI fast-path and a 15-second occlusion hold
/// (`hold_limit = 5` checks at 3-second cadence) matching Classic overlay expectations.
#[derive(Debug, Clone)]
pub struct PartyTracker {
    current_size: u8,
    missed_checks: u8,
    hold_limit: u8,
    last_box: Option<Rect>,
}

impl Default for PartyTracker {
    fn default() -> Self {
        Self::new(5)
    }
}

impl PartyTracker {
    pub fn new(hold_limit: u8) -> Self {
        Self {
            current_size: 1,
            missed_checks: 0,
            hold_limit: hold_limit.max(1),
            last_box: None,
        }
    }

    pub fn current_size(&self) -> u8 {
        self.current_size
    }

    pub fn observe_frame(&mut self, frame: &LumaImage) -> PartyDetection {
        let found = self
            .last_box
            .and_then(|prev| {
                let pad = 28u32;
                let rx = prev.x.saturating_sub(pad);
                let ry = prev.y.saturating_sub(pad);
                let rw = (prev.w + pad * 2).min(frame.width.saturating_sub(rx));
                let rh = (prev.h + pad * 2).min(frame.height.saturating_sub(ry));
                detect_party_panel_luma(frame, Some(Rect::new(rx, ry, rw, rh)))
            })
            .or_else(|| detect_party_panel_luma(frame, None));

        if let Some((count, bbox)) = found {
            self.current_size = count.clamp(1, 6);
            self.missed_checks = 0;
            self.last_box = Some(bbox);
            PartyDetection {
                size: self.current_size,
                held: false,
                panel_box: Some(bbox),
            }
        } else if self.current_size >= 2 && self.missed_checks < self.hold_limit {
            self.missed_checks += 1;
            PartyDetection {
                size: self.current_size,
                held: true,
                panel_box: self.last_box,
            }
        } else {
            self.current_size = 1;
            self.missed_checks = 0;
            self.last_box = None;
            PartyDetection {
                size: 1,
                held: false,
                panel_box: None,
            }
        }
    }
}

#[cfg(test)]
mod party_tests {
    use super::*;

    #[test]
    fn detects_solo_and_party_hp_bars_from_bgra() {
        let w = 160u32;
        let h = 160u32;
        let mut bgra = vec![20u8; (w * h * 4) as usize];
        assert_eq!(detect_party_size_from_bgra(&bgra, w, h), Some(1));

        // Draw 2 distinct bright-red teammate HP bars -> party of 3
        for &bar_y in &[20u32, 60u32] {
            for y in bar_y..(bar_y + 6) {
                for x in 20..90 {
                    let idx = ((y * w + x) * 4) as usize;
                    bgra[idx] = 30; // B
                    bgra[idx + 1] = 35; // G
                    bgra[idx + 2] = 230; // R
                    bgra[idx + 3] = 255;
                }
            }
        }
        assert_eq!(detect_party_size_from_bgra(&bgra, w, h), Some(3));
    }

    fn draw_party_bar_1x(img: &mut LumaImage, x0: u32, y0: u32, fill_luma: u8) {
        // Classic 67x11 party HP-bar frame: 1px outer black (0), 1px inner white rim (255),
        // rounded corners, and arbitrary interior fill (healthy red luma ~76 or greyed-out ~45).
        for dy in 0..11u32 {
            for dx in 0..67u32 {
                let is_corner = (dx == 0 || dx == 66) && (dy == 0 || dy == 10);
                if is_corner {
                    continue;
                }
                let v = if dy == 0 || dy == 10 || dx == 0 || dx == 66 {
                    0
                } else if dy == 1 || dy == 9 || dx == 1 || dx == 65 {
                    255
                } else {
                    fill_luma
                };
                img.set(x0 + dx, y0 + dy, v);
            }
        }
    }

    #[test]
    fn party_tracker_counts_67x11_frames_at_1x_and_2x_and_holds_15s_when_occluded() {
        let mut tracker = PartyTracker::new(5);
        let empty = LumaImage::filled(1024, 768, 95);
        assert_eq!(
            tracker.observe_frame(&empty),
            PartyDetection {
                size: 1,
                held: false,
                panel_box: None,
            }
        );

        // Draw a 4-person party on the LEFT side at 17px row pitch (including 1 dead/other-map grey row)
        let mut party4 = LumaImage::filled(1024, 768, 95);
        for (i, fill) in [76u8, 76, 42, 76].into_iter().enumerate() {
            draw_party_bar_1x(&mut party4, 48, 210 + (i as u32) * 17, fill);
        }
        let d4 = tracker.observe_frame(&party4);
        assert_eq!(d4.size, 4);
        assert!(!d4.held);

        // Temporarily cover the party list for 5 checks (~15s) -> holds 4, then resets to 1 on 6th miss
        for _ in 0..5 {
            let held = tracker.observe_frame(&empty);
            assert_eq!(held.size, 4);
            assert!(held.held);
        }
        let dropped = tracker.observe_frame(&empty);
        assert_eq!(dropped.size, 1);
        assert!(!dropped.held);

        // Verify 2x Ideal scale (2560x1440) with 6 party members on the RIGHT side
        let mut base_6 = LumaImage::filled(1280, 720, 110);
        for i in 0..6u32 {
            draw_party_bar_1x(&mut base_6, 1120, 140 + i * 17, 70);
        }
        let scaled_2x = base_6.scale_nearest(2);
        let d6 = tracker.observe_frame(&scaled_2x);
        assert_eq!(d6.size, 6);
        assert!(!d6.held);
    }
}
