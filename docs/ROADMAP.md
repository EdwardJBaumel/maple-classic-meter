# Maple Classic Meter (MCM) — Product Roadmap & Ticket Backlog

> **PM Tracking Convention:** This file is the single source of truth for epics, user stories, acceptance criteria, and ticket status across `main` (stable grinding meter) and `feat/runelite-qol-prototype` (native MapleStory UI + RuneLite QoL plugin suite).
>
> **Safety Invariant (`SECURITY.md`):** Every ticket MUST preserve **100% read-only screen capture + bundled offline static data** (zero `OpenProcess` / `ReadProcessMemory`, zero packet hooks, zero simulated input, zero default network calls).

---

## Epic 1 — Rock-Solid Live Grinding & Classic Economics (`P0`)

### `MCM-101` · MeowDB Classic World Potion & Mana Cost Ledger
- **Status:** `IN PROGRESS` (`feat/runelite-qol-prototype`)
- **Story:** *As a Classic player, I want a dedicated Potions & Mana window defaulting to Meat (`+160 HP / 80m`) and Lemon (`+150 MP / 150m`) so I can see my exact Meso/HP, Meso/MP, HP cost/hr, and Mana cost/hr separately.*
- **Acceptance Criteria:**
  - [x] MeowDB Classic World potion catalog (`Apple`, `Egg`, `Red Potion`, `Meat`, `Orange Potion`, `White Potion`, `Unagi`, `Melting Cheese`, `Reindeer Milk`; `Lemon`, `Blue Potion`, `Pure Water`, `Sunrise Dew`, `Mana Elixir 50% MP`).
  - [ ] Dedicated `Potions & Mana` sub-window inside Economics with editable custom restore/price + separate `HP Cost` vs `Mana Cost` cells on the HUD ledger.

### `MCM-102` · Complete 1st–2nd Job Class Economy Math (MeowDB Verified)
- **Status:** `IN PROGRESS` (`feat/runelite-qol-prototype`)
- **Story:** *As a Warrior, Bowman, Magician, or Thief up to 2nd job, I want every skill that alters potion or ammo consumption factored into my net mesos/hr.*
- **Acceptance Criteria:**
  - [x] **Warrior (`Fighter / Page / Spearman`):** 1st-job `Improved HP Recovery` (`+20%` Lv 1 → `+50%` Lv 15 item HP recovery at unchanged Meso price) + `Improved MP Recovery` passive regen threshold.
  - [x] **Bowman (`Hunter / Crossbowman`):** `Soul Arrow` toggle (`0` physical arrow cost/cast while still counting casts).
  - [x] **Magician (`Cleric / F-P / I-L`):** `Improved MP Recovery`, `Magic Guard` simultaneous hit-drop guard, `MP Eater` (`0` = Off default, `0`-safe input), and `Cleric Heal` free HP classification.
  - [x] **Thief (`Assassin / Bandit`):** Assassin `Critical Recovery` (`20%` default crit, simultaneous `10% HP + 10% MP` free proc recognition, `30s` lockout) + Bandit `Nimble Recovery` (`10% HP + 10% MP` evade proc, `30s` CD) + collapsed `Other (Drain = 0)`.

### `MCM-103` · `MapleStoryClass` Window Lock, Party Frame Reader & Dev-Only Pills
- **Status:** `IN PROGRESS` (`feat/runelite-qol-prototype`)
- **Story:** *As a player, I want MCM to lock onto `MapleStoryClass` reliably, count my party (`1–6`) from the `67×11` HP-bar frames, and keep technical status pills/crops strictly inside `Dev` mode.*
- **Acceptance Criteria:**
  - [x] Clean-room `67×11` @ `17px` pitch `PartyTracker` (`1x`, `Default`, `2x Ideal`, dead/greyed support, 15s hold).
  - [ ] Prioritize Win32 class `MapleStoryClass` (largest client rect) without `OpenProcess`.
  - [ ] Hide status pills (`Win`, `HUD`, `Map`, `OCR`, `Party`, `Skills`, `Mesos`, `DB`) when `Dev` mode is OFF.

