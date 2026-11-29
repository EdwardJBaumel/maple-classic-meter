# Calibrating Maple Classic Meter to Real Classic World Screenshots

Maple Classic Meter ships with a zero-dependency bitmap glyph engine (`crates/core/src/glyph.rs`) and an external JSON template pack (`assets/classic_status_glyphs.json`) so you can calibrate against exact MapleStory Classic World client fonts without recompiling or bundling Tesseract.

## 1. Test a Saved Status-Bar Crop

Capture a PNG of the bottom status strip (`LV | HP [cur/max] | MP [cur/max] | EXP [cur (pct%)]`) and run:

```bash
cargo run --release -p mcm-cli -- inspect path/to/status_strip.png 49
```

The CLI prints structured JSON containing:
- `level`, `hp`, `hp_max`, `mp`, `mp_max`, `exp`, `exp_pct`
- `exp_validation` (`Valid`, `PercentageOnly`, or `Mismatch` against the Classic Lv 1–100 EXP table)
- `calibration.scale_factor` (`1x`, `2x`, `Ideal`) and `calibration.filter_mode` (`Sharp` vs `BilinearFiltered`)
- `parse_us` (exact single-pass latency in microseconds)
- `spans` (bounding box and NCC confidence score for every matched character)

## 2. Updating the Font Pack

If Nexon updates the client UI font:
1. Extract crisp `1x` binary masks (`#` = foreground pixel, `.` = background) for `0–9`, `/`, `[`, `]`, `%`, `.`, `,`.
2. Update `assets/classic_status_glyphs.json`.
3. Add your real cropped PNGs to `tests/frames/` and verify 100% accuracy via:

```bash
cargo test --workspace
cargo run --release -p mcm-cli -- replay
```

## 3. Benchmarking CV Pipeline Changes

Before merging any change to `glyph.rs` or `status_row.rs`, verify latency stays sub-millisecond:

```bash
cargo bench -p mcm-core
```
