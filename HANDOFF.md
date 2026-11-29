# Maple Classic Meter (MCM) — Local Windows Agent Handoff

**Written:** Saturday, Nov 28, 2026 (Pacific)  
**Target local path:** `C:\Users\zonka\dev\projects\maple-classic-meter`  
**Repo:** `https://github.com/EdwardJBaumel/maple-classic-meter` (private during live testing; flip public once calibrated & verified in-game)

---

## 1. User Style & Constraints
- **Communication:** Numbers first, short, direct. Classic World only.
- **Clean-room rule (CRITICAL):** MCM is an **independent, original resume project**—NOT a fork of `beanguri/Maple-Classic-Exp-Overlay`. Never copy code, `assets/fonts_v2/`, or `assets/maps.txt` from that repo. Extract all glyph templates directly from Edward's own MapleStory Classic screenshots.
- **Safety / Open-Source Posture:** 100% read-only screen capture, zero memory reading, zero input injection, zero outbound network crates (`SECURITY.md` documents every Win32 API import).
- **Character context (from Nov 27–28 handoff):**
  - Lv 49 Night Walker (Assassin), LUK 255, STR 4 (permanent), Critical Throw 16 (15% crit, 1.42x crit dmg), Kumbi stars (Lucky Seven Lv 20 = 16 MP, 2 stars = 300 mesos/cast), Claw Mastery 20, Critical Recovery taken.
  - Primary test map: **Forgotten Hollow** (Echopus 107 EXP, Aqumander 98 EXP, Duskmander 133 EXP).
  - Potions: Orange Potion (+250 HP, 150m), Lemon (+150 MP, 150m).

---

## 2. What Is Already Built & Verified

### Architecture
```
maple-classic-meter/
├── crates/
│   ├── core/          # Pure Rust CV/glyph engine, Classic Lv 1-100 EXP table, economics,
│   │                  #   multi-res/ultrawide/DPI ViewportCalibrator, Character/Skill parser,
│   │                  #   ETC snapshot grid differ, SQLite store, replay suite & Criterion benches
│   ├── capture-win/   # Native Win32 Per-Monitor DPI v2 ROI capture + fullscreen screen-DC fallback + 0-MB WinRT OCR
│   ├── capture-mock/  # Forgotten Hollow Lv 49 live simulator
│   ├── cli/           # `mcm` CLI: replay, inspect <png>, demo-session
│   └── wasm/          # `mcm-wasm` WebAssembly build (296 KB) for live browser mode / GitHub Pages
├── apps/overlay/      # Tauri v2 + React + TS + Vanilla CSS HUD (Mini / Bar / Card / Expanded + Frame Inspector)
├── assets/            # classic_status_glyphs.json (currently synthetic 5x7 — calibrate to real pixels first!)
├── tests/             # e2e_browser_test.py (Playwright + Chrome E2E)
└── .github/workflows/ # ci.yml, release.yml (Windows exe + attestations), pages.yml (WASM site)
```

### Verified Baseline (all green, 0 warnings)
- **Rust tests (`cargo test --workspace`):** **46 / 46 passed** (unit, CV pipeline, economics/Critical Recovery, session/SQLite/ETC grid, multi-res `800×600`→`4K` + `3440×1440` ultrawide pillarbox + DPI/fullscreen recalibration, CLI subprocess E2E).
- **Criterion benchmarks (release):** `139.5 µs` (1x sharp), `191.7 µs` (2x bilinear-filtered), `303.9 ns` (state tick).
- **Frontend (`npm --prefix apps/overlay test`):** **5 / 5 passed** (Vitest + Testing Library).
- **Headless Chrome E2E (`tests/e2e_browser_test.py`):** **8 / 8 passed** (live 24/24 WASM self-test in ~27 ms, live PNG upload parse in ~1.6 ms, 0 console errors).
- **Prebuilt Windows alpha zip:** Uploaded to GitHub Release `v0.1.0-alpha` (`MapleClassicMeter-v0.1.0-alpha-win64.zip`, **5.8 MB**).

---

## 3. Priority Next Steps for the Local Windows Agent

### Priority 1 — Real-Pixel Calibration (Do This First!)
`assets/classic_status_glyphs.json` currently holds a synthetic 5×7 font.
1. Capture 3–5 real MapleStory Classic screenshots from Edward's PC:
   - Normal windowed / fullscreen play showing bottom status strip (`LV`, `HP`, `MP`, `EXP`) + top-left minimap.
   - `Default Ratio (Filter Applied)` ON vs OFF.
   - Inventory open showing Mesos box (and optionally Character Stat `S` + Skill `K` windows).