### `MCM-104` · Real-Pixel `1×` Glyph Bank Extraction from Live Screenshots
- **Status:** `BLOCKED ON LIVE PNG` (`Priority 1` once `Save Calibration Snapshot` is clicked in-game)
- **Story:** *As a player, I want `<200 µs` sub-millisecond pure-Rust glyph matching calibrated to real MapleStory Classic HUD pixels in addition to the WinRT HUD mask OCR.*
- **Acceptance Criteria:**
  - [ ] Capture `full_client.png`, `status_roi.png`, `minimap_roi.png` in `tests/frames/` from live gameplay.
  - [ ] Extract clean-room `1×` templates into `assets/classic_status_glyphs.json` and load by default in `StatusRowParser`.

---

## Epic 2 — Native MapleStory Classic UI & Ergonomics (`P0`)

### `MCM-201` · Classic "Item Tooltip" Pixel Chrome & Window Mode Ergonomics
- **Status:** `IN PROGRESS` (`feat/runelite-qol-prototype`)
- **Story:** *As a player, I want the overlay styled like an authentic Classic MapleStory tooltip (`1px` black outer border + `1px` crisp white inner rim on dark navy glass), with mode buttons ordered Biggest → Smallest (`Full → Card → Bar → Mini`), remembered window sizes, and working `Start/Pause/Resume` + `Reset` in every mode.*
- **Acceptance Criteria:**
  - [ ] Authentic Classic MapleStory Tooltip visual theme (toggleable with Minimal dark theme).
  - [ ] Mode buttons ordered `Full` → `Card` → `Bar` → `Mini` everywhere.
  - [ ] Persist active `hud_mode` and custom user-resized `(width, height)` per mode in SQLite `sessions.db`.
  - [ ] Working `Start / Pause / Resume` + `Reset` controls across `Full`, `Card`, `Bar`, and `Mini` (`Idle → Running` fix).

### `MCM-202` · RuneLite Edge Docking & Alt-Tab Auto-Hide
- **Status:** `IN PROGRESS` (`feat/runelite-qol-prototype`)
- **Story:** *As a windowed MapleStory player, I want an option to dock MCM flush against the outside right edge of my game window and auto-hide when I alt-tab to another app.*
- **Acceptance Criteria:**
  - [ ] Track `MapleStoryClass` screen bounds and snap overlay flush to the right edge when `Dock to MapleStory` is enabled.
  - [ ] Optional `Auto-Hide on Alt-Tab` when neither MapleStory nor MCM is the foreground window.

### `MCM-203` · Global In-Game Hotkeys & Click-Through Lock
- **Status:** `READY` (`P1`)
- **Story:** *As a player grinding on ropes/platforms, I want click-through mode + scoped hotkeys (active only when MapleStory/MCM is focused) for Pause, Reset, and Click-Through unlock.*
- **Acceptance Criteria:**
  - [ ] Scoped Win32 `RegisterHotKey` / Tauri shortcut handler for Pause/Resume, Reset, Cycle Mode, and Toggle Click-Through.

---

## Epic 3 — RuneLite × Maple Map Buddy QoL Plugin Suite (`P1`)

### `MCM-301` · RuneLite Plugin Switcher & Offline Static Classic GameDB
- **Status:** `IN PROGRESS` (`feat/runelite-qol-prototype`)
- **Story:** *As a player, I want a clean RuneLite-style plugin bar (`Grind` | `Map Buddy` | `Safe Sell` | `Timers & Hit%`) backed by an instant `0 ms` offline Classic World database.*
- **Acceptance Criteria:**
  - [ ] Bundled `crates/core/src/gamedb.rs` covering Classic World maps, portals, monsters (level, HP, EXP, avoidability, elemental/undead tags, drops), NPCs, and quests.
  - [ ] Top plugin switcher in Expanded/Docked mode without cluttering `Card` / `Bar` / `Mini` HUDs.

