# Maple Classic Meter (MCM) — Product Roadmap & Ticket Backlog

> **PM Tracking Convention:** This file is the single source of truth for epics, user stories, acceptance criteria, and ticket status across `main` (stable grinding meter) and `feat/runelite-qol-prototype` (native MapleStory UI + RuneLite QoL plugin suite).
>
> **Safety Invariant (`SECURITY.md`):** Every ticket MUST preserve **100% read-only screen capture + bundled offline static data** (zero `OpenProcess` / `ReadProcessMemory`, zero packet hooks, zero simulated input, zero default network calls).

---

## Epic 1 — Rock-Solid Live Grinding & Classic Economics (`P0`)

### `MCM-101` · MeowDB Classic World Potion & Mana Cost Ledger
- **Status:** `DONE` (`feat/runelite-qol-prototype`)
- **Story:** *As a Classic player, I want a dedicated Potions & Mana window defaulting to Meat (`+160 HP / 80m`) and Lemon (`+150 MP / 150m`) so I can see my exact Meso/HP, Meso/MP, HP cost/hr, and Mana cost/hr separately.*
- **Acceptance Criteria:**
  - [x] MeowDB Classic World potion catalog (`Apple`, `Egg`, `Red Potion`, `Meat`, `Orange Potion`, `White Potion`, `Unagi`, `Melting Cheese`, `Reindeer Milk`; `Lemon`, `Blue Potion`, `Pure Water`, `Sunrise Dew`, `Mana Elixir 50% MP`).
  - [x] Dedicated `Potions & Mana` sub-window inside Economics with editable custom restore/price + separate `HP Cost` vs `Mana Cost` cells on the HUD ledger.

### `MCM-102` · Complete 1st–2nd Job Recovery & Passive Economy Math (MeowDB Verified)
- **Status:** `DONE` (`feat/runelite-qol-prototype`)
- **Story:** *As a Warrior, Bowman, Magician, or Thief up to 2nd job, I want Class Skills focused strictly on recovery passives and optional physical ammo (since attack MP burn is already captured implicitly by MP potions), plus hit-count vs HP-lost telemetry to min-max spots.*
- **Acceptance Criteria:**
  - [x] Remove redundant `Primary Attack Skill` / `MP per Cast` clutter.
  - [x] **Warrior (`Fighter / Page / Spearman`):** 1st-job `Improved HP Recovery` (`+20%` Lv 1 → `+50%` Lv 15 item HP recovery at unchanged Meso price).
  - [x] **Bowman (`Hunter / Crossbowman`):** `Soul Arrow` toggle (`0` physical arrow cost while active).
  - [x] **Magician (`Cleric` vs `Wizard F-P / I-L`):** `Improved MP Recovery` (`+10%` Lv 1 → `+25%` Lv 15 item MP recovery + `1% Max MP` / 10s natural regen), `Magic Guard`, `MP Eater` (`0` = Off), and **`Cleric Heal` strictly gated to `Cleric` only** (hidden/disabled on Wizards).
  - [x] **Thief (`Assassin` vs `Bandit` strictly separated):** Assassin `Critical Recovery` (`20%` default crit, `10% HP + 10% MP`, `30s` CD) + MeowDB **Claw Mastery** (`5%` Lv 1 → **`25%` Max Lv 20** star retrieve refund) + optional **Basic Attack (`1 star, 0 MP`)** throws/min + Throwing Star Recharge (`Subi 0.6m`, `Kumbi 1.2m`, `Tobi 1.4m`, `Ilbi 1.8m`, `Custom 33m`); Bandit `Nimble / Agile Recovery` (`10% HP + 10% MP` evade proc, `30s` CD) with zero star clutter.
  - [x] **Hit Counter & HP-Lost Min-Max Telemetry:** Track `hits_taken`, `hits_per_min`, `total_hp_lost`, and `avg_damage_per_hit` on `Card`, `Bar`, and `Full`.

### `MCM-103` · `MapleStoryClass` Window Lock, Party Frame Reader & Dev-Only Pills
- **Status:** `DONE` (`feat/runelite-qol-prototype`)
- **Story:** *As a player, I want MCM to lock onto `MapleStoryClass` reliably, count my party (`1–6`) from the `67×11` HP-bar frames, and keep technical status pills/crops strictly inside `Dev` mode.*
- **Acceptance Criteria:**
  - [x] Clean-room `67×11` @ `17px` pitch `PartyTracker` (`1x`, `Default`, `2x Ideal`, dead/greyed support, 15s hold).
  - [x] Prioritize Win32 class `MapleStoryClass` (largest client rect) without `OpenProcess`.
  - [x] Hide status pills (`Win`, `HUD`, `Map`, `OCR`, `Party`, `Skills`, `Mesos`, `DB`) when `Dev` mode is OFF.

