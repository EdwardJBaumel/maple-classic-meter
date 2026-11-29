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
