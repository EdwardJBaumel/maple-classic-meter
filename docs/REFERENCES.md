# References & Competitive Analysis

A living note of existing MapleStory Classic tools and inspirations — what works well, what we want to incorporate, and what pitfalls to avoid.

---

## 1. [`beanguri/Maple-Classic-Exp-Overlay`](https://github.com/beanguri/Maple-Classic-Exp-Overlay)
- **Role:** Primary inspiration for screen-only EXP/meso tracking in MapleStory Classic.
- **What it proved:** Read-only screen capture works reliably for Classic HUD tracking without touching game memory.
- **What we're improving in MCM:**
  - Replace ~78.7 MB Python/PyInstaller/Tesseract bundle with ~6–10 MB Rust + Tauri v2 + OS-native `Windows.Media.Ocr`.
  - Replace brittle quick-slot scraping with HP/MP pool delta classification + MP-driven star/ammo burn estimation.
  - Eliminate dual-reader ("shadow mode") overhead and mandatory external telemetry.

---

## 2. [`GitFist/Maple-Map-Buddy`](https://github.com/GitFist/Maple-Map-Buddy)
- **Role:** UX reference for context-triggered World Map overlays.
- **Note:** Closed-source prebuilt binaries (Windows ZIP + experimental macOS Screen Recording beta) — feature/UX inspiration only, not a code dependency.
- **Key UX ideas to adopt (Backlog — Phase 5):**
  - Auto-show overlay when the in-game World Map opens; auto-hide when closed or game loses focus.
  - Instant search for **monsters, NPCs, quest items, and training spots** pinned directly on the world map.
  - Combine with MCM's detected character level & Future ETC Quest Tracker so pins highlight maps that serve both grinding and upcoming quests.

---

## 3. [MeowDB / NiaDB (`meowdb.com/msclassic`)](https://meowdb.com/msclassic/)
- **Role:** Domain data & toolkit reference for MapleStory Classic.
- **Features worth unifying into an in-game overlay:**
  - Comprehensive structured data: items, base equip stat rolls, monsters, maps, skills, classes, formulas, quests, NPC shops, and leveling/training guides.
  - Character stat/gear planner & damage formulas.
- **Architectural note:** MCM should ship/cache a clean, versioned **local static Game DB** (JSON/SQLite) rather than scraping live websites during gameplay — keeping lookups instant (`0 ms`), offline-capable, and respectful of community sites.

---

## 4. RuneLite (Old School RuneScape)
- **Role:** North-star product & architecture model.
- **Core lessons to bring to MapleStory Classic:**
  - **Modular plugin architecture:** One rock-solid core runtime + independent toggleable plugins (Grind Meter, Skill Guide, Item Stat Overlay, Future ETC Tracker, Map Buddy, Buff Alerts).
  - **Zero-friction defaults:** Useful within 10 seconds of launching; advanced config tucked cleanly into a sidebar.
  - **Trust & transparency:** Open-source, local-first, reproducible CI builds with SHA-256 checksums and build attestations, strict read-only screen capture (no memory reading or automation).
