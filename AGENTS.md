# Maple Classic Meter (MCM) — Agent Rules

## Post-Build Windows Release Workflow (Download & Launch Every Time)
Whenever a `Release Windows` (`release.yml`) GitHub Actions build completes:
1. **Stop stale instances:** Run `Get-Process -Name "MapleClassicMeter" -ErrorAction SilentlyContinue | Stop-Process -Force` so `%LOCALAPPDATA%\app.mapleclassicmeter.overlay\EBWebView` is unlocked.
2. **Download & verify:** Clear `c:\Projects\MCM\dist-release\` and run `gh run download <run_id> -R EdwardJBaumel/maple-classic-meter -n maple-classic-meter-windows -D c:\Projects\MCM\dist-release`, then verify `MapleClassicMeter.exe` against `SHA256SUMS.txt`.
3. **Desktop-aware launch:** Check the current Win32 thread desktop (`GetThreadDesktop` + `GetUserObjectInformationW(..., UOI_NAME)`):
   - If the desktop is `'Default'` (interactive user desktop), automatically launch `c:\Projects\MCM\dist-release\MapleClassicMeter.exe`.
   - If the desktop starts with `'exebox-'` (isolated hidden sandbox desktop), do **NOT** spawn `MapleClassicMeter.exe` from `run_command` (it would run invisibly on `exebox-*` and lock WebView2's `EBWebView` directory, blocking the user's launch). Leave `EBWebView` unlocked and link `[MapleClassicMeter.exe](file:///c:/Projects/MCM/dist-release/MapleClassicMeter.exe)`.

## Clean-Room & Safety Guardrails
- Keep `crates/core` and `apps/overlay` 100% OS-agnostic (isolate Win32/WinRT code in `crates/capture-win`).
- Never copy code or asset files from reference repositories; extract glyph/UI calibration strictly from user screenshots.
- Maintain 100% read-only screen capture (`OpenProcess`, `ReadProcessMemory`, and input injection APIs must never be imported per `SECURITY.md`).
