# Architecture — Maple Classic Meter (MCM)

> **Vision:** Start as the fastest, lightest, most accurate **grinding meter** for MapleStory Classic — built on a clean, read-only screen-capture engine that naturally grows into a **RuneLite-style modular QoL companion** without ever touching game memory.

---

## 1. Why Build Ground-Up (Instead of Forking)

Upstream [`beanguri/Maple-Classic-Exp-Overlay`](https://github.com/beanguri/Maple-Classic-Exp-Overlay) proved screen-only tracking works for MapleStory Classic, but carries heavy structural debt:
- **~78.7 MB Windows download** (PyInstaller + bundled Tesseract OCR just to read minimap names).
- **Dual-reader bloat**: legacy + v2 EXP/party/mesos readers running simultaneously ("shadow mode").
- **Fragile potion tracking**: scraping 3 quick-slot bar layouts × 2 UI sizes × bilinear filter states + icon matching.
- **Incomplete Classic economics**: no throwing-star/arrow burn, no clean ETC valuation without noisy live drop/chat OCR.

Building from scratch gives both a superior daily-driver tool (**~6–10 MB**, **<1–2 ms/tick**, **<1% CPU**) and a clean, extensible plugin architecture.

---

## 2. Tech Stack

| Layer | Choice | Why |
| :--- | :--- | :--- |
| **Core CV & State Engine** | Pure Rust (`crates/core`) | Zero OpenCV/Tesseract deps; deterministic `<1 ms` bitmap glyph matching & state machine; compiles/tests identically on Linux CI & Windows. |
| **Screen Capture (Windows)** | Rust `windows` crate (WGC / DXGI + BitBlt fallback) | Low-overhead ROI capture; handles DPI scaling, windowed/fullscreen, and multi-monitor negative coordinates. |
| **Map & Tooltip OCR** | Windows built-in `Windows.Media.Ocr` (`0 MB`) | Eliminates 30+ MB Tesseract bundle; only invoked when perceptual hash (`dHash`) changes. |
| **HUD & Plugin UI** | Tauri v2 + React + TypeScript (`apps/overlay`) | Frameless always-on-top HUD (Mini / Bar / Card / Expanded), sparklines, plugin panels, ~6–10 MB total release size. |
| **Local Persistence & Game DB** | Local SQLite (`rusqlite`) + Static JSON packs | Instant offline queries for session history, map benchmarks, EXP table, items, mobs, quests, skills, and training guides. |
| **Verification** | Offline Frame-Replay Suite + `criterion` Benchmarks | Automated accuracy (%) and latency (µs) regression gates in GitHub Actions on every PR. |

*(Optional future adapter: `crates/capture-mac` using macOS ScreenCaptureKit + Apple Vision OCR, plugging into untouched `crates/core`.)*

---

## 2.5 Cross-Platform Contract (Windows-First, macOS-Ready)

We build Windows first (where most players are), while keeping **~95% of the codebase OS-agnostic** so adding macOS later is just one isolated adapter crate (`crates/capture-mac`):

1. **Zero OS imports in `crates/core`:** All CV, glyph matching, economics, SQLite, and Game DB logic talk only to two tiny traits:
   - `FrameSource` → returns a generic `CapturedFrame { width, height, scale_factor, rgba, client_bounds }` (implemented by `capture-win`, `capture-mock`, and later `capture-mac`).
   - `TextRecognizer` → `recognize_text(&ImageCrop) -> Result<String>` (`Windows.Media.Ocr` on Windows; Apple `Vision` later on macOS).
2. **DPI & Retina Normalization from Day 1:** Always track `scale_factor: f32` and express every ROI relative to the **game client viewport** (never raw OS screen pixels or Windows-only HWND coordinates). This seamlessly bridges Windows 100%–200% DPI and macOS 2x Retina backing stores.
3. **Permission Hook:** Expose `CapturePermissionState` (`Granted | PromptRequired | Denied`) in the capture trait so the UI can cleanly guide macOS users through Screen Recording permissions later without refactoring.
4. **Tauri v2 Handles the Overlay Layer:** Transparent always-on-top windows, click-through (`set_ignore_cursor_events`), system tray, `app_data_dir()` paths, and `CmdOrCtrl` global hotkeys are cross-platform out of the box.
5. **CI Verification:** `crates/core` and `apps/overlay` build and pass tests on Linux/Windows/macOS runners with zero Windows-only leaks.

---

## 3. Target Workspace Layout (Hexagonal / Plugin-Ready)

```text
maple-classic-meter/
├── crates/
│   ├── core/            # Pure-Rust CV, glyph matching, economics, session state, plugin contracts
│   ├── capture-win/     # Windows WGC / BitBlt capture + Windows.Media.Ocr
│   ├── capture-mock/    # Deterministic PNG/timeline frame replay for CI & local dev
│   ├── gamedb/          # (Phase 4+) Static local Classic DB (maps, mobs, items, skills, quests)
│   └── cli/             # Headless replay, frame inspection, demo sessions, benchmarks
├── apps/
│   └── overlay/         # Tauri v2 + React/TypeScript HUD & modular plugin panels
├── data/                # Versioned glyph packs, Classic EXP table, maps, consumables, game DB JSON
├── tests/
│   └── frames/          # Real captured PNG fixtures across resolutions, DPIs, & occlusion cases
└── docs/                # Architecture, Roadmap/Backlog, and Reference notes
```

---

## 4. Screen-Capture Realism: What Works vs. What to Avoid

Classic MapleStory uses fixed bitmap/pixel fonts, deterministic UI windows, and static 32×32 icons. Instead of running heavy generic OCR every frame, MCM uses a **3-tier perception model**:

### Tier 1 — Always-On, Fixed-ROI Pixel/Glyph Reading (`<1 ms`, 1–2 FPS)
Runs continuously while grinding with near-zero CPU:
- **Bottom Status Row:** Single ROI crop reads `LV`, `HP [cur/max]`, `MP [cur/max]`, `EXP [cur (pct%)]` via pure-Rust bitmap glyph templates, cross-validated against the Classic Lv 1–100 EXP table.
- **Minimap Header:** Hash-gated (`dHash`) — `Windows.Media.Ocr` runs **only** when the minimap title pixels change, then fuzzy-matches against Classic's map list.
- **Top-Right Buff Bar (Future):** Exact 32×32 icon hash matching + expiration blink detection for RuneLite-style rebuff alerts.

### Tier 2 — Context-Triggered Window Snapshots (`0% CPU` While Grinding)
Detects static window headers/borders and activates companion overlays **only while that window is open**:
- **Inventory (`I`) → Mesos & ETC Grid:** Reads static meso box (auto-filtering NPC/trade/storage jumps) and matches 32×32 ETC icons + stack counts for run loot diffing & Future ETC Quest Lookahead.
- **Skill Window (`K`) → Skill Leveling Guide Overlay:** Reads level + remaining SP and highlights the next SP allocation for your selected build.
- **Ability Window (`S`) → Stat Build & Character Profile:** Snapshots STR/DEX/INT/LUK into local character profiles (auto-feeding Critical Recovery / Mastery economics + AP targets).
- **World Map (`W`) → Map Overlay (Maple Map Buddy style):** Shows monsters, NPCs, quest items, and level-appropriate training spots directly aligned with the World Map.
- **Item Hover Tooltip → Stat & Quest Badge Overlay:** Detects dark translucent tooltip boxes to compare rolled equip stats vs. Classic base average/max and show ETC quest requirements.

### Tier 3 — Explicit Non-Goals (Do Not Build)
- **No memory reading, packet inspection, or input automation** — 100% read-only screen capture.
- **No live OCR over floating drops, flying damage numbers, or scrolling chat** — too noisy and CPU-heavy over moving backgrounds.
- **No quick-slot bar scraping** — brittle across keybinds/UI sizes; HP/MP pool deltas replace it cleanly.
- **No bundled Tesseract binary** — OS-native OCR + pure-Rust glyph templates only.
- **No mandatory server or silent telemetry** — 100% local-first by default. Any feedback submission, crowd-sourced map benchmarks, or market price lookups are **strictly opt-in** (off by default).

---

## 5. Verification & Quality Gates

Every phase ships with automated CI checks (`.github/workflows/ci.yml`):
1. **CV & Viewport Matrix (`crates/core/tests/`):** External JSON glyph pack parity, 800×600 → 4K + 3440×1440 ultrawide pillarbox auto-calibration, DPI 100%–200%, windowed ↔ fullscreen recalibration, cursor-occluded digit rejection, Classic EXP table exact checks.
2. **Economics & Vitals (`crates/core/tests/`):** All Classic HP/MP potion sizes (`±3` slack), Orange Potion vs. Critical Recovery disambiguation, topped-off drinks, passive regen / town-pause immunity, MP-delta star/ammo burn + Mastery refund, meso `dHash` dedupe & trade/NPC spike filtering, Roman-numeral fuzzy map matching.
3. **Session, SQLite, CLI & UI (`crates/cli/tests/`, `apps/overlay/`):** Multi-level-up EXP preservation, 15s auto-pause/resume, map-transition modes, SQLite persistence & CSV export, CLI E2E (`replay --json`, `inspect`, `demo-session`), and Vitest UI tests.
4. **Performance Guardrails (`benches/pipeline_bench.rs`):** Criterion benchmarks enforcing `<250 µs` parse latency and `<1–2 ms` full capture+parse tick.