### `MCM-104` · Real-Pixel `1×` Glyph Bank Extraction from Live Screenshots
- **Status:** `BLOCKED ON LIVE PNG` (`Priority 1` once `Save Calibration Snapshot` is clicked in-game)
- **Story:** *As a player, I want `<200 µs` sub-millisecond pure-Rust glyph matching calibrated to real MapleStory Classic HUD pixels in addition to the WinRT HUD mask OCR.*
- **Acceptance Criteria:**
  - [ ] Capture `full_client.png`, `status_roi.png`, `minimap_roi.png` in `tests/frames/` from live gameplay.
  - [ ] Extract clean-room `1×` templates into `assets/classic_status_glyphs.json` and load by default in `StatusRowParser`.

---

## Epic 2 — Native MapleStory Classic UI & Ergonomics (`P0`)

### `MCM-201` · Classic "Item Tooltip" Pixel Chrome & Window Mode Ergonomics
- **Status:** `DONE` (`feat/runelite-qol-prototype`)
- **Story:** *As a player, I want the overlay styled like an authentic Classic MapleStory tooltip (`1px` black outer border + `1px` crisp white inner rim on dark navy glass), with mode buttons ordered Biggest → Smallest (`Full → Card → Bar → Mini`), remembered window sizes, and working `Start/Pause/Resume` + `Reset` in every mode.*
- **Acceptance Criteria:**
  - [x] Authentic Classic MapleStory Tooltip visual theme (toggleable with Minimal dark theme).
  - [x] Mode buttons ordered `Full` → `Card` → `Bar` → `Mini` everywhere.
  - [x] Persist active `hud_mode` and custom user-resized `(width, height)` per mode in SQLite `sessions.db`.
  - [x] Working `Start / Pause / Resume` + `Reset` controls across `Full`, `Card`, `Bar`, and `Mini` (`Idle → Running` fix).

### `MCM-202` · RuneLite Edge Docking & Alt-Tab Auto-Hide
- **Status:** `DONE` (`feat/runelite-qol-prototype`)
- **Story:** *As a windowed MapleStory player, I want an option to dock MCM flush against the outside right edge of my game window and auto-hide when I alt-tab to another app.*
- **Acceptance Criteria:**
  - [x] Track `MapleStoryClass` screen bounds and snap overlay flush to the right edge when `Dock to MapleStory` is enabled.
  - [x] Optional `Auto-Hide on Alt-Tab` when neither MapleStory nor MCM is the foreground window.

### `MCM-203` · Global In-Game Hotkeys & True Click-Through Overlay Lock
- **Status:** `DONE` (`feat/runelite-qol-prototype`)
- **Story:** *As a player grinding on ropes/platforms, I want true click-through mode (`set_ignore_cursor_events`) + MapleStory-safe `Ctrl+Shift` global hotkeys (never colliding with `Alt` Jump) for Lock/Unlock, MeowDB Overlay, Pause, Reset, and View cycling.*
- **Acceptance Criteria:**
  - [x] OS-sanctioned `tauri-plugin-global-shortcut` (`Ctrl+Shift+L` Click-Through Lock, `Ctrl+Shift+M` MeowDB/Market Overlay, `Ctrl+Shift+P` Pause/Resume, `Ctrl+Shift+R` Save & Reset, `Ctrl+Shift+V` Cycle `Full → Card → Bar → Mini`), toggleable on/off anytime.
  - [x] Live `🔒 Click-Through Active — Press Ctrl+Shift+L to Unlock` status banner across all HUD modes.

### `MCM-204` · Automatic Character Name OCR (`LV. XX <IGN>`) & Multi-Account SQLite Slots
- **Status:** `DONE` (`feat/runelite-qol-prototype`)
- **Story:** *As a player with multiple accounts and alts, I want MCM to read `<CharacterName>` from the bottom status bar (`3`-frame confirmation gate) and automatically swap each character's Class, Potions, Skills, Keybind Profile, Completed Quests, and Safe Sell ETCs.*
- **Acceptance Criteria:**
  - [x] Zero-extra-capture `extract_character_name_from_status_ocr` + 3-frame confirmation gate in `SessionEngine` + manual `👤 <Character>` header switcher.
  - [x] Per-character `CharacterSlot` persistence in SQLite `sessions.db` (strictly local; character names never enter telemetry).