### `MCM-302` · `Map Buddy` (`Search` | `Quests` | `For You` + BFS Portal Pathfinder + `W` Trigger)
- **Status:** `IN PROGRESS` (`feat/runelite-qol-prototype`)
- **Story:** *As a player pressing `W` (World Map) or planning where to grind, I want instant monster/NPC/drop search, personalized `"For You"` training spots for my live Level + Class, and a step-by-step portal path from my current map.*
- **Acceptance Criteria:**
  - [ ] `Search` tab: fuzzy search across monsters, maps, NPCs, and drops.
  - [ ] `For You` tab: ranks maps dynamically using live `level`, `class_name` (Undead for Clerics, elemental weakness for Wizards, melee/ranged layout), and 100% hit accuracy check.
  - [ ] BFS shortest portal route from `snap.map_name` → target map.
  - [ ] Auto-detect in-game `"WORLD MAP"` (`W`) to badge/open `Map Buddy` when enabled.

### `MCM-303` · `"Safe to Sell?"` Future Quest ETC Lookahead Advisor
- **Status:** `IN PROGRESS` (`feat/runelite-qol-prototype`)
- **Story:** *As a player with a full ETC inventory, I want to know which ETC items are needed for future quests vs. permanently safe to NPC/sell.*
- **Acceptance Criteria:**
  - [ ] Catalog of Classic World quest ETC items with per-quest quantities and min levels.
  - [ ] Persisted completed-quest checkboxes in SQLite that dynamically recalculate `KEEP N` vs `SAFE TO SELL (0 Future Quests)`.

### `MCM-304` · RuneLite Infobox Cooldown/Buff Timers & 100% Hit Accuracy Calculator
- **Status:** `IN PROGRESS` (`feat/runelite-qol-prototype`)
- **Story:** *As a player, I want visual countdown timers for 30s skill/potion lockouts (`Critical Recovery`, `Nimble Recovery`, `Mana Elixir`) and class buffs (`Haste`, `Booster`, `Soul Arrow`, `Magic Guard`, `Bless`, `Rage`, `Meditation`), plus an instant 100% hit-rate accuracy check.*
- **Acceptance Criteria:**
  - [ ] Auto-trigger `30s` lockout countdowns when MCM detects dual `10% HP+MP` recovery or `Mana Elixir` use, plus 1-click class buff timers flashing amber under `10s`.
  - [ ] Classic physical Accuracy calculator (`player_level`, `player_accuracy` vs `mob_level`, `mob_avoid`) displaying exact hit `%` and accuracy needed for `100%` hit.

---

## Epic 4 — Phase 2–4 Future Backlog (`P2`–`P3`)

- **`MCM-401` (`P2`) · Top-Right `32×32` Buff Icon Watcher:** Automatic `dHash` + alpha-flash expiration detection on the top-right buff bar once real buff icon crops are captured.
- **`MCM-402` (`P2`) · Snapshot Inventory ETC Slot Grid Differ (`I`):** Calibrate `crates/core/src/inventory.rs` `32×32` grid coordinates to live screenshots for automatic loot counting.
- **`MCM-403` (`P2`) · Context Skill (`K`) & AP (`S`) Build Overlay:** Auto-surface next SP/AP target beside open `SKILL` / `ABILITY` windows.
- **`MCM-404` (`P3`) · Hover Item Tooltip Stat Roll Grader:** OCR item hover tooltips and grade rolled stats against MeowDB base averages.
- **`MCM-405` (`P3`) · Opt-In Market Aggregator & Alerts (Cozy / MetaCW):** Strictly opt-in (`off` by default) FM price checker and corner alert toasts.
- **`MCM-406` (`P3`) · Cross-Platform macOS Capture Adapter (`crates/capture-mac`):** `ScreenCaptureKit` + Apple `Vision` OCR implementation of `FrameSource` + `MapOcrProvider`.
