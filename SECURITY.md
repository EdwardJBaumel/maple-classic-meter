# Security & Safety Verification Guide

Maple Classic Meter is **100% read-only screen capture** and **100% local-first**. You can audit every safety guarantee in under 60 seconds:

## 1. Zero Background HTTP Clients or Telemetry Servers
Check [`Cargo.toml`](Cargo.toml) and [`apps/overlay/src-tauri/Cargo.toml`](apps/overlay/src-tauri/Cargo.toml):
- There are **no Rust HTTP clients** (`reqwest`, `hyper`, `ureq`), no WebSockets, no telemetry SDKs, and no update/analytics servers.
- All session history, character profiles, and market watchlists stay in your local SQLite file (`%APPDATA%\MapleClassicMeter\sessions.db`).
- The optional **MeowDB & Market Overlay** (`Ctrl+Shift+M`) opens an isolated WebView2 browser window only when explicitly triggered by the user, with Tauri IPC capabilities restricted strictly to the `"main"` HUD window.

## 2. Zero Memory Reading or Input Injection
Check [`crates/capture-win/Cargo.toml`](crates/capture-win/Cargo.toml) and [`crates/capture-win/src/lib.rs`](crates/capture-win/src/lib.rs):
- Only four read-only Windows API feature groups are imported:
  - `Win32_UI_WindowsAndMessaging` — locate the visible `"MapleStory"` window rectangle (`EnumWindows`, `GetClientRect`, `GetWindowTextW`).
  - `Win32_UI_HiDpi` — read monitor DPI scaling (`GetDpiForWindow`, `SetProcessDpiAwarenessContext`) so crops stay accurate at 100%–200% Windows scaling.
  - `Win32_Graphics_Gdi` — read pixels from the status strip / minimap ROI (`BitBlt`, `GetDIBits`, `GetMonitorInfoW`).
  - `Media_Ocr` — run Windows' built-in offline OCR on the minimap title when the map changes.
- Optional overlay hotkeys (`Ctrl+Shift+L/M/P/R/V`) use standard OS shortcut registration via `tauri-plugin-global-shortcut` (toggleable off anytime) — never low-level keyboard hooks.
- **Not imported or called anywhere:** `OpenProcess`, `ReadProcessMemory`, `WriteProcessMemory`, `SendInput`, `keybd_event`, `mouse_event`, `SetWindowsHookEx`.

## 3. Verifiable GitHub-Built Releases (Supply-Chain Trust)
Official Windows binaries are **never built on a personal PC**. Every release is compiled directly from public source by [`.github/workflows/release.yml`](.github/workflows/release.yml) with:
- Public `SHA256SUMS.txt` checksums
- GitHub Build Provenance Attestations verifiable via:

```powershell
gh attestation verify MapleClassicMeter_<version>_x64-setup.exe --repo <owner>/maple-classic-meter
```

## Disclaimer
Maple Classic Meter is an independent open-source project not affiliated with Nexon. Like any third-party screen overlay, use at your own discretion.