2. Extract clean-room bitmap templates from Edward's screenshots into `assets/classic_status_glyphs.json` and load it by default in `StatusRowParser` (currently `StatusRowParser::default()` uses the built-in 5×7 bank—wire `include_str!("../../../assets/classic_status_glyphs.json")` or runtime load).
3. Test with `cargo run --release -p mcm-cli -- inspect <real_screenshot.png> 49` and add real cropped fixtures to `crates/core/tests/`.

### Priority 2 — Live In-Game Smoke Test on Windows
1. Build natively with MSVC on Windows (gives a single self-contained `.exe` with static WebView2 loader):
   ```powershell
   cd apps\overlay
   npm install
   npm run tauri:build
   ```
2. Launch `MapleStory` + `MapleClassicMeter.exe` with **Frame Inspector** open:
   - Verify `WindowsCaptureSource` finds the window, trims any pillarbox, locks the status strip, and reads `LV`, `HP`, `MP`, `EXP`, and map title (`WinRtMapOcr`).
   - Toggle `Alt+Enter` (windowed ↔ fullscreen) and confirm `ViewportCalibrator` recalibrates cleanly.
   - Run a 10-minute Forgotten Hollow grind comparing EXP, Orange Potions, Lemons, Critical Recovery procs, Lucky Seven star spend, and Task Manager CPU (`<1%`).

### Priority 3 — UX & Roadmap Polish Before Flipping Repo Public
1. **True frameless tiny `Mini` pill window on Windows:** Wire Tauri window resize (`setSize`, `setDecorations(false)`, `setAlwaysOnTop(true)`) when switching between `Mini` / `Bar` / `Card` / `Expanded` (currently CSS shrinks the container inside the Tauri window).
2. **UI controls for already-built core features:**
   - Expose `CriticalRecoveryProfile` (`crit_chance`, `avg_heal_hp`, `use_expected_offset_credit`) in the `Economics` tab and wire to Tauri command.
   - Expose Character Stat (`S`) / Skill (`K`) snapshot capture button (`crates/core/src/character.rs` + SQLite `character_profiles` are already implemented and tested).
3. **Lightweight tweaks (post-validation):**
   - Crop only the bottom 15% of `<video>` in `apps/overlay/src/lib/webCapture.ts` (cuts browser screenshare readback ~7x).
   - Feature-gate `png` crate out of `mcm-wasm` + enable Cargo LTO/strip (`opt-level = "z"`, `lto = true`) to shrink WASM & `.exe` ~35–45%.
   - Slow polling to `0.33 Hz` while `AutoPaused`.
4. **Public launch:** Flip repo to Public on GitHub so `release.yml` automatically attaches GitHub Build Provenance Attestations (`gh attestation verify`) and `pages.yml` deploys the live Rust-WASM web demo.

### Priority 4 (v1.5 / Future) — Opt-In Market Aggregator & Overlay Price Alerts
- **Goal:** Aggregate Classic World market data (**Cozy (`cozy.markets`)**, **MetaCW (`metacw.com`)**, **MesoWatch**) into one unified view showing **Lowest Ask vs. Recent Sold Median** (asks ≠ sales) and FM channel/shop info.
- **Overlay Price-Alert Toasts:** User sets item + stat-roll alert rules (e.g., `Steel Pow +7 DEX <= 380k`, `Claw Attack 10% <= 55k`) → triggers a non-intrusive always-on-top corner toast notification in-game when hit.
- **Sell-List & Economics Synergy:** Auto-suggests shop asks (`scrolls = sold median × 1.10`, equips undercut densest asks) and feeds live consumable prices into MCM's Net Mesos/hr ledger.
- **Safety & Etiquette Guardrails:** Strictly **opt-in** (keeps zero-network default in `SECURITY.md` intact when off), polite cached polling (60–120s or shared lightweight read-only cache proxy), and respects each site's public endpoints/ToS (never bypasses anti-bot/CAPTCHAs).

---

## 4. Quick Local Commands (Windows PowerShell)
```powershell
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run --release -p mcm-cli -- replay
cargo run --release -p mcm-cli -- inspect path\to\status.png 49
npm --prefix apps/overlay test
npm --prefix apps/overlay run tauri:build
```