---

## Epic 3 — RuneLite × Maple Map Buddy QoL Plugin Suite (`P1`)

### `MCM-301` · RuneLite Plugin Switcher & Offline Static Classic GameDB
- **Status:** `DONE` (`feat/runelite-qol-prototype`)
- **Story:** *As a player, I want a clean 3-tab RuneLite-style plugin bar (`Grind & Econ` | `Map Buddy` | `Timers & Hit%`) backed by an instant `0 ms` offline Classic World database.*
- **Acceptance Criteria:**
  - [x] Bundled `crates/core/src/gamedb.rs` covering Classic World maps, portals, monsters (level, HP, EXP, avoidability, elemental/undead tags, drops), NPCs, 36+ Classic quests, and 46+ quest ETC items.
  - [x] Top plugin switcher (`Grind & Econ` | `Map Buddy` | `Timers & Hit%`) with **numbered `<ol>` step-by-step Quick Guides** across all 3 plugins.

### `MCM-302` & `MCM-303` · Unified `Map Buddy` (`For You` | `Search` | `Quests & OCR` | `Safe Sell`)
- **Status:** `DONE` (`feat/runelite-qol-prototype`)
- **Story:** *As a player planning where to grind, syncing my Quest Log (`Q`), or cleaning my ETC inventory, I want `Map Buddy` and `Safe Sell` combined into one unified companion with a step-by-step Quest OCR tutorial so scanning my `Completed` and `In Progress` tabs automatically updates `SAFE TO SELL` vs `KEEP N`.*
- **Acceptance Criteria:**
  - [x] Unified sub-tabs inside `Map Buddy`: `For You (LV)`, `Search`, `Quests (Done/Total)`, and `Safe Sell (Safe/Total)` sharing one instant search bar.
  - [x] Expanded Classic World quest & ETC catalog across Maple Island, Lith Harbor, Henesys, Ellinia, Perion, Kerning City, Sleepywood, Florina Beach, Orbis, and El Nath.
  - [x] Built-in 3-step **Quest OCR Sync Tutorial** explaining how to press `Q`, scan scrollable pages on the `Completed` tab (`✓ Scan Completed Tab (Q)`), and scan active quests on `In Progress` / `Available` (`★ Scan Active / Available (Q)`).
  - [x] Sibling-safe `match_quests_from_ocr` + `apply_quest_ocr_scan` persisting `completed_quest_ids` and `in_progress_quest_ids` to SQLite `sessions.db` and dynamically recalculating `SAFE TO SELL` vs `KEEP N`.
  - [x] Explicit `Auto W: ON / OFF` toggle button (defaults `OFF`).

### `MCM-304` · RuneLite Infobox Cooldown/Buff Timers & 100% Hit Accuracy Calculator
- **Status:** `DONE` (`feat/runelite-qol-prototype`)
- **Story:** *As a player, I want visual countdown timers for 30s skill/potion lockouts (`Critical Recovery`, `Nimble Recovery`, `Mana Elixir`) and class buffs (`Haste`, `Booster`, `Soul Arrow`, `Magic Guard`, `Bless`, `Rage`, `Meditation`), plus an instant 100% hit-rate accuracy check.*
- **Acceptance Criteria:**
  - [x] Auto-trigger `30s` lockout countdowns when MCM detects dual `10% HP+MP` recovery or `Mana Elixir` use, plus 1-click class buff timers flashing amber under `10s`.
  - [x] Classic physical Accuracy calculator (`player_level`, `player_accuracy` vs `mob_level`, `mob_avoid`) displaying exact hit `%` and accuracy needed for `100%` hit.

---

## Epic 4 — Customizable Keybind Profiles & Key Settings Screen Reader (`P0`)

### `MCM-501` · Named SQLite Keybind Profiles & Click-to-Bind UI
- **Status:** `DONE` (`feat/runelite-qol-prototype`)
- **Story:** *As a MapleStory player who rebinds Inventory, World Map, Potions, and Buffs away from defaults, I want named character keybind profiles saved in SQLite (`keybind_profiles`) so every MCM prompt, potion card, and RuneLite Buff Infobox displays my real bound keys without installing an OS keylogger.*
- **Acceptance Criteria:**
  - [x] Dedicated `keybind_profiles` SQLite table (`SessionStore::list_keybind_profiles`, `upsert_keybind_profile`, `set_active_keybind_profile`, `delete_keybind_profile`).
  - [x] Scoped in-overlay click-to-bind (`Press...`) across UI Windows, Combat & Potions, and Class Buffs.
  - [x] Dynamic keycap badges across `Potions & Mana`, `Timers & Hit%`, and `Scan Inventory Mesos`.

