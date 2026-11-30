use mcm_core::{FrameSource, LumaImage, MapOcrProvider, Rect, ViewportCalibrator};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CaptureWinError {
    #[error("Windows capture is only available on Windows targets")]
    UnsupportedPlatform,
    #[error("MapleStory window not found (title containing '{0}')")]
    WindowNotFound(String),
    #[error("Win32 capture call failed: {0}")]
    CaptureFailed(String),
}

/// Configuration for locating and cropping the MapleStory Classic window on Windows.
#[derive(Debug, Clone)]
pub struct WinCaptureConfig {
    pub title_substring: String,
    /// Optional user-selected status-row ROI relative to client area.
    /// When `None`, `ViewportCalibrator` automatically trims ultrawide/4:3 pillarboxes
    /// and locates the status-row text band across any resolution, DPI, or window mode.
    pub status_roi_override: Option<Rect>,
    /// Optional minimap title ROI relative to client area.
    pub minimap_roi_override: Option<Rect>,
}

impl Default for WinCaptureConfig {
    fn default() -> Self {
        Self {
            title_substring: "MapleStory".to_string(),
            status_roi_override: None,
            minimap_roi_override: None,
        }
    }
}

/// Native Windows read-only screen capture adapter.
/// - Enables Per-Monitor DPI v2 awareness so physical pixels match across 100%-200% scaling.
/// - Supports Windowed, Borderless Fullscreen, and Exclusive Fullscreen (auto-fallback from
///   window DC capture to desktop screen DC when hardware acceleration returns a black frame).
/// - Uses `ViewportCalibrator` to automatically recalibrate on resize, Alt+Enter fullscreen toggle,
///   or dragging across monitors with different DPIs.
pub struct WindowsCaptureSource {
    config: WinCaptureConfig,
    calibrator: ViewportCalibrator,
    #[cfg(target_os = "windows")]
    party_tracker: mcm_core::PartyTracker,
    #[cfg(target_os = "windows")]
    start_instant: std::time::Instant,
    #[cfg(target_os = "windows")]
    last_capture_method: &'static str,
}

impl WindowsCaptureSource {
    pub fn new(config: WinCaptureConfig) -> Result<Self, CaptureWinError> {
        #[cfg(target_os = "windows")]
        {
            win_impl::enable_per_monitor_dpi_v2();
            Ok(Self {
                config,
                calibrator: ViewportCalibrator::new(),
                party_tracker: mcm_core::PartyTracker::default(),
                start_instant: std::time::Instant::now(),
                last_capture_method: "Waiting",
            })
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = config;
            Err(CaptureWinError::UnsupportedPlatform)
        }
    }

    pub fn config(&self) -> &WinCaptureConfig {
        &self.config
    }

    pub fn calibrator(&self) -> &ViewportCalibrator {
        &self.calibrator
    }
}

/// Physical screen placement and focus state of the MapleStory window for RuneLite-style docking.
#[derive(Debug, Clone, Copy)]
pub struct GameWindowPlacement {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
    pub dpi_scale: f32,
    pub game_or_overlay_focused: bool,
}

pub fn query_game_window_placement(
    title_substring: &str,
    overlay_pid: u32,
) -> Option<GameWindowPlacement> {
    #[cfg(target_os = "windows")]
    {
        win_impl::get_game_placement(title_substring, overlay_pid)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (title_substring, overlay_pid);
        None
    }
}

/// Detects if an existing overlay window with `title_exact` is already running on Windows,
/// restores and focuses it, and returns `true` so a duplicate launch exits cleanly instead of
/// hitting a WebView2 user-data lock error (`0x800700AA`).
pub fn focus_existing_overlay_if_running(title_exact: &str) -> bool {
    #[cfg(target_os = "windows")]
    {
        win_impl::focus_existing_window(title_exact)
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = title_exact;
        false
    }
}

/// Zero-bundle Windows 10/11 built-in OCR (`Windows.Media.Ocr`) for minimap titles.
/// Only invoked when `MapChangeGate` detects a perceptual-hash change in the minimap header.
pub struct WinRtMapOcr;

impl WinRtMapOcr {
    pub fn new() -> Result<Self, CaptureWinError> {
        #[cfg(target_os = "windows")]
        {
            Ok(Self)
        }
        #[cfg(not(target_os = "windows"))]
        {
            Err(CaptureWinError::UnsupportedPlatform)
        }
    }

