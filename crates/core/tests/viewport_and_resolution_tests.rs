use mcm_core::{
    detect_active_viewport, diagnose_frame_health, render_status_fixture, CaptureFrameHealth,
    DisplayGeometry, GlyphBank, LumaImage, ReadQuality, Rect, RenderProfile, StatusRowParser,
    ViewportCalibrator, WindowMode,
};

/// Composes a synthetic full MapleStory Classic game window at any resolution,
/// optionally with ultrawide/4:3 black pillarboxes, textured map background,
/// and a bottom status bar rendered at the chosen scale/filter profile.
fn render_full_game_window(
    bank: &GlyphBank,
    client_w: u32,
    client_h: u32,
    pillarbox_px: u32,
    status_line: &str,
    scale_factor: u32,
    bilinear_blur: bool,
) -> LumaImage {
    let mut canvas = LumaImage::filled(client_w, client_h, 0);

    // Fill active (non-pillarboxed) game world with mid-tone background so pillarbox trimming is realistic
    let active_x0 = pillarbox_px;
    let active_x1 = client_w.saturating_sub(pillarbox_px);
    for y in 0..client_h {
        for x in active_x0..active_x1 {
            canvas.set(x, y, 42);
        }
    }

    // Draw dark bottom HUD strip inside the active viewport
    let hud_h = (28 * scale_factor).min(client_h / 5);
    let hud_y0 = client_h.saturating_sub(hud_h);
    for y in hud_y0..client_h {
        for x in active_x0..active_x1 {
            canvas.set(x, y, 16);
        }
    }

    // Render the status line at the requested integer scale (+ optional bilinear blur)
    let mut text_img = if bilinear_blur && scale_factor == 2 {
        render_status_fixture(bank, status_line, RenderProfile::Filtered2x)
    } else {
        let base = bank.render_line(status_line, 16, 246, 4, 2, 1);
        base.scale_nearest(scale_factor)
    };
    if bilinear_blur && scale_factor != 2 {
        text_img = text_img.apply_bilinear_filter_blur();
    }

    // Center text horizontally inside the active viewport's bottom HUD strip
    let active_w = active_x1.saturating_sub(active_x0);
    let dst_x = active_x0 + active_w.saturating_sub(text_img.width) / 2;
    let dst_y = hud_y0 + hud_h.saturating_sub(text_img.height) / 2;

    for y in 0..text_img.height {
        if dst_y + y >= client_h {
            break;
        }
        for x in 0..text_img.width {
            if dst_x + x >= active_x1 {
                break;
            }
            canvas.set(dst_x + x, dst_y + y, text_img.get(x, y));
        }
    }
    canvas
}

#[test]
fn calibrates_and_parses_across_800x600_720p_1080p_1440p_ultrawide_and_4k() {
    let parser = StatusRowParser::default();
    let line = "49 [2450/2500] [680/800] 245,120 [37.41%]";

    struct Case {
        name: &'static str,
        w: u32,
        h: u32,
        mon_w: u32,
        mon_h: u32,
        dpi: f32,
        pillarbox: u32,
        scale: u32,
        blur: bool,
        expected_mode: WindowMode,
    }

    let cases = [
        Case {
            name: "800x600_windowed_1x",
            w: 800,
            h: 600,
            mon_w: 1920,
            mon_h: 1080,
            dpi: 1.0,
            pillarbox: 0,
            scale: 1,
            blur: false,
            expected_mode: WindowMode::Windowed,
        },
        Case {
            name: "1280x720_windowed_1x",
            w: 1280,
            h: 720,
            mon_w: 1920,
            mon_h: 1080,
            dpi: 1.25,
            pillarbox: 0,
            scale: 1,
            blur: false,
            expected_mode: WindowMode::Windowed,
        },
        Case {
            name: "1920x1080_borderless_fullscreen_1x",
            w: 1920,
            h: 1080,
            mon_w: 1920,
            mon_h: 1080,
            dpi: 1.0,
            pillarbox: 0,
            scale: 1,
            blur: false,
            expected_mode: WindowMode::BorderlessFullscreen,
        },
        Case {
            name: "2560x1440_qhd_borderless_2x_filtered",
            w: 2560,
            h: 1440,
            mon_w: 2560,
            mon_h: 1440,
            dpi: 1.5,
            pillarbox: 0,
            scale: 2,
            blur: true,
            expected_mode: WindowMode::BorderlessFullscreen,
        },
        Case {
            name: "3440x1440_ultrawide_pillarboxed_2x_filtered",
            w: 3440,
            h: 1440,
            mon_w: 3440,
            mon_h: 1440,
            dpi: 1.0,
            pillarbox: 440, // 2560px centered 16:9 canvas inside 3440px ultrawide
            scale: 2,
            blur: true,
            expected_mode: WindowMode::BorderlessFullscreen,
        },
        Case {
            name: "3840x2160_4k_uhd_3x",
            w: 3840,
            h: 2160,
            mon_w: 3840,
            mon_h: 2160,
            dpi: 2.0,
            pillarbox: 0,
            scale: 3,
            blur: false,
            expected_mode: WindowMode::BorderlessFullscreen,
        },
    ];

    for c in cases {
        let frame = render_full_game_window(
            parser.glyph_bank(),
            c.w,
            c.h,
            c.pillarbox,
            line,
            c.scale,
            c.blur,
        );
        let geom = DisplayGeometry {
            client_x: if c.expected_mode == WindowMode::BorderlessFullscreen {
                0
            } else {
                120
            },
            client_y: if c.expected_mode == WindowMode::BorderlessFullscreen {
                0
            } else {
                80
            },
            client_w: c.w,
            client_h: c.h,
            monitor_x: 0,
            monitor_y: 0,
            monitor_w: c.mon_w,
            monitor_h: c.mon_h,
            dpi_scale: c.dpi,
        };
        assert_eq!(
            geom.window_mode(),
            c.expected_mode,
            "mode mismatch for {}",
            c.name
        );

        let mut calibrator = ViewportCalibrator::new();
        let (cal, reading) = calibrator
            .calibrate_and_parse(&frame, &geom, &parser, 1_000, None)
            .unwrap_or_else(|| panic!("failed to calibrate {}", c.name));

        assert_eq!(
            reading.quality,
            ReadQuality::Valid,
            "bad read for {}",
            c.name
        );
        assert_eq!(reading.level, Some(49), "lv mismatch for {}", c.name);
        assert_eq!(reading.hp, Some(2450), "hp mismatch for {}", c.name);
        assert_eq!(reading.mp, Some(680), "mp mismatch for {}", c.name);
        assert_eq!(reading.exp, Some(245_120), "exp mismatch for {}", c.name);

        if c.pillarbox > 0 {
            assert_eq!(
                cal.active_viewport.x, c.pillarbox,
                "pillarbox left for {}",
                c.name
            );
            assert_eq!(
                cal.active_viewport.w,
                c.w - 2 * c.pillarbox,
                "pillarbox width for {}",
                c.name
            );
            // Minimap title ROI must be anchored inside the active canvas, NOT inside the black bar!
            assert_eq!(cal.minimap_title_roi.x, c.pillarbox);
        }
    }
}

