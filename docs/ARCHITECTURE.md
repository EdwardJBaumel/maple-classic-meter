# Architecture & Error Code Reference — Maple Classic Meter (MCM)

> **Vision:** The fastest, lightest, 100% read-only **grinding telemetry & market companion** for MapleStory Classic World — combining live `EXP/hr` + class-passive Meso math, multi-account character auto-switching, a `Ctrl+Shift+C` Hover Tooltip Auto-Pricer, and an instant Pop-Browser (`MesoWatch` · `MeowDB` · `Cozy Market`) without ever touching game memory.

---

## 1. End-to-End System Architecture

```mermaid
flowchart TD
    subgraph Game["MapleStory Classic Client (Untouched Process)"]
        HUD["Bottom Status Bar: LV + IGN + HP + MP + EXP"]
        MM["Top-Left Minimap Title"]
        BUFF["Top-Right Buff & Potion Countdown Strip"]
        PARTY["Left 67x11 Party HP Frames"]
        TIP["On-Demand UI: Hover Item Tooltip / Quest Log (Q) / Inventory (I)"]
    end

    subgraph WinAdapter["crates/capture-win (OS Isolation Boundary)"]
        CAP["Read-Only GDI BitBlt + PrintWindow"]
        WOCR["Windows.Media.Ocr (0 MB Offline OS Engine)"]
    end

    subgraph Core["crates/core (100% OS-Agnostic Rust)"]
        SR["status_row.rs: Mask + EXP Validator + IGN Extractor"]
        SE["session.rs: 3-Frame IGN Gate, Anti-Spike, Auto-Pause"]
        EC["economics.rs: Potions, Crit/Nimble Rec, Claw Mastery, Cleric Heal"]
        GDB["gamedb.rs: Maps, BFS Routes, 36+ Quests, 46+ Safe-Sell ETCs"]
        PRC["pricer.rs: Tooltip Box Detector + Fuzzy Item Pricer"]
        DIAG["diagnostics.rs: MCM-* Error Catalog & Deduplicating Logger"]
        SQL["storage.rs: WAL SQLite Store"]
    end

    subgraph Persist["%APPDATA%/MapleClassicMeter/"]
        DB[("sessions.db: Runs, Char Slots, Watches, Keybinds")]
        LOG["mcm.log: Structured Rotating Diagnostic Log (512 KB cap)"]
    end

    subgraph Shell["apps/overlay (Tauri v2 Dual-Window Shell)"]
        HK["tauri-plugin-global-shortcut: Ctrl+Shift + L / M / C / P / R / V"]
        MAIN["Window 'main': HUD (Full / Card / Bar / Mini) + IPC Allowed"]
        POP["Window 'web-overlay': Pop-Browser (MesoWatch / MeowDB / Cozy) · Zero IPC"]
    end

    HUD --> CAP
    MM --> CAP
    BUFF --> CAP
    PARTY --> CAP
    TIP --> CAP
    CAP --> WOCR
    CAP --> SR
    WOCR --> SR
    WOCR --> PRC
    WOCR --> GDB
    SR --> SE
    EC --> SE
    SE --> SQL
    PRC --> POP
    DIAG --> LOG
    SQL <--> DB
    HK --> MAIN
    HK --> POP
    SE --> MAIN
    DIAG --> MAIN
```

---

## 2. How Hover-Tooltip Auto-Pricing (`Ctrl+Shift+C` -> MesoWatch) Works