    /// Checks whether the Windows 10/11 user-profile OCR engine is installed and ready.
    pub fn is_engine_available(&self) -> bool {
        #[cfg(target_os = "windows")]
        {
            win_impl::is_ocr_engine_available()
        }
        #[cfg(not(target_os = "windows"))]
        {
            false
        }
    }

    /// Runs OS-native `Windows.Media.Ocr` on a color-isolated HUD text mask
    /// (inverts to crisp black ink on white paper with an 8px margin + 3x upscale).
    pub fn read_hud_mask(&mut self, mask: &LumaImage) -> Option<String> {
        #[cfg(target_os = "windows")]
        {
            win_impl::ocr_inverted_mask(mask)
        }
        #[cfg(not(target_os = "windows"))]
        {
            let _ = mask;
            None
        }
    }
}

#[cfg(not(target_os = "windows"))]
impl FrameSource for WindowsCaptureSource {
    fn capture_status_row(&mut self) -> Option<(LumaImage, u64)> {
        None
    }
}

#[cfg(not(target_os = "windows"))]
impl MapOcrProvider for WinRtMapOcr {
    fn read_title(&mut self, _minimap_title_roi: &LumaImage) -> Option<String> {
        None
    }
}

#[cfg(target_os = "windows")]
mod win_impl {
    use super::*;
    use mcm_core::{
        bottom_status_search_band, detect_active_viewport, diagnose_frame_health,
        extract_classic_hud_text_mask, minimap_title_search_band, top_right_buff_search_band,
        CaptureFrameHealth, DisplayGeometry,
    };
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;
    use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
    use windows::Media::Ocr::OcrEngine;
    use windows::Storage::Streams::DataWriter;
    use windows::Win32::Foundation::{BOOL, HWND, LPARAM, POINT, RECT};
    use windows::Win32::Graphics::Gdi::{
        BitBlt, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
        GetDC, GetDIBits, GetMonitorInfoW, MonitorFromWindow, ReleaseDC, SelectObject, BITMAPINFO,
        BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, MONITORINFO, MONITOR_DEFAULTTONEAREST, SRCCOPY,
    };
    use windows::Win32::UI::HiDpi::{
        GetDpiForWindow, SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetClassNameW, GetClientRect, GetForegroundWindow, GetWindowRect,
        GetWindowTextLengthW, GetWindowTextW, GetWindowThreadProcessId, IsIconic, IsWindowVisible,
        SetForegroundWindow, ShowWindow, SW_RESTORE,
    };

    pub fn enable_per_monitor_dpi_v2() {
        unsafe {
            let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        }
    }

    struct FindState {
        needle: String,
        best_rank: (u8, i64),
        found: Option<(HWND, String)>,
    }

    unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let state = &mut *(lparam.0 as *mut FindState);
        if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
            return BOOL(1);
        }
        let mut cls_buf = [0u16; 256];
        let cls_len = GetClassNameW(hwnd, &mut cls_buf);
        let cls_name = if cls_len > 0 {
            OsString::from_wide(&cls_buf[..cls_len as usize])
                .to_string_lossy()
                .into_owned()
        } else {
            String::new()
        };
        let cls_lower = cls_name.to_ascii_lowercase();

        let len = GetWindowTextLengthW(hwnd);
        let title = if len > 0 {
            let mut buf = vec![0u16; (len + 1) as usize];
            let copied = GetWindowTextW(hwnd, &mut buf);
            if copied > 0 {
                OsString::from_wide(&buf[..copied as usize])
                    .to_string_lossy()
                    .into_owned()
            } else {
                String::new()
            }
        } else {
            String::new()
        };

        let lower = title.to_ascii_lowercase();
        let needle_lower = state.needle.to_ascii_lowercase();

        let is_maple_class = cls_lower == "maplestoryclass";
        let is_browser_or_shell_class = cls_lower.starts_with("chrome_widgetwin")
            || cls_lower.contains("mozilla")
            || cls_lower == "cabinetwclass"
            || cls_lower == "applicationframewindow"
            || cls_lower == "progman"
            || cls_lower == "shell_traywnd";
        let is_non_game_title = lower.contains("maple classic meter")
            || lower.contains("telemetry hud")
            || lower.contains("google chrome")
            || lower.contains("microsoft edge")
            || lower.contains("mozilla firefox")
            || lower.contains("brave")
            || lower.contains("visual studio")
            || lower.contains("antigravity")
            || lower.contains("nexon launcher");

        let matched_rank = if is_maple_class {
            2u8
        } else if !title.is_empty()
            && lower.contains(&needle_lower)
            && (!is_browser_or_shell_class || needle_lower.contains("meter"))
            && (!is_non_game_title || needle_lower.contains("meter"))
        {
            1u8
        } else {
            0u8
        };

        if matched_rank > 0 {
            let mut rc = RECT::default();
            let _ = GetClientRect(hwnd, &mut rc);
            let cw = (rc.right - rc.left).max(0);
            let ch = (rc.bottom - rc.top).max(0);
            if cw >= 240 && ch >= 180 {
                let area = (cw as i64) * (ch as i64);
                let rank = (matched_rank, area);
                if rank > state.best_rank {
                    let mut pid = 0u32;
                    GetWindowThreadProcessId(hwnd, Some(&mut pid));
                    let shown_title = if title.is_empty() {
                        "MapleStory".to_string()
                    } else {
                        title
                    };
                    let desc = format!("{shown_title} [Class: {cls_name}, PID: {pid}, {cw}x{ch}]");
                    state.best_rank = rank;
                    state.found = Some((hwnd, desc));
                }
            }
        }
        BOOL(1)
    }

    fn find_game_window(needle: &str) -> Option<(HWND, String)> {
        let mut state = FindState {
            needle: needle.to_string(),
            best_rank: (0, 0),
            found: None,
        };
        unsafe {
            let _ = EnumWindows(Some(enum_cb), LPARAM(&mut state as *mut FindState as isize));
        }
        state.found
    }

    pub fn get_game_placement(needle: &str, overlay_pid: u32) -> Option<GameWindowPlacement> {
        let (hwnd, _) = find_game_window(needle)?;
        unsafe {
            if IsIconic(hwnd).as_bool() || !IsWindowVisible(hwnd).as_bool() {
                return None;
            }
            let mut wrc = RECT::default();
            GetWindowRect(hwnd, &mut wrc).ok()?;
            let w = (wrc.right - wrc.left).max(0) as u32;
            let h = (wrc.bottom - wrc.top).max(0) as u32;
            if w < 240 || h < 180 {
                return None;
            }
            let dpi = GetDpiForWindow(hwnd);
            let dpi_scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };

            let fg = GetForegroundWindow();
            let mut fg_pid = 0u32;
            if !fg.is_invalid() {
                GetWindowThreadProcessId(fg, Some(&mut fg_pid));
            }
            let mut game_pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut game_pid));
            let focused =
                fg == hwnd || (fg_pid != 0 && (fg_pid == game_pid || fg_pid == overlay_pid));

            Some(GameWindowPlacement {
                x: wrc.left,
                y: wrc.top,
                w,
                h,
                dpi_scale,
                game_or_overlay_focused: focused,
            })
        }
    }

    fn query_display_geometry(hwnd: HWND) -> Option<DisplayGeometry> {
        unsafe {
            let mut rc = RECT::default();
            GetClientRect(hwnd, &mut rc).ok()?;
            let cw = (rc.right - rc.left).max(0) as u32;
            let ch = (rc.bottom - rc.top).max(0) as u32;

            let mut origin = POINT { x: 0, y: 0 };
            let _ = ClientToScreen(hwnd, &mut origin);

            let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let mut mi = MONITORINFO {
                cbSize: std::mem::size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            let _ = GetMonitorInfoW(hmon, &mut mi);
            let mon_w = (mi.rcMonitor.right - mi.rcMonitor.left).max(1) as u32;
            let mon_h = (mi.rcMonitor.bottom - mi.rcMonitor.top).max(1) as u32;

            let dpi = GetDpiForWindow(hwnd);
            let dpi_scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };

            Some(DisplayGeometry {
                client_x: origin.x,
                client_y: origin.y,
                client_w: cw,
                client_h: ch,
                monitor_x: mi.rcMonitor.left,
                monitor_y: mi.rcMonitor.top,
                monitor_w: mon_w,
                monitor_h: mon_h,
                dpi_scale,
            })
        }
    }

    fn capture_dc_roi_luma(
        hdc_src: windows::Win32::Graphics::Gdi::HDC,
        src_x: i32,
        src_y: i32,
        w: u32,
        h: u32,
    ) -> Option<LumaImage> {
        if w == 0 || h == 0 || hdc_src.is_invalid() {
            return None;
        }
        unsafe {
            let hdc_mem = CreateCompatibleDC(hdc_src);
            let hbm = CreateCompatibleBitmap(hdc_src, w as i32, h as i32);
            let old = SelectObject(hdc_mem, hbm);

            let ok = BitBlt(
                hdc_mem, 0, 0, w as i32, h as i32, hdc_src, src_x, src_y, SRCCOPY,
            )
            .is_ok();

            let mut pixels = vec![0u8; (w as usize) * (h as usize)];
            if ok {
                let mut bi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: w as i32,
                        biHeight: -(h as i32), // top-down DIB
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
                let lines = GetDIBits(
                    hdc_mem,
                    hbm,
                    0,
                    h,
                    Some(bgra.as_mut_ptr() as *mut _),
                    &mut bi,
                    DIB_RGB_COLORS,
                );
                if lines > 0 {
                    for (dst, px) in pixels.iter_mut().zip(bgra.chunks_exact(4)) {
                        let b = px[0] as u32;
                        let g = px[1] as u32;
                        let r = px[2] as u32;
                        *dst = ((77 * r + 150 * g + 29 * b) >> 8) as u8;
                    }
                }
            }

            SelectObject(hdc_mem, old);
            let _ = DeleteObject(hbm);
            let _ = DeleteDC(hdc_mem);

            ok.then(|| LumaImage {
                width: w,
                height: h,
                pixels,
            })
        }
    }

    /// Captures a client-relative ROI, automatically falling back to the desktop screen DC
    /// if the window DC returns a black or flat DirectX clear frame.
    fn capture_client_roi_luma(hwnd: HWND, geom: &DisplayGeometry, roi: Rect) -> Option<LumaImage> {
        unsafe {
            let hdc_win = GetDC(hwnd);
            let img_win = capture_dc_roi_luma(hdc_win, roi.x as i32, roi.y as i32, roi.w, roi.h);
            ReleaseDC(hwnd, hdc_win);

            if let Some(ref img) = img_win {
                if diagnose_frame_health(img) == CaptureFrameHealth::Healthy {
                    return img_win;
                }
            }

            // Fallback: desktop screen DC at physical screen coordinates (handles DirectX/DWM)
            let hdc_screen = GetDC(HWND::default());
            let screen_x = geom.client_x.saturating_add(roi.x as i32);
            let screen_y = geom.client_y.saturating_add(roi.y as i32);
            let img_screen = capture_dc_roi_luma(hdc_screen, screen_x, screen_y, roi.w, roi.h);
            ReleaseDC(HWND::default(), hdc_screen);
            img_screen.or(img_win)
        }
    }

    fn capture_dc_roi_bgra(
        hdc_src: windows::Win32::Graphics::Gdi::HDC,
        src_x: i32,
        src_y: i32,
        w: u32,
        h: u32,
    ) -> Option<Vec<u8>> {
        if w == 0 || h == 0 || hdc_src.is_invalid() {
            return None;
        }
        unsafe {
            let hdc_mem = CreateCompatibleDC(hdc_src);
            let hbm = CreateCompatibleBitmap(hdc_src, w as i32, h as i32);
            let old = SelectObject(hdc_mem, hbm);
            let ok = BitBlt(
                hdc_mem, 0, 0, w as i32, h as i32, hdc_src, src_x, src_y, SRCCOPY,
            )
            .is_ok();
            let mut bgra = vec![0u8; (w as usize) * (h as usize) * 4];
            let mut got = false;
            if ok {
                let mut bi = BITMAPINFO {
                    bmiHeader: BITMAPINFOHEADER {
                        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
                        biWidth: w as i32,
                        biHeight: -(h as i32),
                        biPlanes: 1,
                        biBitCount: 32,
                        biCompression: BI_RGB.0,
                        ..Default::default()
                    },
                    ..Default::default()
                };
                let lines = GetDIBits(
                    hdc_mem,
                    hbm,
                    0,
                    h,
                    Some(bgra.as_mut_ptr() as *mut _),
                    &mut bi,
                    DIB_RGB_COLORS,
                );
                got = lines > 0;
            }
            SelectObject(hdc_mem, old);
            let _ = DeleteObject(hbm);
            let _ = DeleteDC(hdc_mem);
            got.then_some(bgra)
        }
    }

    fn bgra_is_healthy(bgra: &[u8]) -> bool {
        if bgra.len() < 16 {
            return false;
        }
        let (mut min_v, mut max_v) = (255u8, 0u8);
        for px in bgra.chunks_exact(4).step_by(4) {
            let luma = ((77 * px[2] as u32 + 150 * px[1] as u32 + 29 * px[0] as u32) >> 8) as u8;
            min_v = min_v.min(luma);
            max_v = max_v.max(luma);
        }
        max_v.saturating_sub(min_v) >= 16
    }

    fn capture_client_roi_bgra(
        hwnd: HWND,
        geom: &DisplayGeometry,
        roi: Rect,
    ) -> Option<(Vec<u8>, &'static str)> {
        unsafe {
            let hdc_win = GetDC(hwnd);
            let buf_win = capture_dc_roi_bgra(hdc_win, roi.x as i32, roi.y as i32, roi.w, roi.h);
            ReleaseDC(hwnd, hdc_win);
            if let Some(b) = buf_win {
                if bgra_is_healthy(&b) {
                    return Some((b, "Window GDI"));
                }
                let hdc_screen = GetDC(HWND::default());
                let screen_x = geom.client_x.saturating_add(roi.x as i32);
                let screen_y = geom.client_y.saturating_add(roi.y as i32);
                let buf_screen = capture_dc_roi_bgra(hdc_screen, screen_x, screen_y, roi.w, roi.h);
                ReleaseDC(HWND::default(), hdc_screen);
                return buf_screen
                    .map(|s| (s, "Desktop DWM"))
                    .or(Some((b, "Window GDI (Flat)")));
            }
            let hdc_screen = GetDC(HWND::default());
            let screen_x = geom.client_x.saturating_add(roi.x as i32);
            let screen_y = geom.client_y.saturating_add(roi.y as i32);
            let buf_screen = capture_dc_roi_bgra(hdc_screen, screen_x, screen_y, roi.w, roi.h);
            ReleaseDC(HWND::default(), hdc_screen);
            buf_screen.map(|s| (s, "Desktop DWM"))
        }
    }

    impl FrameSource for WindowsCaptureSource {
        fn capture_status_row(&mut self) -> Option<(LumaImage, u64)> {
            let Some((hwnd, _)) = find_game_window(&self.config.title_substring) else {
                self.last_capture_method = "Searching";
                return None;
            };
            let geom = query_display_geometry(hwnd)?;
            if !geom.is_visible_on_monitor() {
                self.last_capture_method = "Minimized";
                return None;
            }
            let ts = self.start_instant.elapsed().as_millis() as u64;

            if let Some(override_roi) = self.config.status_roi_override {
                let (bgra, method) = capture_client_roi_bgra(hwnd, &geom, override_roi)?;
                self.last_capture_method = method;
                let masked = extract_classic_hud_text_mask(&bgra, override_roi.w, override_roi.h);
                return Some((masked, ts));
            }

            // Detect active non-pillarboxed viewport on attach/resize, then capture the bottom HUD
            // in 32-bit BGRA so RGB color-masking strips red HP, blue MP, and yellow EXP bars cleanly.
            let active = if self.calibrator.needs_recalibration(&geom) {
                let full_rect = Rect::new(0, 0, geom.client_w, geom.client_h);
                capture_client_roi_luma(hwnd, &geom, full_rect)
                    .map(|f| detect_active_viewport(&f))
                    .unwrap_or(full_rect)
            } else {
                self.calibrator
                    .locked()
                    .map(|c| c.active_viewport)
                    .unwrap_or_else(|| Rect::new(0, 0, geom.client_w, geom.client_h))
            };

            let target_roi = self
                .calibrator
                .locked()
                .map(|c| c.status_row_roi)
                .unwrap_or_else(|| bottom_status_search_band(active));
            let (bgra, method) = capture_client_roi_bgra(hwnd, &geom, target_roi)?;
            self.last_capture_method = method;
            let masked = extract_classic_hud_text_mask(&bgra, target_roi.w, target_roi.h);
            Some((masked, ts))
        }

        fn capture_minimap_title(&mut self) -> Option<LumaImage> {
            let (hwnd, _) = find_game_window(&self.config.title_substring)?;
            let geom = query_display_geometry(hwnd)?;
            if !geom.is_visible_on_monitor() {
                return None;
            }
            let roi = self
                .config
                .minimap_roi_override
                .or_else(|| self.calibrator.locked().map(|c| c.minimap_title_roi))
                .unwrap_or_else(|| {
                    minimap_title_search_band(Rect::new(0, 0, geom.client_w, geom.client_h))
                });
            capture_client_roi_luma(hwnd, &geom, roi)
        }

        fn capture_party_size(&mut self) -> Option<u8> {
            let (hwnd, _) = find_game_window(&self.config.title_substring)?;
            let geom = query_display_geometry(hwnd)?;
            if !geom.is_visible_on_monitor() {
                return None;
            }
            let full = Rect::new(0, 0, geom.client_w, geom.client_h);
            let frame = capture_client_roi_luma(hwnd, &geom, full)?;
            Some(self.party_tracker.observe_frame(&frame).size)
        }

        fn capture_buff_bar(&mut self) -> Option<LumaImage> {
            let (hwnd, _) = find_game_window(&self.config.title_substring)?;
            let geom = query_display_geometry(hwnd)?;
            if !geom.is_visible_on_monitor() {
                return None;
            }
            let active = self
                .calibrator
                .locked()
                .map(|c| c.active_viewport)
                .unwrap_or_else(|| Rect::new(0, 0, geom.client_w, geom.client_h));
            let roi = top_right_buff_search_band(active);
            let (bgra, _) = capture_client_roi_bgra(hwnd, &geom, roi)?;
            Some(extract_classic_hud_text_mask(&bgra, roi.w, roi.h))
        }

        fn capture_full_frame(&mut self) -> Option<LumaImage> {
            let (hwnd, _) = find_game_window(&self.config.title_substring)?;
            let geom = query_display_geometry(hwnd)?;
            if !geom.is_visible_on_monitor() {
                return None;
            }
            capture_client_roi_luma(hwnd, &geom, Rect::new(0, 0, geom.client_w, geom.client_h))
        }

        fn window_title(&self) -> Option<String> {
            find_game_window(&self.config.title_substring).map(|(_, t)| t)
        }

        fn capture_method_label(&self) -> &'static str {
            self.last_capture_method
        }
    }

    pub fn focus_existing_window(title_exact: &str) -> bool {
        struct ExactState {
            target: String,
            found: Option<HWND>,
        }
        unsafe extern "system" fn cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
            let state = &mut *(lparam.0 as *mut ExactState);
            let len = GetWindowTextLengthW(hwnd);
            if len <= 0 {
                return BOOL(1);
            }
            let mut buf = vec![0u16; (len + 1) as usize];
            let copied = GetWindowTextW(hwnd, &mut buf);
            if copied > 0 {
                let title = OsString::from_wide(&buf[..copied as usize])
                    .to_string_lossy()
                    .into_owned();
                if title.eq_ignore_ascii_case(&state.target) {
                    state.found = Some(hwnd);
                    return BOOL(0);
                }
            }
            BOOL(1)
        }
        let mut state = ExactState {
            target: title_exact.to_string(),
            found: None,
        };
        unsafe {
            let _ = EnumWindows(Some(cb), LPARAM(&mut state as *mut ExactState as isize));
            if let Some(hwnd) = state.found {
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
                return true;
            }
        }
        false
    }

    pub fn is_ocr_engine_available() -> bool {
        OcrEngine::TryCreateFromUserProfileLanguages().is_ok()
    }

    fn ocr_luma_roi(roi: &LumaImage, invert: bool) -> Option<String> {
        let engine = OcrEngine::TryCreateFromUserProfileLanguages().ok()?;
        let writer = DataWriter::new().ok()?;

        let scale: u32 = if roi.height < 36 { 3 } else { 2 };
        let out_w = roi.width.saturating_mul(scale);
        let out_h = roi.height.saturating_mul(scale);
        if out_w == 0 || out_h == 0 {
            return None;
        }
        let min_v = roi.pixels.iter().copied().min().unwrap_or(0);
        let max_v = roi.pixels.iter().copied().max().unwrap_or(255);
        let span = max_v.saturating_sub(min_v).max(1) as u32;

        let mut bgra = Vec::with_capacity((out_w as usize) * (out_h as usize) * 4);
        for y in 0..out_h {
            let sy = y / scale;
            for x in 0..out_w {
                let sx = x / scale;
                let raw = roi.get(sx, sy);
                let norm = (((raw.saturating_sub(min_v) as u32) * 255) / span) as u8;
                let v = if invert {
                    255u8.saturating_sub(norm)
                } else {
                    norm
                };
                bgra.extend_from_slice(&[v, v, v, 255]);
            }
        }

        writer.WriteBytes(&bgra).ok()?;
        let buf = writer.DetachBuffer().ok()?;
        let bmp = SoftwareBitmap::CreateCopyFromBuffer(
            &buf,
            BitmapPixelFormat::Bgra8,
            out_w as i32,
            out_h as i32,
        )
        .ok()?;
        let res = engine.RecognizeAsync(&bmp).ok()?.get().ok()?;
        let text = res.Text().ok()?.to_string_lossy();
        (!text.trim().is_empty()).then_some(text)
    }

    impl MapOcrProvider for WinRtMapOcr {
        fn read_title(&mut self, minimap_title_roi: &LumaImage) -> Option<String> {
            // Try contrast-normalized first, then inverted (dark ink on white paper) for
            // translucent Classic minimap headers with bright white map titles.
            ocr_luma_roi(minimap_title_roi, false).or_else(|| ocr_luma_roi(minimap_title_roi, true))
        }
    }

    pub fn ocr_inverted_mask(mask: &LumaImage) -> Option<String> {
        if mask.width == 0 || mask.height == 0 {
            return None;
        }
        let engine = OcrEngine::TryCreateFromUserProfileLanguages().ok()?;
        let writer = DataWriter::new().ok()?;

        let scale: u32 = if mask.height < 48 { 3 } else { 2 };
        let pad: u32 = 8;
        let out_w = mask.width.saturating_mul(scale) + pad * 2;
        let out_h = mask.height.saturating_mul(scale) + pad * 2;
        let mut bgra = vec![255u8; (out_w as usize) * (out_h as usize) * 4];

        for y in 0..(mask.height * scale) {
            let sy = y / scale;
            let dst_y = y + pad;
            for x in 0..(mask.width * scale) {
                let sx = x / scale;
                let dst_x = x + pad;
                // Invert bright foreground (248) -> black ink (0) on white paper (255)
                let ink = if mask.get(sx, sy) >= 140 { 0u8 } else { 255u8 };
                let off = ((dst_y as usize) * (out_w as usize) + (dst_x as usize)) * 4;
                bgra[off] = ink;
                bgra[off + 1] = ink;
                bgra[off + 2] = ink;
                bgra[off + 3] = 255;
            }
        }

        writer.WriteBytes(&bgra).ok()?;
        let buf = writer.DetachBuffer().ok()?;
        let bmp = SoftwareBitmap::CreateCopyFromBuffer(
            &buf,
            BitmapPixelFormat::Bgra8,
            out_w as i32,
            out_h as i32,
        )
        .ok()?;
        let res = engine.RecognizeAsync(&bmp).ok()?.get().ok()?;
        let text = res.Text().ok()?.to_string_lossy();
        (!text.trim().is_empty()).then_some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_config_targets_maplestory_window() {
        let cfg = WinCaptureConfig::default();
        assert_eq!(cfg.title_substring, "MapleStory");
        assert!(cfg.status_roi_override.is_none());
        assert!(cfg.minimap_roi_override.is_none());
    }

    #[cfg(not(target_os = "windows"))]
    #[test]
    fn non_windows_platform_returns_unsupported_error_cleanly() {
        assert!(matches!(
            WindowsCaptureSource::new(WinCaptureConfig::default()),
            Err(CaptureWinError::UnsupportedPlatform)
        ));
        assert!(matches!(
            WinRtMapOcr::new(),
            Err(CaptureWinError::UnsupportedPlatform)
        ));
    }
}
