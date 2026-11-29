# Maple Classic Meter (MCM)

A ground-up, screen-only telemetry overlay for **MapleStory Classic World** built in **Rust + Tauri v2 (React/TypeScript)**.

Designed to replace heavy Python/PyInstaller/Tesseract overlays with a deterministic, sub-millisecond computer vision pipeline, real Classic economics (potions, skill-heal disambiguation, and throwing star/arrow burn), and local-first SQLite analytics.

---

## Why Maple Classic Meter?

| Dimension | Legacy Python Overlay | Maple Classic Meter |
|---|---|---|
| **Architecture** | Monolithic Python + dual v1/v2 shadow readers | Modular Rust workspace (`core`, `capture-win`, `capture-mock`, `cli`) + Tauri v2 |
| **OCR Runtime** | Bundled Tesseract binary (~78.7 MB zip) | Pure-Rust bitmap glyph matcher + 0 MB OS-native `Windows.Media.Ocr` (hash-gated) |
| **Potion Tracking** | Fragile quick-slot bar icon scraping | Single-pass status-row `LV / HP / MP / EXP` parser + physics-aware classifier |
| **Ammo / Star Burn** | Not tracked | MP-delta skill-cast estimator (e.g. Lucky Seven `16 MP` → 2 stars, Mastery refund) |
| **ETC Drop Value** | Expensive/noisy live OCR over map art | Zero live drop OCR; opt-in static ETC-tab grid snapshot diff (0% CPU while grinding) |
| **Verification** | Ad-hoc scripts | Deterministic frame-replay suite + Criterion microbenchmarks in CI |

---

## Architecture

```
maple-classic-meter/
├── crates/
│   ├── core/            # Pure Rust CV/glyph engine, Classic EXP table, economics, SQLite, replay
│   ├── capture-win/     # Windows read-only ROI capture + 0-MB WinRT OCR adapter
│   ├── capture-mock/    # Deterministic Forgotten Hollow simulator & replay frame source
│   └── cli/             # Headless CLI: replay accuracy gate, PNG frame inspector, demo runner
└── apps/
    └── overlay/         # Tauri v2 shell + React/TypeScript HUD (Bar / Card / Expanded + Frame Inspector)
```

### Key Technical Highlights
- **Single-Pass Unified Status Strip (`crates/core/src/status_row.rs`):** Captures `LV`, `HP [cur/max]`, `MP [cur/max]`, and `EXP [cur (pct%)]` in one ROI crop with automatic scale (`1x`/`2x`/`Ideal`) and bilinear-filter (`Default Ratio (Filter Applied)`) calibration.
- **EXP-Table Cross-Validation (`crates/core/src/exp_table.rs`):** Exact MapleStory Classic World Levels 1–100 table; rejects partial/occluded OCR frames whenever displayed EXP disagrees with displayed `%`.
- **Physics-Aware Economics (`crates/core/src/economics.rs`):** Matches known Classic HP/MP potion sizes *before* checking the Critical Recovery skill-heal percentage band (`4%–15%`), preventing Orange Potion (`+250 HP` on `2,500 HP` = `10%`) from being misclassified as a free skill heal. Estimates throwing star/arrow burn directly from MP drops with zero extra OCR.
- **Snapshot-Only Inventory Mesos & ETC Grid (`crates/core/src/inventory.rs`):** Hash-gated static inventory meso box reader with automatic trade/NPC/storage transfer exclusion, plus a 64-bit `dHash` ETC-tab snapshot differ.
- **Hash-Gated Map Detection (`crates/core/src/maps.rs`):** Runs OS-native `Windows.Media.Ocr` only when minimap header pixels change, fuzzy-matched against Classic maps with Roman-numeral OCR error correction.

---

## Measured Benchmarks (Release, Criterion)

| Benchmark | Measured Median | Notes |
|---|---|---|
| `status_row_parse_1x_sharp` | **139.5 µs** | Single-pass `LV + HP + MP + EXP` glyph parse + Classic EXP validation |
| `status_row_parse_2x_bilinear_filtered` | **191.7 µs** | Handles `Default Ratio (Filter Applied)` blur + auto scale/filter detection |
| `session_ingest_tick` | **303.9 ns** | State machine tick (EXP delta, potion vs skill heal, MP→ammo cast, rolling 5m) |
| Deterministic replay suite | **24 / 24 (100%)** | `p50 = 179 µs`, `p95 = 226 µs`, `p99 = 291 µs` across 1x/2x/filtered + rejection cases |
| Release binary (`maple-classic-meter` CLI + SQLite) | **2.8 MB** | Unstripped native Rust binary vs 78.7 MB Python/Tesseract baseline |

---

## Quick Start

### Run Core Tests, Replay Suite, & Benchmarks
```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo run --release -p mcm-cli -- replay
cargo run --release -p mcm-cli -- demo-session 180
cargo bench -p mcm-core
```

### Inspect a Saved Status-Bar Screenshot
```bash
cargo run --release -p mcm-cli -- inspect path/to/status_strip.png 49
```

### Test & Preview the Overlay HUD
```bash
cd apps/overlay
npm install
npm test
npm run dev
```

### Launch on Windows (Portable `MapleClassicMeter.exe`)
1. Download **`MapleClassicMeter.exe`** from the GitHub **Releases** page (built automatically by GitHub Actions with `SHA256SUMS.txt` and provenance attestation).
2. Double-click **`MapleClassicMeter.exe`** — no installer, no `_internal` folder, and no Tesseract bundle required (Windows 10/11 includes WebView2).
3. Start MapleStory Classic World; Maple Classic Meter auto-attaches and calibrates to your window size/DPI.

### Build Locally on Windows (Optional)
```powershell
cd apps\overlay
npm install
npm run tauri:build
# Outputs portable exe at: src-tauri\target\release\mcm-overlay.exe
# And NSIS installer at:  src-tauri\target\release\bundle\nsis\
```

---

## Safety & Privacy
- **100% Read-Only Screen Capture:** Never reads game memory, inspects packets, or sends keyboard/mouse inputs.
- **Zero Outbound Network:** No HTTP client crates or telemetry servers—all session history stays in local SQLite (`%APPDATA%\MapleClassicMeter\sessions.db`).
- **60-Second Audit & Attested Builds:** See [SECURITY.md](SECURITY.md) for exact Win32 API imports and `gh attestation verify` instructions.

## Credits & License
- Classic World Lv 1–100 EXP table reference: NiaMeowDB.
- Planning & Design Docs: [HANDOFF.md](HANDOFF.md) · [Architecture & macOS Readiness](docs/ARCHITECTURE.md) · [Roadmap & Backlog](docs/ROADMAP.md) · [References](docs/REFERENCES.md) · [Calibration Guide](docs/calibration.md)
- License: **MIT** (free to use, inspect, and fork).