Why do tools like **MesoWatch** (`maplestory.watch` / `meso.watch`) and **Cozy Market** (`cozy.markets`) identify items via hover tooltips instead of `32×32` inventory slot icons?
1. **Identical `32×32` Icons:** Every `60%` pink scroll (`Gloves for ATT 60%`, `Claw for ATT 60%`, `Overall DEX 60%`) shares the exact same `32×32` sprite, and a `+3` scrolled `Work Glove` has the exact same icon as a clean `0`-slot `Work Glove`.
2. **Deterministic Tooltip Box Signature:** Hovering an item in MapleStory renders a high-contrast dark-navy box (`luma 15..55`) framed by a crisp `1px` white inner border (`luma >= 200`). Cropping that box first eliminates 99% of background map/chat text before OCR runs.
3. **Fuzzy Canonicalization + Persistent Discord Session:** `pricer.rs` snaps noisy OCR (`"Scro11 for G1oves for ATT 60%"` or `"Work Gloves (+3)"`) to exact market names, parses rolled stats/slots, copies the canonical name to clipboard, and opens `"web-overlay"` directly to `MesoWatch` (where your Discord login stays signed in via WebView2's persistent profile).

```mermaid
sequenceDiagram
    participant User as Player in MapleStory
    participant HK as Global Shortcut (Ctrl+Shift+C)
    participant BG as Capture Worker (main.rs)
    participant PRC as mcm_core::pricer
    participant LOG as DiagnosticLogger (mcm.log)
    participant POP as Pop-Browser (web-overlay)

    User->>HK: Hover item in Inventory (I) + Press Ctrl+Shift+C
    HK->>BG: Set pending_pricer_scan = true
    BG->>BG: capture_full_frame()
    alt Game window missing or minimized
        BG->>LOG: Record MCM-CAP-104 (Error)
    else Frame captured
        BG->>PRC: detect_item_tooltip_roi(&full)
        PRC-->>BG: Tight Tooltip Rect (or full-frame fallback)
        BG->>BG: WinRT OCR read_title(crop)
        BG->>PRC: parse_item_tooltip_ocr(raw_text, completed_quests)
        alt No item title detected
            PRC-->>LOG: Record MCM-PRC-301 (Warn)
        else Matched Classic item (or unlisted MCM-PRC-302)
            PRC-->>BG: ParsedItemTooltip + PriceCheckLinks
            BG->>POP: Navigate & Show https://maplestory.watch/market?q=<Item>
        end
    end
```

---

## 3. Multi-Account Character Slot Isolation (`LV. XX <IGN>`)

```mermaid
stateDiagram-v2
    [*] --> DefaultSlot: Launch MCM (Loads last active slot)
    DefaultSlot --> Candidate_1: Status OCR reads new IGN (Frame 1)
    Candidate_1 --> DefaultSlot: OCR mismatch / noise (Reset)
    Candidate_1 --> Candidate_2: Same IGN (Frame 2)
    Candidate_2 --> ConfirmedSwitch: Same IGN (Frame 3)
    ConfirmedSwitch --> SavePrevAndSwap: Save current CharacterSlot + Archive active run
    SavePrevAndSwap --> ActiveAltSlot: Load Alt Class, Potions, Keybinds, Quests & Safe Sell
    ActiveAltSlot --> Candidate_1: Player logs onto another account/alt
```

---

## 4. Structured Error Code & Diagnostic Log Reference (`MCM-*`)

All events are deduplicated in memory (`DiagnosticLogger`, 250-entry ring buffer visible in `Grind & Econ -> Logs & Codes`) and appended to `%APPDATA%\MapleClassicMeter\mcm.log` (auto-rotated at `512 KB`).

| Code | Severity | Subsystem | Meaning | Built-In Remediation |
| :--- | :--- | :--- | :--- | :--- |
| `MCM-CAP-101` | `WARN` | `Capture` | `MapleStoryClass` window not attached | Launch MapleStory Classic World. |
| `MCM-CAP-102` | `WARN` | `Capture` | Game window minimized or `0×0` client area | Restore game to Windowed or Borderless Fullscreen. |
| `MCM-CAP-103` | `ERROR` | `Capture` | All-black frame (exclusive DirectX fullscreen) | Press `Alt+Enter` in MapleStory for Windowed/Borderless. |
| `MCM-CAP-104` | `ERROR` | `Capture` | Full-frame snapshot unavailable on scan | Ensure MapleStory is visible on screen and retry. |
| `MCM-OCR-201` | `ERROR` | `OCR` | `Windows.Media.Ocr` engine unavailable | Install English (`en-US`) OCR pack in Windows Settings. |
| `MCM-OCR-202` | `WARN` | `OCR` | Bottom status strip rejected (`Mismatch`) | Keep bottom `LV / HP / MP / EXP` gauges uncovered. |
| `MCM-OCR-203` | `INFO` | `OCR` | Single-frame EXP jump held (`> 25k` guard) | Automatic 2-frame anti-spike confirmation. |
| `MCM-OCR-204` | `WARN` | `OCR` | Minimap title unmatched in Classic catalog | Expand minimap (`M`) or set manual map in `Session`. |
| `MCM-OCR-205` | `WARN` | `OCR` | Quest (`Q`) / Key (`\`) / Meso (`I`) matched `0` | Open target in-game window clearly before scanning. |
| `MCM-PRC-301` | `WARN` | `AutoPricer` | No hovered item tooltip found (`Ctrl+Shift+C`) | Hover cursor over an item so its dark tooltip box shows. |
| `MCM-PRC-302` | `INFO` | `AutoPricer` | Unlisted item title extracted via raw OCR | Verify spelling in Auto-Pricer before checking MesoWatch. |
| `MCM-PRC-303` | `WARN` | `AutoPricer` | Market Watch scan found `0` watched items | Open FM shop with watched items or paste listing text. |
| `MCM-DB-401` | `ERROR` | `SQLite` | Disk `sessions.db` open failed (in-memory) | Check write permissions on `%APPDATA%\MapleClassicMeter`. |
| `MCM-DB-402` | `ERROR` | `SQLite` | SQLite write failed | Check disk space and file lock permissions. |
| `MCM-DB-403` | `INFO` | `SQLite` | Active character profile switched | Audit log confirming per-character slot swap. |
| `MCM-HK-501` | `WARN` | `Hotkeys` | `Ctrl+Shift` shortcut registration conflict | Close conflicting hotkey app or use HUD buttons. |
| `MCM-HK-502` | `ERROR` | `Hotkeys` | Click-through cursor state change failed | Press `Ctrl+Shift+L` again or click `Lock`. |
| `MCM-WEB-601` | `ERROR` | `PopBrowser` | Invalid URL passed to Pop-Browser | Enter a valid `https://` URL. |
| `MCM-WEB-602` | `ERROR` | `PopBrowser` | Secondary `WebviewWindow` failed to open | Ensure Microsoft Edge WebView2 Runtime is installed. |

---

## 5. Clean-Room & Safety Invariants (`SECURITY.md`)

1. **Zero Memory / Process Access:** `crates/capture-win` imports only `Win32_UI_WindowsAndMessaging`, `Win32_UI_HiDpi`, `Win32_Graphics_Gdi`, and `Media_Ocr` — never `OpenProcess`, `ReadProcessMemory`, `SendInput`, or `SetWindowsHookEx`.
2. **Strict Window IPC Isolation:** `apps/overlay/src-tauri/capabilities/default.json` grants Tauri IPC strictly to `"windows": ["main"]`. External sites opened inside `"web-overlay"` (`MesoWatch`, `MeowDB`, `Cozy Market`) have **zero access** to Tauri commands or local files.
3. **OS-Agnostic Core:** `crates/core` and `apps/overlay` compile and pass deterministic replay + Vitest gates on Linux and Windows CI runners alike.
