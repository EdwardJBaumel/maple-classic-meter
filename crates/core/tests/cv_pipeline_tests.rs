use std::path::PathBuf;

use mcm_core::{
    expand_exp_box_to_status_row, hamming_distance, render_status_fixture, ExpValidation,
    FilterMode, Frame, GlyphBank, LumaImage, ReadQuality, Rect, RenderProfile, StatusRowParser,
};

#[test]
fn external_json_glyph_pack_loads_and_matches_builtin_parity() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let json_path = manifest_dir.join("../../assets/classic_status_glyphs.json");
    let raw = std::fs::read_to_string(&json_path).expect("glyph pack JSON exists");
    let bank = GlyphBank::from_json(&raw).expect("glyph pack parses");

    let line = "49 [2450/2500] [680/800] 245,120 [37.41%]";
    let img = bank.render_line(line, 12, 248, 5, 4, 1);
    let read = bank.read_line(&img);
    assert_eq!(read.text, line);
    assert!(read.mean_confidence > 0.85);
}

#[test]
fn malformed_glyph_pack_json_returns_error() {
    assert!(GlyphBank::from_json("{ invalid json").is_err());
    // Uneven row widths must fail validation
    let bad = r####"{"name":"bad","glyphs":[{"ch":"0","rows":["###","##"]}]}"####;
    assert!(GlyphBank::from_json(bad).is_err());
}

#[test]
fn recognizes_every_glyph_across_scales_and_bilinear_filter() {
    let bank = GlyphBank::classic_status_default();
    let charset = "0123456789 [250/500] 98,765 [14.02%]";

    for profile in [
        RenderProfile::Sharp1x,
        RenderProfile::Sharp2x,
        RenderProfile::Filtered2x,
    ] {
        let img = render_status_fixture(&bank, charset, profile);
        let read = bank.read_line(&img);
        assert_eq!(read.text, charset, "failed under {profile:?}");
        assert!(read.mean_confidence > 0.72, "low conf under {profile:?}");
        if profile == RenderProfile::Filtered2x {
            assert_eq!(read.calibration.filter_mode, FilterMode::BilinearFiltered);
        } else {
            assert_eq!(read.calibration.filter_mode, FilterMode::Sharp);
        }
    }

    // Also test 3x integer scaling (e.g. 4K monitor)
    let base = bank.render_line(charset, 10, 250, 6, 4, 1);
    let img3x = base.scale_nearest(3);
    let r3 = bank.read_line(&img3x);
    assert_eq!(r3.text, charset);
    assert!((r3.calibration.scale_factor - 3.0).abs() < 0.35);
}

#[test]
fn rejects_blank_low_contrast_and_cursor_occluded_exp_frames() {
    let parser = StatusRowParser::default();

    // Blank/uniform frame
    let blank = LumaImage::filled(200, 24, 30);
    let r_blank = parser.parse(&blank, 100, Some(49));
    assert_eq!(r_blank.quality, ReadQuality::Rejected);

    // Low-contrast noise (<35 dynamic range)
    let mut low_c = LumaImage::filled(120, 20, 40);
    for x in 10..40 {
        low_c.set(x, 10, 60);
    }
    let r_low = parser.parse(&low_c, 200, Some(49));
    assert_eq!(r_low.quality, ReadQuality::Rejected);

    // Simulate mouse cursor blacking out the leading '3' in `[37.41%]` -> reads `[7.41%]`
    // EXP-table cross-validation MUST reject this frame instead of corrupting EXP/hr!
    let line = "49 [2450/2500] [680/800] 245,120 [37.41%]";
    let mut img = parser.glyph_bank().render_line(line, 15, 245, 6, 4, 1);
    let read_clean = parser.parse(&img, 300, None);
    assert_eq!(read_clean.quality, ReadQuality::Valid);

    // Find the span for the '3' right after '[' in `[37.41%]` (last '[' span + 1)
    let last_lbracket_idx = read_clean
        .spans
        .iter()
        .rposition(|s| s.ch == '[')
        .expect("has opening bracket");
    let leading_digit_rect = read_clean.spans[last_lbracket_idx + 1].rect;
    for y in leading_digit_rect.y..(leading_digit_rect.y + leading_digit_rect.h) {
        for x in leading_digit_rect.x..(leading_digit_rect.x + leading_digit_rect.w) {
            img.set(x, y, 15);
        }
    }

    let r_occluded = parser.parse(&img, 400, Some(49));
    assert_eq!(r_occluded.quality, ReadQuality::Rejected);
    assert!(matches!(
        r_occluded.exp_validation,
        Some(ExpValidation::Mismatch { .. })
    ));
}

#[test]
fn png_roundtrip_preserves_status_parse_accuracy() {
    let parser = StatusRowParser::default();
    let line = "49 [2130/2500] [636/800] 245,240 [37.43%]";
    let luma = render_status_fixture(parser.glyph_bank(), line, RenderProfile::Filtered2x);
    let frame = luma.to_rgba_frame(5_000);

    let tmp_path = std::env::temp_dir().join("mcm_roundtrip_test.png");
    frame.save_png(&tmp_path).expect("save png");

    let loaded = Frame::load_png(&tmp_path, 5_000).expect("load png");
    let _ = std::fs::remove_file(&tmp_path);

    let parsed = parser.parse(&loaded.to_luma(), 5_000, None);
    assert_eq!(parsed.quality, ReadQuality::Valid);
    assert_eq!(parsed.level, Some(49));
    assert_eq!(parsed.hp, Some(2130));
    assert_eq!(parsed.mp, Some(636));
    assert_eq!(parsed.exp, Some(245_240));
}

#[test]
fn status_row_left_expansion_clamps_safely_across_resolutions() {
    // 1080p window: EXP box at right side of bottom status bar
    let exp_box = Rect::new(980, 1052, 180, 12);
    let expanded = expand_exp_box_to_status_row(exp_box, 1920, 1080);
    assert!(expanded.x < exp_box.x);
    assert_eq!(expanded.x + expanded.w, exp_box.x + exp_box.w);
    assert!(expanded.y + expanded.h <= 1080);

    // Small 800x600 window: expansion must clamp at x=0 without underflow
    let small_exp = Rect::new(300, 580, 140, 10);
    let clamped = expand_exp_box_to_status_row(small_exp, 800, 600);
    assert_eq!(clamped.x, 0);
    assert_eq!(clamped.w, 440);
    assert!(clamped.y + clamped.h <= 600);
}

#[test]
fn dhash_is_invariant_to_brightness_offset_and_distinguishes_shapes() {
    let mut icon_a = LumaImage::filled(32, 32, 20);
    for y in 6..26 {
        for x in 6..18 {
            icon_a.set(x, y, 200);
        }
    }
    // Same icon with +30 brightness shift
    let mut icon_a_bright = icon_a.clone();
    for p in &mut icon_a_bright.pixels {
        *p = p.saturating_add(30);
    }
    assert_eq!(
        hamming_distance(icon_a.dhash_64(), icon_a_bright.dhash_64()),
        0
    );

    // Distinct icon shape (diagonal band on right side) must have large Hamming distance
    let mut icon_b = LumaImage::filled(32, 32, 20);
    for y in 4..28 {
        for x in 4..28 {
            if (x + y) % 8 < 4 {
                icon_b.set(x, y, 220);
            }
        }
    }
    assert!(hamming_distance(icon_a.dhash_64(), icon_b.dhash_64()) >= 14);
}