### `MCM-502` · Read-Only In-Game `Key Config (\)` & `QuickSlot` OCR Reader
- **Status:** `DONE` (`feat/runelite-qol-prototype`, refine slot grid calibration with live screenshot)
- **Story:** *As a player opening MapleStory's Key Config (`Key Setting`) window, I want a 1-click `"Scan In-Game Key Config"` button that reads my bound keys from screen pixels and merges them into my SQLite profile.*
- **Acceptance Criteria:**
  - [x] `crates/core/src/keybinds.rs` (`parse_key_settings_ocr`) + Tauri `scan_key_config_cmd` full-frame WinRT OCR pipeline.
  - [ ] Pixel-coordinate slot-icon template matcher on `Key Config` once a live `Key Config` PNG is captured (`MCM-104` follow-on).

---

## Epic 5 — Privacy-First Granular Opt-In Player Data Collection (`P1`)

### `MCM-601` · Per-Category Opt-In Consent & Scrubbed SQLite Outbox
- **Status:** `DONE` (`feat/runelite-qol-prototype`)
- **Story:** *As a player, I want independent opt-in switches for different pieces of data (EXP/hr benchmarks, Meso/Potion economy, Drops/ETCs, Build/Keybind meta, Parser diagnostics) — all OFF by default — with a live JSON preview of exactly what would be shared.*
- **Acceptance Criteria:**
  - [x] `TelemetryConsent` (`all false` by default) + 1-click rotatable pseudonymous `anonymous_client_id`.
  - [x] `build_opt_in_payload` strictly omits any unchecked category (`skip_serializing_if = "Option::is_none"`) and never touches character names, window titles, or screenshots.
  - [x] `telemetry_outbox` SQLite staging table + live JSON payload preview & `Clear Queue` inside `Data Opt-In`.

### `MCM-602` · Community Benchmark Sync Worker & Crowd-Sourced `"For You"` Rates
- **Status:** `READY` (`P2` — once community ingest endpoint is deployed)
- **Story:** *As an opted-in player, I want MCM to batch-upload my queued `telemetry_outbox` rows to the community API and surface crowd-sourced Classic World EXP/hr & Net Meso/hr percentiles inside `Map Buddy`.*

---

## Epic 6 — Phase 2–4 Future Backlog (`P2`–`P3`)

- **`MCM-401` (`DONE` countdown OCR / `P2` icon `dHash`) · Top-Right Buff & Potion Countdown Watcher:** Tiny `340×52` top-right ROI countdown digit OCR + pulsing `<= 10s` `⚠ Buff / Potion Expiring` alert shipped; future `P2` optional `dHash` icon naming once real buff icon crops are captured.
- **`MCM-402` (`P2`) · Snapshot Inventory ETC Slot Grid Differ (`I`):** Calibrate `crates/core/src/inventory.rs` `32×32` grid coordinates to live screenshots for automatic loot counting.
- **`MCM-403` (`P2`) · Context Skill (`K`) & AP (`S`) Build Overlay:** Auto-surface next SP/AP target beside open `SKILL` / `ABILITY` windows.
- **`MCM-404` (`DONE` Hover Auto-Pricer / `P2` Base-Roll Grader) · Hover Item Tooltip Auto-Pricer (`Ctrl+Shift+C` -> MesoWatch):** Clean-room tooltip box detector (`detect_item_tooltip_roi`) + fuzzy 110+ Classic item/scroll/equip/ETC canonicalizer (`parse_item_tooltip_ocr`) that copies item name and jumps straight to `MesoWatch` (`maplestory.watch`), `Meso.watch`, `Cozy Market`, or `MeowDB` inside the Pop-Browser; future `P2` adds clean stat-roll grading.
- **`MCM-405` (`DONE` Pop-Browser & watchlist / `P3` live community feed) · Multi-Site Pop-Browser (`Ctrl+Shift+M`) & Persistent Market Watch:** Secondary always-on-top `WebviewWindow` (`MesoWatch`, `Meso.watch`, `MeowDB`, `Cozy Market`, + custom pinned URLs, persistent Discord/WebView2 login) + SQLite `MarketWatchItem` alerts + structured `MCM-*` error codes & rotating `mcm.log`.
- **`MCM-406` (`P3`) · Cross-Platform macOS Capture Adapter (`crates/capture-mac`):** `ScreenCaptureKit` + Apple `Vision` OCR implementation of `FrameSource` + `MapOcrProvider`.