#[test]
fn recalibrates_automatically_on_windowed_to_fullscreen_toggle_and_monitor_move() {
    let parser = StatusRowParser::default();
    let line = "49 [2450/2500] [680/800] 245,120 [37.41%]";
    let mut calibrator = ViewportCalibrator::new();

    // Start in 1280x720 Windowed on primary monitor (100% DPI)
    let geom_win = DisplayGeometry {
        client_x: 100,
        client_y: 100,
        client_w: 1280,
        client_h: 720,
        monitor_x: 0,
        monitor_y: 0,
        monitor_w: 1920,
        monitor_h: 1080,
        dpi_scale: 1.0,
    };
    let frame_win = render_full_game_window(parser.glyph_bank(), 1280, 720, 0, line, 1, false);
    assert!(calibrator.needs_recalibration(&geom_win));
    let (cal1, _) = calibrator
        .calibrate_and_parse(&frame_win, &geom_win, &parser, 1_000, None)
        .expect("windowed calibration");
    assert!(!calibrator.needs_recalibration(&geom_win));
    assert_eq!(calibrator.recalibration_count(), 1);

    // Toggle Alt+Enter -> Borderless Fullscreen 2560x1440 on secondary left monitor (negative x, 150% DPI)
    let geom_fs = DisplayGeometry {
        client_x: -2560,
        client_y: 0,
        client_w: 2560,
        client_h: 1440,
        monitor_x: -2560,
        monitor_y: 0,
        monitor_w: 2560,
        monitor_h: 1440,
        dpi_scale: 1.5,
    };
    assert!(geom_fs.is_visible_on_monitor());
    assert_eq!(geom_fs.window_mode(), WindowMode::BorderlessFullscreen);
    assert!(calibrator.needs_recalibration(&geom_fs));

    let frame_fs = render_full_game_window(parser.glyph_bank(), 2560, 1440, 0, line, 2, true);
    let (cal2, reading2) = calibrator
        .calibrate_and_parse(&frame_fs, &geom_fs, &parser, 2_000, None)
        .expect("fullscreen recalibration");
    assert_eq!(calibrator.recalibration_count(), 2);
    assert_ne!(cal1.status_row_roi, cal2.status_row_roi);
    assert_eq!(reading2.exp, Some(245_120));
}

#[test]
fn detects_black_fullscreen_frames_and_offscreen_windows_cleanly() {
    let black = LumaImage::filled(800, 600, 0);
    assert_eq!(
        diagnose_frame_health(&black),
        CaptureFrameHealth::BlackFrame
    );

    let flat = LumaImage::filled(800, 600, 128);
    assert_eq!(
        diagnose_frame_health(&flat),
        CaptureFrameHealth::UniformOccluded
    );

    let offscreen = DisplayGeometry {
        client_x: 4000,
        client_y: 0,
        client_w: 1280,
        client_h: 720,
        monitor_x: 0,
        monitor_y: 0,
        monitor_w: 1920,
        monitor_h: 1080,
        dpi_scale: 1.0,
    };
    assert!(!offscreen.is_visible_on_monitor());

    // Letterboxed frame (black bars top and bottom)
    let mut letterbox = LumaImage::filled(1280, 960, 0);
    for y in 120..840 {
        for x in 0..1280 {
            letterbox.set(x, y, 50);
        }
    }
    assert_eq!(
        detect_active_viewport(&letterbox),
        Rect::new(0, 120, 1280, 720)
    );
}
