# Roadmap & Backlog — Maple Classic Meter (MCM)

> **Focus Rule:** **Finish Grinding first (v0.1.0-alpha → v1.0 Public Beta).** Grinding is already built in `v0.1.0-alpha` (`46/46` Rust tests, `5/5` Vitest, `8/8` browser E2E, `139.5 µs` parse) — finish real-pixel calibration, live Windows verification, and HUD polish before building the RuneLite QoL backlog.

---

## Completed Baseline (`v0.1.0-alpha` — Verified Green)
- [x] Pure-Rust CV/glyph engine (`crates/core`), Classic Lv 1–100 EXP table cross-validation, multi-res/ultrawide/DPI `ViewportCalibrator`.
- [x] True Classic economics (`economics.rs`): HP/MP potion classification, Critical Recovery disambiguation + stat-based expected heal offset, MP-delta star/ammo burn + Mastery refund.
- [x] Snapshot-only inventory mesos & 64-bit `dHash` ETC grid differ (`inventory.rs`), Character Stat (`S`) / Skill (`K`) parser (`character.rs`), hash-gated map matcher (`maps.rs`), SQLite store (`storage.rs`).
- [x] Native Windows DPI-aware capture + 0-MB `Windows.Media.Ocr` (`crates/capture-win`), Forgotten Hollow simulator (`crates/capture-mock`), CLI (`crates/cli`), `296 KB` WASM build (`crates/wasm`).
- [x] Tauri v2 + React/TS overlay HUD (`apps/overlay`: Mini / Bar / Card / Expanded + Frame Inspector) + CI/Release/Pages workflows.

---

## Active Track: Grinding Ship-Ready (Now → v1.0)

### Priority 1 — Real-Pixel Calibration `[DO FIRST]`
`assets/classic_status_glyphs.json` currently uses a synthetic 5×7 font.
- [ ] Capture 3–5 real MapleStory Classic screenshots (windowed & fullscreen, `Default Ratio (Filter Applied)` ON vs OFF, Inventory Mesos open, optional `S`/`K` sheets).
- [ ] Clean-room extract exact 1× bitmap templates from Edward's screenshots into `assets/classic_status_glyphs.json` (never copy from upstream repos).
- [ ] Wire `StatusRowParser` to load `assets/classic_status_glyphs.json` by default.
- [ ] Verify via `cargo run --release -p mcm-cli -- inspect <screenshot.png> 49` and commit cropped fixtures into `tests/frames/` + `crates/core/tests/`.

### Priority 2 — Live In-Game Windows Smoke Test
- [ ] Install Rust toolchain (`rustup` + MSVC build tools) and build native Windows binary (`npm --prefix apps/overlay run tauri:build`).
- [ ] Live test against MapleStory Classic with Frame Inspector open: window attach, pillarbox trim, `LV/HP/MP/EXP` lock, `WinRtMapOcr` map title, `Alt+Enter` windowed ↔ fullscreen recalibration.
- [ ] Run a 10-minute **Forgotten Hollow** grind verifying EXP, Orange Potions, Lemons, Critical Recovery procs, Lucky Seven star burn, and `<1%` Task Manager CPU.

### Priority 3 — Grinding UX Polish, Minimum Parity Bar & Public Launch (`v1.0`)
**Clean-Room Minimum Feature Parity Bar (vs. `Maple-Classic-Exp-Overlay v0.9.13-beta` — zero copied code/assets):**
- [ ] **Real Live Attach (No Simulator Leakage):** Never seed fake `"Forgotten Hollow"` / `1,592,500` mesos / hardcoded class in live mode; show explicit `Waiting for MapleStory` → `Live` status and a Start/Reset control.
- [ ] **Fault-Tolerant Partial Reads:** Temporary failure on map, class, mesos, or level badge never freezes live EXP tracking.
- [ ] **Lv 57+ Percentage-Only EXP Support:** Handles high-level EXP bars showing `%`-only cleanly across level-ups without stalling.
- [ ] **Minimap OCR + Session Lifecycle:** Enhanced `2×–3×` contrast-normalized `WinRtMapOcr`, full Classic map catalog + raw fallback, 15s inactivity & town auto-pause, automatic per-map session split, and **`No Reset` toggle** (`Split on Map Change` vs. `Keep Session`).
- [ ] **Live Level, Class & Party Context:** Real detected Level + Class (manual override + Stat/Skill snapshot), plus Party Size (`1–6`) selector logged on every session.
- [ ] **Full Classic Economics:** Mesos/hr + HP/MP potions (with `CriticalRecoveryProfile` UI controls) + MP-delta star/ammo burn + snapshot ETC diff.
- [ ] **Overlay Ergonomics & Hotkeys:** True frameless tiny `Mini` pill window resize (`setSize`, `setDecorations(false)`, `setAlwaysOnTop(true)`), opacity slider, click-through toggle, and customizable global hotkeys (Pause, Reset, Toggle `No Reset`, Cycle Mode).
- [ ] **Opt-In Bug / Health Reporting:** In-app bug/feedback form + strictly opt-in anonymized diagnostics (off by default to keep `SECURITY.md` zero-network baseline).

**Technical Polish & Launch:**
- [ ] **Expose already-built core features in UI:**
  - `CriticalRecoveryProfile` controls in `Economics` tab wired to Tauri commands.
  - Character Stat (`S`) / Skill (`K`) snapshot button wired to `character.rs` + SQLite `character_profiles`.
- [ ] **Lightweight perf polish:** Crop bottom 15% of `<video>` in `webCapture.ts`, feature-gate `png` out of `mcm-wasm` + enable LTO/strip (`~35–45%` smaller), drop poll rate to `0.33 Hz` while `AutoPaused`.
- [ ] **Public release:** Flip repo Public so `release.yml` attaches GitHub Build Provenance Attestations and `pages.yml` deploys the live WASM demo.

---

## Backlog: RuneLite-Style QoL Suite (v1.5+ / Post-Grinding)

> Parked intentionally until Priorities 1–3 ship. Every item builds cleanly on `crates/core` + Tauri v2 while preserving our **read-only screen capture** and **zero-network default (`SECURITY.md`)** guardrails.

### B1. Future ETC Lookahead Tracker ("Quest-Safe Sell Advisor") `[HIGHEST QOL ROI]`
- Tracks total ETC requirements across **all future quests** for your character.
- Dynamically decrements required counts as you complete quests (checkboxes or on-demand Completed Quest tab scan) so you always know **`KEEP X`** vs. **`0 FUTURE USES — SAFE TO SELL`**.
- Plugs directly into the already-built `crates/core/src/inventory.rs` 32×32 ETC grid snapshot differ (`0%` CPU while grinding).

### B2. Quest-Driven Recommended Training Areas
- Links active & upcoming quests (kill targets + ETC drop tables) to recommended training maps for your detected level/class.
- Recommends grinding maps that maximize `EXP/hr` **while** knocking out upcoming quest ETC requirements simultaneously.

### B3. Maple Map Buddy–Style World Map Overlay (`W`)
- Inspired by [`GitFist/Maple-Map-Buddy`](https://github.com/GitFist/Maple-Map-Buddy) (UX reference only; closed-source binaries).
- Auto-opens when the in-game World Map (`W`) is detected; hides immediately when closed or game loses focus.
- Pins monsters, NPCs, quest items, and level-appropriate training spots directly on the map.

### B4. Local Static Game DB (MeowDB-Style) + Context-Triggered Overlays
- Versioned local static Classic DB (JSON/SQLite): mobs, maps, base equip stat rolls, skills, quests, NPC shops, and leveling guides (`0 ms` offline queries, no live scraping).
- **Skill Leveling Guide Overlay (`K`):** Appears beside open Skill window; reads level + SP left and highlights next SP allocation.
- **AP / Stat Guide Overlay (`S`):** Target secondary stat caps for upcoming equip tiers.
- **Hover Item Stat Overlay (Tooltip):** Detects dark translucent hover tooltips → shows rolled stat delta vs. Classic base average/max, future ETC quest badge, and NPC/market value.

### B4.5. Active Buff Usage & Expiration Tracking (Top-Right Buff Bar)
- Tracks Classic buffs (`Haste`, `Claw/Weapon Booster`, `Magic Guard`, `Meso Up`, `Meso Guard`, `Rage`, `Hyper Body`, `Meditation`, `Bless`, `Holy Symbol`, `Sharp Eyes`) via 32×32 icon matching on the top-right buff bar.
- Accounts for active buff effects on economics/EXP (e.g. Holy Symbol, Meso Up, Magic Guard) and fires RuneLite-style rebuff alerts when icons flash near expiration.

### B5. Opt-In Market Aggregator & Overlay Price Alerts (from `HANDOFF.md` Priority 4)
- Strictly **opt-in (off by default)** to keep `SECURITY.md` zero-network posture intact.
- Aggregates **Cozy (`cozy.markets`)**, **MetaCW (`metacw.com`)**, and **MesoWatch** (`Lowest Ask` vs. `Recent Sold Median`), fires non-intrusive corner price-alert toasts, and auto-prices consumables & sell lists.

### B6. Opt-In Per-Page User Feedback & Anonymized Grinding Telemetry
- Embedded per-page feedback action (Map Guide, Skill Guide, Training Spot, Frame Inspector) attaching page context for bug/data fixes.
- Strictly **opt-in** anonymized grinding benchmarks `(class, level, map, exp/hr, net_mesos/hr)` to power community training spot rankings.

### B7. Cross-Platform macOS Adapter (`crates/capture-mac`)
- Plugs `ScreenCaptureKit` + Apple `Vision` OCR into the OS-agnostic `crates/core` traits (`FrameSource`, `TextRecognizer`, `CapturePermissionState`) — reusing ~95% of the codebase and 100% of the React/TS overlay.
