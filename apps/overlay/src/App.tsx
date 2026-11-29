import { useEffect, useRef, useState } from "react";
import { Sparkline } from "./components/Sparkline";
import { isTauriRuntime, overlayApi } from "./lib/bridge";
import {
  inspectPngFileWithWasm,
  loadBrowserHistory,
  loadWasmModule,
  runWasmReplaySelfTest,
  startBrowserScreenCapture,
  type PngInspectResult,
  type ReplaySelfTestReport,
  type ScreenCaptureController,
} from "./lib/webCapture";
import type {
  AmmoConfigInput,
  CompletedRun,
  CritRecoveryInput,
  HudMode,
  SessionSettingsInput,
  SessionSnapshot,
  SkillBenefitsInput,
  VitalsEvent,
} from "./types";

type DrawerTab = "log" | "economics" | "inspector" | "session";
type ClassBranch = "warrior" | "bowman" | "mage" | "thief";

const BRANCH_SUBCLASSES: Record<ClassBranch, string[]> = {
  warrior: ["Fighter / Crusader", "Page / White Knight", "Spearman / Dragon Knight"],
  bowman: ["Hunter / Ranger", "Crossbowman / Sniper"],
  mage: ["Cleric / Priest", "Wizard (I/L)", "Wizard (F/P)"],
  thief: ["Night Walker", "Assassin", "Bandit"],
};

function branchForClass(className: string): ClassBranch {
  const c = className.toLowerCase();
  if (c.includes("fighter") || c.includes("page") || c.includes("spearman") || c.includes("warrior")) {
    return "warrior";
  }
  if (c.includes("hunter") || c.includes("crossbow") || c.includes("bow") || c.includes("sniper") || c.includes("ranger")) {
    return "bowman";
  }
  if (c.includes("cleric") || c.includes("priest") || c.includes("wizard") || c.includes("mage")) {
    return "mage";
  }
  return "thief";
}

function numOrZero(raw: string): number {
  if (raw.trim() === "") return 0;
  const n = Number(raw);
  return Number.isFinite(n) ? Math.max(0, n) : 0;
}

const CLASSIC_CLASSES = [
  "Night Walker",
  "Assassin",
  "Bandit",
  "Cleric / Priest",
  "Wizard (I/L)",
  "Wizard (F/P)",
  "Hunter / Ranger",
  "Crossbowman / Sniper",
  "Fighter / Crusader",
  "Page / White Knight",
  "Spearman / Dragon Knight",
  "Beginner",
];

function fmtRate(n: number): string {
  const abs = Math.abs(n);
  const sign = n < 0 ? "-" : "";
  if (abs >= 1_000_000) return `${sign}${(abs / 1_000_000).toFixed(2)}M`;
  if (abs >= 1_000) return `${sign}${(abs / 1_000).toFixed(1)}k`;
  return `${sign}${Math.round(abs)}`;
}

function fmtSignedRate(n: number): string {
  return n > 0 ? `+${fmtRate(n)}` : fmtRate(n);
}

function fmtDuration(secs: number | null): string {
  if (secs === null || !Number.isFinite(secs)) return "--";
  const h = Math.floor(secs / 3600);
  const m = Math.floor((secs % 3600) / 60);
  const s = secs % 60;
  if (h > 0) return `${h}h ${m}m`;
  if (m > 0) return `${m}m ${s}s`;
  return `${s}s`;
}

function describeEvent(ev: VitalsEvent): { label: string; cost: string } {
  if ("HpPotion" in ev) {
    return {
      label: `${ev.HpPotion.matched_name} (+${ev.HpPotion.delta} HP)`,
      cost: `-${ev.HpPotion.cost_mesos}m`,
    };
  }
  if ("MpPotion" in ev) {
    return {
      label: `${ev.MpPotion.matched_name} (+${ev.MpPotion.delta} MP)`,
      cost: `-${ev.MpPotion.cost_mesos}m`,
    };
  }
  if ("SkillHeal" in ev) {
    return {
      label: `Skill Heal (+${ev.SkillHeal.delta} HP, ${ev.SkillHeal.pct_of_max.toFixed(1)}%)`,
      cost: "0m",
    };
  }
  if ("AmmoCast" in ev) {
    return {
      label: `Ammo x${ev.AmmoCast.casts} (-${ev.AmmoCast.mp_spent} MP)`,
      cost: `-${ev.AmmoCast.cost_mesos}m`,
    };
  }
  return { label: "Passive Regen", cost: "0m" };
}

export function App() {
  const [mode, setMode] = useState<HudMode>("expanded");
  const [devMode, setDevMode] = useState<boolean>(false);
  const [tab, setTab] = useState<DrawerTab>("log");
  const [snap, setSnap] = useState<SessionSnapshot | null>(null);
  const [history, setHistory] = useState<CompletedRun[]>([]);
  const [csvStatus, setCsvStatus] = useState<string>("");
  const [wasmReady, setWasmReady] = useState<boolean>(false);
  const [capturingScreen, setCapturingScreen] = useState<boolean>(false);
  const [captureError, setCaptureError] = useState<string>("");
  const [selfTest, setSelfTest] = useState<ReplaySelfTestReport | null>(null);
  const [pngInspect, setPngInspect] = useState<PngInspectResult | null>(null);
  const captureRef = useRef<ScreenCaptureController | null>(null);

  const [ammoForm, setAmmoForm] = useState<AmmoConfigInput>({
    enabled: true,
    skill_name: "Lucky Seven",
    mp_per_cast: 16,
    mesos_per_cast: 300,
    refund_rate: 0.0,
  });
  const [critForm, setCritForm] = useState<CritRecoveryInput>({
    enabled: true,
    crit_chance: 0.2,
    hits_per_cast: 2,
    proc_chance: 1.0,
    avg_heal_hp: 185,
    use_expected_offset_credit: false,
  });
  const [skillForm, setSkillForm] = useState<SkillBenefitsInput>({
    crit_damage_mult: 1.0,
    drain_hp_per_cast: 0,
    mp_eater_enabled: false,
    mp_eater_max_restore: 0,
    cleric_heal_enabled: false,
    magic_guard_enabled: false,
  });
  const [econBranch, setEconBranch] = useState<ClassBranch>("thief");
  const [sessionForm, setSessionForm] = useState<SessionSettingsInput>({
    class_name: "Night Walker",
    party_size: 1,
    auto_detect_party: true,
    no_reset_on_map_change: false,
    idle_pause_ms: 15_000,
    hud_opacity: 100,
  });
  const [mapInput, setMapInput] = useState<string>("");
  const [hudOpacity, setHudOpacity] = useState<number>(100);
  const [saveNotice, setSaveNotice] = useState<string>("");
  const [snapshotNotice, setSnapshotNotice] = useState<string>("");

  const switchMode = (next: HudMode) => {
    setMode(next);
    void overlayApi.setHudWindowMode(next);
  };

  const toggleDevMode = async (forceNext?: boolean) => {
    const next = forceNext !== undefined ? forceNext : !devMode;
    setDevMode(next);
    if (next) {
      if (mode !== "expanded") {
        switchMode("expanded");
      }
      setTab("inspector");
    } else if (tab === "inspector") {
      setTab("log");
    }
    try {
      await overlayApi.setDevMode(next);
    } catch {
      // Ignore if unavailable
    }
  };

  useEffect(() => {
    let active = true;
    void loadWasmModule().then((mod) => {
      if (active) setWasmReady(Boolean(mod));
    });

    const hydrate = async () => {
      try {
        const saved = await overlayApi.getSettings();
        if (!active) return;
        setAmmoForm(saved.ammo);
        setCritForm(saved.crit_recovery);
        setSkillForm(saved.skill_benefits);
        setSessionForm({
          class_name: saved.class_name,
          party_size: saved.party_size,
          auto_detect_party: saved.auto_detect_party,
          no_reset_on_map_change: saved.no_reset_on_map_change,
          idle_pause_ms: saved.idle_pause_ms,
          hud_opacity: saved.hud_opacity,
        });
        setEconBranch(branchForClass(saved.class_name));
        setHudOpacity(saved.hud_opacity || 100);
        if (saved.dev_mode) {
          setDevMode(true);
          setTab("inspector");
        }
      } catch {
        // Fallback to defaults if settings unavailable
      }
      const runs = await overlayApi.listHistory();
      if (active) {
        setHistory(isTauriRuntime() ? runs : loadBrowserHistory(runs));
      }
    };
    void hydrate();

    return () => {
      active = false;
      captureRef.current?.stop();
    };
  }, []);

  useEffect(() => {
    if (capturingScreen) return;
    let active = true;
    const poll = async () => {
      const next = await overlayApi.getSnapshot();
      if (active) setSnap(next);
    };
    void poll();
    const id = window.setInterval(() => {
      void poll();
    }, 1000);
    return () => {
      active = false;
      window.clearInterval(id);
    };
  }, [capturingScreen]);

  if (!snap) {
    return (
      <main className="app-shell">
        <div className="panel">Initializing Maple Classic Meter capture engine...</div>
      </main>
    );
  }

  const isRunning = snap.state === "Running";
  const netClass = snap.net_mesos_per_hr >= 0 ? "positive" : "negative";
  const hpPct = snap.hp_max > 0 ? Math.min(100, (snap.hp / snap.hp_max) * 100) : 0;
  const mpPct = snap.mp_max > 0 ? Math.min(100, (snap.mp / snap.mp_max) * 100) : 0;

  const handleTogglePause = async () => {
    if (capturingScreen && captureRef.current) {
      await captureRef.current.togglePause();
      return;
    }
    setSnap(await overlayApi.togglePause());
  };

  const handleReset = async () => {
    if (capturingScreen && captureRef.current) {
      const res = await captureRef.current.reset();
      if (res?.completed_run) {
        setHistory(loadBrowserHistory(history));
      }
      return;
    }
    setSnap(await overlayApi.resetSession());
    setHistory(await overlayApi.listHistory());
  };

  const handleSaveAmmo = async (e: React.FormEvent) => {
    e.preventDefault();
    if (capturingScreen && captureRef.current) {
      await captureRef.current.updateAmmo(ammoForm);
      return;
    }
    const cleanSkill: SkillBenefitsInput = {
      ...skillForm,
      crit_damage_mult: 1.0,
      mp_eater_enabled: skillForm.mp_eater_max_restore > 0 && skillForm.mp_eater_enabled,
    };
    await overlayApi.updateSessionSettings({
      ...sessionForm,
      hud_opacity: hudOpacity,
    });
    await overlayApi.updateAmmo(ammoForm);
    await overlayApi.updateCriticalRecovery(critForm);
    setSnap(await overlayApi.updateSkillBenefits(cleanSkill));
    setSaveNotice("Saved to DB");
    window.setTimeout(() => setSaveNotice(""), 2000);
  };

  const selectArchetype = (branch: ClassBranch, subClass?: string) => {
    setEconBranch(branch);
    const chosenClass = subClass ?? BRANCH_SUBCLASSES[branch][0];
    setSessionForm((prev) => ({ ...prev, class_name: chosenClass }));

    const zeroSkills: SkillBenefitsInput = {
      crit_damage_mult: 1.0,
      drain_hp_per_cast: 0,
      mp_eater_enabled: false,
      mp_eater_max_restore: 0,
      cleric_heal_enabled: false,
      magic_guard_enabled: false,
    };
    const zeroCrit: CritRecoveryInput = {
      enabled: false,
      crit_chance: 0,
      hits_per_cast: 1,
      proc_chance: 0,
      avg_heal_hp: 0,
      use_expected_offset_credit: false,
    };

    if (branch === "warrior") {
      setAmmoForm({
        enabled: false,
        skill_name: "Slash Blast",
        mp_per_cast: 14,
        mesos_per_cast: 0,
        refund_rate: 0,
      });
      setCritForm(zeroCrit);
      setSkillForm(zeroSkills);
    } else if (branch === "bowman") {
      setAmmoForm({
        enabled: true,
        skill_name: "Double Shot / Arrow Bomb",
        mp_per_cast: 14,
        mesos_per_cast: 2,
        refund_rate: 0,
      });
      setCritForm(zeroCrit);
      setSkillForm(zeroSkills);
    } else if (branch === "mage") {
      const isCleric = chosenClass.toLowerCase().includes("cleric");
      setAmmoForm({
        enabled: false,
        skill_name: isCleric ? "Heal" : "Cold Beam / Fire Arrow",
        mp_per_cast: 24,
        mesos_per_cast: 0,
        refund_rate: 0,
      });
      setCritForm(zeroCrit);
      setSkillForm({
        ...zeroSkills,
        cleric_heal_enabled: isCleric,
        magic_guard_enabled: true,
      });
    } else {
      const isBandit = chosenClass.toLowerCase().includes("bandit");
      setAmmoForm({
        enabled: !isBandit,
        skill_name: isBandit ? "Savage Blow" : "Lucky Seven",
        mp_per_cast: isBandit ? 20 : 16,
        mesos_per_cast: isBandit ? 0 : 300,
        refund_rate: 0,
      });
      setCritForm(
        isBandit
          ? zeroCrit
          : {
              enabled: true,
              crit_chance: 0.2,
              hits_per_cast: 2,
              proc_chance: 1.0,
              avg_heal_hp: 185,
              use_expected_offset_credit: false,
            }
      );
      setSkillForm(zeroSkills);
    }
  };

  const handleSaveSession = async (e: React.FormEvent) => {
    e.preventDefault();
    let next = await overlayApi.updateSessionSettings({
      ...sessionForm,
      hud_opacity: hudOpacity,
    });
    if (mapInput.trim()) {
      next = await overlayApi.setMapName(mapInput.trim());
      setMapInput("");
      setHistory(await overlayApi.listHistory());
    }
    setSnap(next);
    setSaveNotice("Saved to DB");
    window.setTimeout(() => setSaveNotice(""), 2000);
  };

  const handleSaveCalibrationSnapshot = async () => {
    const msg = await overlayApi.saveCalibrationSnapshot();
    setSnapshotNotice(msg);
    window.setTimeout(() => setSnapshotNotice(""), 4500);
  };

  const handleSnapshotMesos = async () => {
    const msg = await overlayApi.snapshotInventoryMesos();
    setSnapshotNotice(msg);
    window.setTimeout(() => setSnapshotNotice(""), 4500);
  };

  const handleToggleScreenCapture = async () => {
    setCaptureError("");
    if (capturingScreen) {
      captureRef.current?.stop();
      captureRef.current = null;
      setCapturingScreen(false);
      return;
    }
    try {
      const ctrl = await startBrowserScreenCapture(
        (liveSnap) => setSnap(liveSnap),
        () => {
          captureRef.current = null;
          setCapturingScreen(false);
        }
      );
      captureRef.current = ctrl;
      setCapturingScreen(true);
    } catch (err) {
      setCaptureError(err instanceof Error ? err.message : "Screen capture canceled.");
    }
  };

  const handleRunSelfTest = async () => {
    setCaptureError("");
    const report = await runWasmReplaySelfTest();
    if (!report) {
      setCaptureError("Rust WASM engine not compiled yet (run wasm-pack build).");
      return;
    }
    setSelfTest(report);
  };

  const handlePngUpload = async (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    e.target.value = "";
    if (!file) return;
    setCaptureError("");
    try {
      const res = await inspectPngFileWithWasm(file, snap.level);
      if (!res) {
        setCaptureError("Rust WASM engine not loaded.");
        return;
      }
      setPngInspect(res);
    } catch (err) {
      setCaptureError(
        typeof err === "string"
          ? err
          : err instanceof Error
            ? err.message
            : "Failed to inspect image."
      );
    }
  };

  const handleExportCsv = async () => {
    const csv = await overlayApi.exportCsv();
    if (navigator.clipboard) {
      await navigator.clipboard.writeText(csv);
      setCsvStatus("Copied CSV");
      window.setTimeout(() => setCsvStatus(""), 2000);
    }
  };

  const stateBadge =
    snap.state === "Running"
      ? { label: "LIVE", cls: "running" }
      : snap.state === "AutoPaused"
        ? { label: snap.in_town ? "AUTO-PAUSED (Town)" : "AUTO-PAUSED", cls: "auto-paused" }
        : snap.state === "ManuallyPaused"
          ? { label: "PAUSED", cls: "paused" }
          : { label: "IDLE", cls: "idle" };

  const opacityStyle = { opacity: hudOpacity / 100 };

  if (mode === "mini") {
    return (
      <main className="app-shell mode-mini" style={opacityStyle}>
        <section className="mini-pill" aria-label="Mini corner pill" data-tauri-drag-region>
          <div className="mini-metrics tabular" data-tauri-drag-region>
            <span className={`status-dot ${isRunning ? "running" : "paused"}`} />
            <span style={{ color: "var(--accent-gold)" }}>{fmtRate(snap.exp_per_hr)}/h</span>
            <span className="mini-sep">·</span>
            <span>{fmtDuration(snap.time_to_level_secs)}</span>
            <span className="mini-sep">·</span>
            <span
              style={{
                color: snap.net_mesos_per_hr >= 0 ? "var(--accent-emerald)" : "var(--accent-coral)",
              }}
            >
              {fmtSignedRate(snap.net_mesos_per_hr)}
            </span>
          </div>
          <div className="mini-hover-actions">
            <button
              id="btn-mini-expand"
              className="btn"
              onClick={() => switchMode("card")}
              title="Expand to Card HUD"
            >
              +
            </button>
          </div>
        </section>
      </main>
    );
  }

  if (mode === "bar") {
    return (
      <main className="app-shell mode-bar" style={opacityStyle}>
        <section className="bar-strip" aria-label="Compact farming bar" data-tauri-drag-region>
          <div className="bar-metrics" data-tauri-drag-region>
            <span className={`status-dot ${isRunning ? "running" : "paused"}`} />
            <div className="bar-metric">
              <span className="bar-label">EXP/hr</span>
              <span className="bar-value tabular" style={{ color: "var(--accent-gold)" }}>
                {fmtRate(snap.exp_per_hr)}
              </span>
            </div>
            <div className="bar-metric">
              <span className="bar-label">TTL</span>
              <span className="bar-value tabular">{fmtDuration(snap.time_to_level_secs)}</span>
            </div>
            <div className="bar-metric">
              <span className="bar-label">Net/hr</span>
              <span
                className="bar-value tabular"
                style={{
                  color: snap.net_mesos_per_hr >= 0 ? "var(--accent-emerald)" : "var(--accent-coral)",
                }}
              >
                {fmtSignedRate(snap.net_mesos_per_hr)}
              </span>
            </div>
          </div>
          <div className="controls-row">
            <button id="btn-pause-bar" className="btn" onClick={handleTogglePause}>
              {isRunning ? "Pause" : "Resume"}
            </button>
            <button id="btn-mode-mini" className="btn" onClick={() => switchMode("mini")}>
              Mini
            </button>
            <button id="btn-mode-card" className="btn" onClick={() => switchMode("card")}>
              Card
            </button>
            <button id="btn-mode-full" className="btn" onClick={() => switchMode("expanded")}>
              Full
            </button>
          </div>
        </section>
      </main>
    );
  }

  const runtimeLabel = isTauriRuntime()
    ? "Native Rust Engine"
    : capturingScreen
      ? "Live Browser Screen Capture (Rust WASM)"
      : wasmReady
        ? "Rust WASM Ready · Simulator"
        : "Browser Preview Simulator";

  const diag = snap.diagnostics;
  const nativeTauri = isTauriRuntime();
  const winAttached = nativeTauri
    ? Boolean(diag?.window_attached || snap.inspector.captured_window_title)
    : capturingScreen;
  const winPillTone: "ok" | "warn" | "idle" = winAttached
    ? "ok"
    : nativeTauri
      ? "warn"
      : "idle";
  const winPillLabel = winAttached
    ? nativeTauri
      ? "Win: MapleStory"
      : "Win: Web Capture"
    : nativeTauri
      ? "Win: Searching"
      : "Win: Sim";

  const hasFrames = snap.inspector.valid_frames + snap.inspector.rejected_frames > 0;
  const hudPillTone: "ok" | "warn" | "err" =
    snap.inspector.quality === "Valid"
      ? "ok"
      : snap.inspector.quality === "Partial" || !hasFrames
        ? "warn"
        : "err";
  const hudParserShort =
    diag?.hud_parser_source === "WinRT HUD Mask"
      ? "WinRT"
      : diag?.hud_parser_source === "GlyphBank"
        ? "Glyph"
        : "HUD";
  const hudPillLabel =
    snap.inspector.quality === "Valid"
      ? `HUD: ${hudParserShort} ✓`
      : snap.inspector.quality === "Partial"
        ? "HUD: Partial"
        : !hasFrames
          ? "HUD: Waiting"
          : "HUD: No Match";

  const mapPending =
    snap.map_name === "Detecting map..." || snap.map_name === "Unknown Map";
  const mapPillTone: "ok" | "warn" = mapPending || snap.in_town ? "warn" : "ok";
  const mapPillLabel = mapPending
    ? "Map: Detecting"
    : snap.in_town
      ? "Map: Town Pause"
      : "Map: Locked";

  const ocrReady = nativeTauri ? Boolean(diag?.ocr_available ?? true) : wasmReady;
  const ocrPillTone: "ok" | "warn" | "idle" = nativeTauri
    ? ocrReady
      ? "ok"
      : "warn"
    : ocrReady
      ? "ok"
      : "idle";
  const ocrPillLabel = nativeTauri
    ? ocrReady
      ? "OCR: WinRT ✓"
      : "OCR: Missing"
    : ocrReady
      ? "WASM: Ready"
      : "WASM: Sim";

  const partyAuto = snap.auto_detect_party ?? true;
  const partyCount = snap.party_size ?? 1;
  const partyPillTone: "ok" | "idle" = partyAuto ? "ok" : "idle";
  const partyPillLabel = `Party: ${partyCount}p ${partyAuto ? "Auto" : "Fixed"}`;

  const econActive =
    ammoForm.enabled ||
    (critForm.enabled && critForm.crit_chance > 0) ||
    skillForm.cleric_heal_enabled ||
    (skillForm.mp_eater_enabled && skillForm.mp_eater_max_restore > 0);
  const econPillTone: "ok" | "idle" = econActive ? "ok" : "idle";
  const econPillLabel =
    critForm.enabled && critForm.crit_chance > 0
      ? `Skills: CritRec ${Math.round(critForm.crit_chance * 100)}%`
      : ammoForm.enabled
        ? `Ammo: ${ammoForm.skill_name}`
        : skillForm.cleric_heal_enabled
          ? "Skills: Cleric Heal"
          : "Econ: Potions";

  const mesoSynced = Boolean(diag?.meso_synced || snap.gross_mesos > 0);
  const mesoPillTone: "ok" | "warn" = mesoSynced ? "ok" : "warn";
  const mesoPillLabel = mesoSynced ? "Mesos: Synced" : "Mesos: Scan (I)";

  const dbPillTone: "ok" | "idle" = nativeTauri && (diag?.sqlite_ok ?? true) ? "ok" : "idle";
  const dbPillLabel =
    nativeTauri && (diag?.sqlite_ok ?? true)
      ? `DB: SQLite (${history.length})`
      : `DB: Local (${history.length})`;

  return (
    <main className={`app-shell mode-${mode}`} style={opacityStyle}>
      <header className="hud-header" data-tauri-drag-region>
        <div className="brand-block" data-tauri-drag-region>
          <span
            className={`status-dot ${isRunning ? "running" : "paused"}`}
            title={`State: ${snap.state}`}
          />
          <h1 className="map-title">{snap.map_name}</h1>
          <span className="level-tag tabular">LV {snap.level}</span>
          <span className={`state-badge ${stateBadge.cls}`}>{stateBadge.label}</span>
        </div>
        <div className="controls-row">
          {!isTauriRuntime() && (
            <button
              id="btn-share-window"
              className={`btn ${capturingScreen ? "active" : ""}`}
              onClick={handleToggleScreenCapture}
              title="Capture MapleStory window directly in your browser via Rust WASM"
            >
              {capturingScreen ? "Stop Capture" : "Capture Window"}
            </button>
          )}
          <button id="btn-pause" className="btn" onClick={handleTogglePause}>
            {isRunning ? "Pause" : "Resume"}
          </button>
          <button id="btn-reset" className="btn" onClick={handleReset}>
            Reset
          </button>
          <button
            id="btn-view-mini"
            className="btn"
            onClick={() => switchMode("mini")}
            title="Switch to ultra-compact corner pill"
          >
            Mini
          </button>
          <button
            id="btn-view-bar"
            className="btn"
            onClick={() => switchMode("bar")}
            title="Switch to ultra-slim bar"
          >
            Bar
          </button>
          <button
            id="btn-view-toggle"
            className={`btn ${mode === "expanded" ? "active" : ""}`}
            onClick={() => switchMode(mode === "card" ? "expanded" : "card")}
          >
            {mode === "card" ? "Expand" : "Card"}
          </button>
          <button
            id="btn-dev-mode"
            className={`btn dev-toggle ${devMode ? "active" : ""}`}
            onClick={() => void toggleDevMode()}
            title="Toggle technical Dev Mode (Frame Inspector, live ROI camera crops, raw OCR & window verification)"
          >
            Dev
          </button>
        </div>
      </header>

      <section className="status-pills-bar" aria-label="Component health pills">
        <button
          type="button"
          className={`comp-pill ${winPillTone}`}
          onClick={() => void toggleDevMode(true)}
          title={`Window Hook: ${snap.inspector.captured_window_title || (nativeTauri ? "Searching for MapleStory window..." : runtimeLabel)} · Capture: ${diag?.capture_method ?? "Mock"}`}
        >
          <span className="comp-dot" />
          <span>{winPillLabel}</span>
        </button>
        <button
          type="button"
          className={`comp-pill ${hudPillTone}`}
          onClick={() => void toggleDevMode(true)}
          title={`Status Bar Parser (${diag?.hud_parser_source ?? "GlyphBank"}): ${snap.inspector.quality} · ${(snap.inspector.confidence * 100).toFixed(0)}% conf · ${snap.inspector.parse_us} μs · Spikes blocked: ${snap.inspector.spikes_rejected ?? 0}`}
        >
          <span className="comp-dot" />
          <span>{hudPillLabel}</span>
        </button>
        <button
          type="button"
          className={`comp-pill ${mapPillTone}`}
          onClick={() => void toggleDevMode(true)}
          title={`Minimap Session Gate: ${snap.map_name}${diag?.minimap_raw_ocr ? ` · Raw OCR: "${diag.minimap_raw_ocr}" (${(diag.minimap_match_score * 100).toFixed(0)}%)` : ""}`}
        >
          <span className="comp-dot" />
          <span>{mapPillLabel}</span>
        </button>
        <button
          type="button"
          className={`comp-pill ${ocrPillTone}`}
          onClick={() => void toggleDevMode(true)}
          title={
            nativeTauri
              ? `Windows.Media.Ocr Engine: ${ocrReady ? "Ready (0 MB OS-native)" : "Unavailable — check Windows English language pack"}`
              : `Browser WASM Engine: ${ocrReady ? "Loaded" : "Fallback simulator"}`
          }
        >
          <span className="comp-dot" />
          <span>{ocrPillLabel}</span>
        </button>
        <button
          type="button"
          className={`comp-pill ${partyPillTone}`}
          onClick={() => {
            if (mode !== "expanded") switchMode("expanded");
            setTab("session");
          }}
          title="Party Detector: Click to configure auto party HP-bar detection or manual override"
        >
          <span className="comp-dot" />
          <span>{partyPillLabel}</span>
        </button>
        <button
          type="button"
          className={`comp-pill ${econPillTone}`}
          onClick={() => {
            if (mode !== "expanded") switchMode("expanded");
            setTab("economics");
          }}
          title="Economics & Classic Skills: Click to configure Ammo, Critical Throw, Critical Recovery, MP Eater, Heal, and Magic Guard"
        >
          <span className="comp-dot" />
          <span>{econPillLabel}</span>
        </button>
        <button
          type="button"
          className={`comp-pill ${mesoPillTone}`}
          onClick={() => {
            if (nativeTauri) {
              void handleSnapshotMesos();
            } else {
              void toggleDevMode(true);
            }
          }}
          title={
            mesoSynced
              ? `Meso Tracker Synced${diag?.last_meso_balance != null ? ` (${diag.last_meso_balance.toLocaleString()} mesos)` : ""} · Click with Inventory (I) open to refresh`
              : "Open Inventory (I) in MapleStory and click this pill to snapshot your Meso balance"
          }
        >
          <span className="comp-dot" />
          <span>{mesoPillLabel}</span>
        </button>
        <button
          type="button"
          className={`comp-pill ${dbPillTone}`}
          onClick={() => {
            if (mode !== "expanded") switchMode("expanded");
            setTab("log");
          }}
          title={`Persistence: ${nativeTauri ? "SQLite sessions.db" : "Browser storage"} · ${history.length} archived runs`}
        >
          <span className="comp-dot" />
          <span>{dbPillLabel}</span>
        </button>
        {snapshotNotice && <span className="metric-sub tabular">{snapshotNotice}</span>}
      </section>

      <section className="panel" aria-label="Live session telemetry">
        <div className="primary-grid">
          <div className="metric-block">
            <span className="metric-label">EXP / Hour</span>
            <span className="metric-hero gold tabular">{fmtRate(snap.exp_per_hr)}</span>
            <span className="metric-sub tabular">
              5m: {fmtRate(snap.rolling_5m_exp_per_hr)} · TTL {fmtDuration(snap.time_to_level_secs)}
            </span>
          </div>
          <div className="metric-block">
            <span className="metric-label">Net Mesos / Hour</span>
            <span className={`metric-hero ${netClass} tabular`}>
              {fmtSignedRate(snap.net_mesos_per_hr)}
            </span>
            <span className="metric-sub tabular">
              Active {fmtDuration(snap.active_secs)}
              {snap.estimated_kills_per_hr ? ` · ~${Math.round(snap.estimated_kills_per_hr)}/hr` : ""}
            </span>
          </div>
        </div>

        <div className="exp-bar-wrap">
          <div className="exp-bar-meta tabular">
            <span>
              {snap.exp.toLocaleString()} / {snap.exp_cap.toLocaleString()} EXP
            </span>
            <span>{snap.exp_pct.toFixed(2)}%</span>
          </div>
          <div className="track">
            <div className="track-fill exp" style={{ width: `${Math.min(100, snap.exp_pct)}%` }} />
          </div>
        </div>

        <div className="vitals-row">
          <div className="vital-item">
            <div className="vital-head tabular">
              <span>HP</span>
              <span>
                {snap.hp}/{snap.hp_max}
              </span>
            </div>
            <div className="track">
              <div className="track-fill hp" style={{ width: `${hpPct}%` }} />
            </div>
          </div>
          <div className="vital-item">
            <div className="vital-head tabular">
              <span>MP</span>
              <span>
                {snap.mp}/{snap.mp_max}
              </span>
            </div>
            <div className="track">
              <div className="track-fill mp" style={{ width: `${mpPct}%` }} />
            </div>
          </div>
        </div>

        <div className="ledger">
          <div className="ledger-cell">
            <span className="metric-label">Mesos In</span>
            <span className="ledger-val pos tabular">+{fmtRate(snap.gross_mesos_per_hr)}/h</span>
            <span className="metric-sub tabular">{snap.gross_mesos.toLocaleString()} total</span>
          </div>
          <div className="ledger-cell">
            <span className="metric-label">Potions</span>
            <span className="ledger-val neg tabular">-{fmtRate(snap.potion_cost_per_hr)}/h</span>
            <span className="metric-sub tabular">
              {snap.economics.hp_potions_used} HP · {snap.economics.mp_potions_used} MP ·{" "}
              {snap.economics.skill_heals_detected} free
            </span>
          </div>
          <div className="ledger-cell">
            <span className="metric-label">Stars / Ammo</span>
            <span className="ledger-val neg tabular">-{fmtRate(snap.ammo_cost_per_hr)}/h</span>
            <span className="metric-sub tabular">{snap.economics.estimated_casts} casts</span>
          </div>
        </div>

        <div className="sparkline-box">
          <Sparkline samples={snap.sparkline} />
        </div>
      </section>

      {mode === "expanded" && (
        <section className="panel" aria-label="Analytics and diagnostics">
          <div className="tab-bar">
            <div className="tab-group">
              {devMode && (
                <button
                  id="tab-inspector"
                  className={`btn ${tab === "inspector" ? "active" : ""}`}
                  onClick={() => setTab("inspector")}
                >
                  Frame Inspector
                </button>
              )}
              <button
                id="tab-log"
                className={`btn ${tab === "log" ? "active" : ""}`}
                onClick={() => setTab("log")}
              >
                Session Log ({history.length})
              </button>
              <button
                id="tab-economics"
                className={`btn ${tab === "economics" ? "active" : ""}`}
                onClick={() => setTab("economics")}
              >
                Economics
              </button>
              <button
                id="tab-session"
                className={`btn ${tab === "session" ? "active" : ""}`}
                onClick={() => setTab("session")}
              >
                Session
              </button>
            </div>
            {tab === "log" && (
              <button id="btn-export-csv" className="btn" onClick={handleExportCsv}>
                {csvStatus || "Copy CSV"}
              </button>
            )}
            {saveNotice && <span className="state-badge running">{saveNotice}</span>}
          </div>

          {devMode && tab === "inspector" && (
            <>
              <div className="dev-banner tabular">
                <span>
                  <strong>DEV MODE</strong> · Tick #{diag?.tick_count ?? 0} ({diag?.loop_interval_ms ?? 1000}ms)
                </span>
                <span>
                  {diag?.capture_backend ?? "Engine"} · {diag?.capture_method ?? "Mock"}
                </span>
              </div>

              <div className="dev-grid tabular">
                <div className="dev-cell">
                  <span className="metric-label">Target Window</span>
                  <span
                    className="dev-val"
                    title={snap.inspector.captured_window_title || "(searching for MapleStory)"}
                  >
                    {snap.inspector.captured_window_title || "(searching for MapleStory)"}
                  </span>
                </div>
                <div className="dev-cell">
                  <span className="metric-label">HUD Parser Path</span>
                  <span className="dev-val">
                    {diag?.hud_parser_source ?? "GlyphBank"} · {snap.inspector.quality}
                  </span>
                </div>
                <div className="dev-cell">
                  <span className="metric-label">WinRT OCR / DB</span>
                  <span className="dev-val">
                    OCR {ocrReady ? "Ready" : "Missing"} ·{" "}
                    {nativeTauri && (diag?.sqlite_ok ?? true) ? "SQLite" : "Local"} (
                    {diag?.saved_runs_count ?? history.length})
                  </span>
                </div>
                <div className="dev-cell">
                  <span className="metric-label">Meso Scanner</span>
                  <span className="dev-val">
                    {diag?.last_meso_status ||
                      (mesoSynced ? "Synced" : "Press I + Scan Mesos")}
                  </span>
                </div>
              </div>

              <div className="dev-crops-grid">
                <div className="roi-preview-box">
                  <div className="vital-head tabular">
                    <span>
                      Bottom Status Mask{" "}
                      {diag?.status_roi_size
                        ? `(${diag.status_roi_size[0]}×${diag.status_roi_size[1]})`
                        : ""}
                    </span>
                    <span>
                      Party: <strong>{snap.party_size ?? 1}</strong>
                      {snap.auto_detect_party ? " (auto)" : " (manual)"}
                    </span>
                  </div>
                  {snap.inspector.roi_preview_data_url ? (
                    <img
                      className="roi-preview-img"
                      src={snap.inspector.roi_preview_data_url}
                      alt="Live status-row ROI crop captured from MapleStory"
                    />
                  ) : (
                    <span className="metric-sub">
                      Waiting for live status-strip crop from MapleStory...
                    </span>
                  )}
                  <div className="inspector-raw tabular">
                    {snap.inspector.raw_text || "(waiting for valid HUD reading)"}
                  </div>
                </div>

                <div className="roi-preview-box">
                  <div className="vital-head tabular">
                    <span>
                      Minimap Title Crop{" "}
                      {diag?.minimap_roi_size
                        ? `(${diag.minimap_roi_size[0]}×${diag.minimap_roi_size[1]})`
                        : ""}
                    </span>
                    <span>
                      Match:{" "}
                      <strong>
                        {diag?.minimap_raw_ocr
                          ? `${Math.round((diag.minimap_match_score ?? 0) * 100)}%`
                          : "--"}
                      </strong>
                    </span>
                  </div>
                  {diag?.minimap_preview_data_url ? (
                    <img
                      className="roi-preview-img"
                      src={diag.minimap_preview_data_url}
                      alt="Live minimap title ROI crop captured from MapleStory"
                    />
                  ) : (
                    <span className="metric-sub">
                      Waiting for live minimap title crop...
                    </span>
                  )}
                  <div className="inspector-raw tabular">
                    OCR: {diag?.minimap_raw_ocr ? `"${diag.minimap_raw_ocr}" → ${snap.map_name}` : "(waiting for minimap OCR)"}
                  </div>
                </div>
              </div>

              <div className="inspector-meta">
                <div className="metric-block">
                  <span className="metric-label">Latency</span>
                  <span className="tabular">{snap.inspector.parse_us} μs</span>
                </div>
                <div className="metric-block">
                  <span className="metric-label">Confidence</span>
                  <span className="tabular">{(snap.inspector.confidence * 100).toFixed(1)}%</span>
                </div>
                <div className="metric-block">
                  <span className="metric-label">Scale / Filter</span>
                  <span className="tabular">
                    {snap.inspector.scale_factor.toFixed(1)}x ·{" "}
                    {snap.inspector.filter_mode === "BilinearFiltered" ? "Filtered" : "Sharp"}
                  </span>
                </div>
                <div className="metric-block">
                  <span className="metric-label">Valid / Rej / Spikes</span>
                  <span className="tabular">
                    {snap.inspector.valid_frames} / {snap.inspector.rejected_frames} /{" "}
                    {snap.inspector.spikes_rejected ?? 0}
                  </span>
                </div>
              </div>

              {isTauriRuntime() && (
                <div className="diag-actions">
                  <button
                    id="btn-save-cal"
                    className="btn active"
                    onClick={handleSaveCalibrationSnapshot}
                  >
                    Save Calibration Snapshot (PNG)
                  </button>
                  <button
                    id="btn-scan-mesos"
                    className="btn"
                    onClick={handleSnapshotMesos}
                    title="Open Inventory (I) in MapleStory and click to snapshot your Meso balance"
                  >
                    Scan Inventory Mesos (I)
                  </button>
                  {snapshotNotice && <span className="metric-sub">{snapshotNotice}</span>}
                </div>
              )}

              {!isTauriRuntime() && (
                <div className="diag-actions">
                  <button id="btn-wasm-selftest" className="btn" onClick={handleRunSelfTest}>
                    Run 24-Case WASM Self-Test
                  </button>
                  <label className="btn file-label">
                    Inspect PNG Screenshot
                    <input
                      id="input-png-inspect"
                      type="file"
                      accept="image/png,image/jpeg,image/webp"
                      onChange={handlePngUpload}
                    />
                  </label>
                </div>
              )}

              {captureError && (
                <div className="diag-result warn">
                  <strong>Notice:</strong> {captureError}
                </div>
              )}

              {selfTest && (
                <div className={`diag-result tabular ${selfTest.failures.length === 0 ? "ok" : "warn"}`}>
                  <strong>
                    Rust WASM Self-Test: {selfTest.passed_cases}/{selfTest.total_cases} (
                    {selfTest.accuracy_pct.toFixed(1)}%) in {selfTest.elapsed_ms.toFixed(1)} ms
                  </strong>
                  <span>
                    Econ E2E: +{selfTest.end_to_end_exp_gained} EXP · potions{" "}
                    {selfTest.end_to_end_potion_cost}m · ammo {selfTest.end_to_end_ammo_cost}m ·{" "}
                    {selfTest.end_to_end_skill_heals} free skill heal
                  </span>
                </div>
              )}

              {pngInspect && (
                <div
                  className={`diag-result tabular ${pngInspect.reading.quality === "Valid" ? "ok" : "warn"}`}
                >
                  <strong>
                    PNG Parse ({pngInspect.reading.quality}) · {pngInspect.reading.parse_us} μs ·{" "}
                    {(pngInspect.reading.confidence * 100).toFixed(1)}% conf
                  </strong>
                  <span>
                    LV {pngInspect.reading.level ?? "?"} · HP {pngInspect.reading.hp ?? "?"}/
                    {pngInspect.reading.hp_max ?? "?"} · MP {pngInspect.reading.mp ?? "?"}/
                    {pngInspect.reading.mp_max ?? "?"} · EXP{" "}
                    {pngInspect.reading.exp?.toLocaleString() ?? "?"} (
                    {pngInspect.reading.exp_pct?.toFixed(2) ?? "?"}%)
                  </span>
                  <span>raw: {pngInspect.reading.raw_text || "(none)"}</span>
                </div>
              )}

              <div className="event-tape">
                {snap.recent_events
                  .slice(-6)
                  .reverse()
                  .map((ev, idx) => {
                    const row = describeEvent(ev);
                    return (
                      <div className="event-row tabular" key={idx}>
                        <span>{row.label}</span>
                        <span>{row.cost}</span>
                      </div>
                    );
                  })}
              </div>
            </>
          )}

          {tab === "log" && (
            <table className="data-table">
              <thead>
                <tr>
                  <th>Map</th>
                  <th>Lv</th>
                  <th className="num">Time</th>
                  <th className="num">EXP/hr</th>
                  <th className="num">Net/hr</th>
                </tr>
              </thead>
              <tbody>
                {history.map((run, idx) => (
                  <tr key={run.id ?? idx}>
                    <td>{run.map_name}</td>
                    <td className="tabular">{run.level_end}</td>
                    <td className="num tabular">{fmtDuration(run.active_secs)}</td>
                    <td className="num tabular">{fmtRate(run.exp_per_hr)}</td>
                    <td
                      className="num tabular"
                      style={{
                        color:
                          run.net_mesos_per_hr >= 0 ? "var(--accent-emerald)" : "var(--accent-coral)",
                      }}
                    >
                      {fmtSignedRate(run.net_mesos_per_hr)}
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}

          {tab === "economics" && (
            <form onSubmit={handleSaveAmmo} style={{ display: "flex", flexDirection: "column", gap: 10 }}>
              <div className="econ-class-layout">
                <nav className="class-rail" aria-label="Class branch selector">
                  {(
                    [
                      ["warrior", "Warrior"],
                      ["bowman", "Bowman"],
                      ["mage", "Mage"],
                      ["thief", "Thief"],
                    ] as [ClassBranch, string][]
                  ).map(([branch, label]) => (
                    <button
                      key={branch}
                      type="button"
                      className={`class-rail-btn ${econBranch === branch ? "active" : ""}`}
                      onClick={() => selectArchetype(branch)}
                    >
                      {label}
                    </button>
                  ))}
                </nav>

                <div className="class-pane">
                  <div className="subclass-strip" aria-label="Job advancement selector">
                    {BRANCH_SUBCLASSES[econBranch].map((sub) => (
                      <button
                        key={sub}
                        type="button"
                        className={`btn ${sessionForm.class_name === sub ? "active" : ""}`}
                        onClick={() => selectArchetype(econBranch, sub)}
                      >
                        {sub}
                      </button>
                    ))}
                  </div>

                  {econBranch === "warrior" && (
                    <div className="horiz-split">
                      <div className="horiz-card">
                        <span className="metric-label">Attack Skill</span>
                        <div className="field">
                          <label htmlFor="skill-name">Primary Attack Skill</label>
                          <input
                            id="skill-name"
                            type="text"
                            value={ammoForm.skill_name}
                            onChange={(e) =>
                              setAmmoForm({ ...ammoForm, skill_name: e.target.value })
                            }
                          />
                        </div>
                        <div className="field">
                          <label htmlFor="mp-cast">MP per Cast</label>
                          <input
                            id="mp-cast"
                            type="number"
                            min={1}
                            value={ammoForm.mp_per_cast}
                            onChange={(e) =>
                              setAmmoForm({
                                ...ammoForm,
                                mp_per_cast: Math.max(1, Math.round(numOrZero(e.target.value))),
                              })
                            }
                          />
                        </div>
                      </div>
                      <div className="horiz-card">
                        <span className="metric-label">Warrior Economics</span>
                        <span className="metric-sub">
                          Tracks HP &amp; MP potion spend automatically. Ammo, Critical Recovery,
                          and MP Eater are all set to 0.
                        </span>
                      </div>
                    </div>
                  )}

                  {econBranch === "bowman" && (
                    <div className="horiz-split">
                      <div className="horiz-card">
                        <span className="metric-label">Bow / Crossbow Casts</span>
                        <label className="checkbox-row">
                          <input
                            type="checkbox"
                            checked={ammoForm.enabled}
                            onChange={(e) =>
                              setAmmoForm({ ...ammoForm, enabled: e.target.checked })
                            }
                          />
                          Track Arrow burn from MP
                        </label>
                        <div className="field">
                          <label htmlFor="skill-name">Primary Attack Skill</label>
                          <input
                            id="skill-name"
                            type="text"
                            value={ammoForm.skill_name}
                            onChange={(e) =>
                              setAmmoForm({ ...ammoForm, skill_name: e.target.value })
                            }
                          />
                        </div>
                        <div className="field">
                          <label htmlFor="mp-cast">MP per Cast</label>
                          <input
                            id="mp-cast"
                            type="number"
                            min={1}
                            value={ammoForm.mp_per_cast}
                            onChange={(e) =>
                              setAmmoForm({
                                ...ammoForm,
                                mp_per_cast: Math.max(1, Math.round(numOrZero(e.target.value))),
                              })
                            }
                          />
                        </div>
                      </div>
                      <div className="horiz-card">
                        <span className="metric-label">Arrow Cost</span>
                        <div className="field">
                          <label htmlFor="mesos-cast">Mesos / Cast (0 = Soul Arrow)</label>
                          <input
                            id="mesos-cast"
                            type="number"
                            min={0}
                            value={ammoForm.mesos_per_cast}
                            onChange={(e) =>
                              setAmmoForm({
                                ...ammoForm,
                                mesos_per_cast: numOrZero(e.target.value),
                              })
                            }
                          />
                        </div>
                      </div>
                    </div>
                  )}

                  {econBranch === "mage" && (
                    <div className="horiz-split">
                      <div className="horiz-card">
                        <span className="metric-label">MP Eater (0 = Off)</span>
                        <div className="field">
                          <label htmlFor="mp-eater-max">MP Eater Max Restore</label>
                          <input
                            id="mp-eater-max"
                            type="number"
                            min={0}
                            value={skillForm.mp_eater_max_restore}
                            onChange={(e) => {
                              const val = Math.round(numOrZero(e.target.value));
                              setSkillForm({
                                ...skillForm,
                                mp_eater_max_restore: val,
                                mp_eater_enabled: val > 0,
                              });
                            }}
                          />
                        </div>
                        <span className="metric-sub">
                          Set to 0 to disable; &gt;0 ignores free MP Eater jumps up to that amount.
                        </span>
                      </div>
                      <div className="horiz-card">
                        <span className="metric-label">Cleric &amp; Guard</span>
                        <label className="checkbox-row">
                          <input
                            type="checkbox"
                            checked={skillForm.cleric_heal_enabled}
                            onChange={(e) =>
                              setSkillForm({
                                ...skillForm,
                                cleric_heal_enabled: e.target.checked,
                              })
                            }
                          />
                          Cleric Heal (free HP)
                        </label>
                        <label className="checkbox-row">
                          <input
                            type="checkbox"
                            checked={skillForm.magic_guard_enabled}
                            onChange={(e) =>
                              setSkillForm({
                                ...skillForm,
                                magic_guard_enabled: e.target.checked,
                              })
                            }
                          />
                          Magic Guard (MP hit absorb)
                        </label>
                      </div>
                    </div>
                  )}

                  {econBranch === "thief" && (
                    <div className="horiz-split">
                      <div className="horiz-card">
                        <span className="metric-label">Throwing Stars / Casts</span>
                        <label className="checkbox-row">
                          <input
                            type="checkbox"
                            checked={ammoForm.enabled}
                            onChange={(e) =>
                              setAmmoForm({ ...ammoForm, enabled: e.target.checked })
                            }
                          />
                          Track Star burn from MP
                        </label>
                        <div className="field">
                          <label htmlFor="skill-name">Primary Attack Skill</label>
                          <input
                            id="skill-name"
                            type="text"
                            value={ammoForm.skill_name}
                            onChange={(e) =>
                              setAmmoForm({ ...ammoForm, skill_name: e.target.value })
                            }
                          />
                        </div>
                        <div className="field">
                          <label htmlFor="mp-cast">MP per Cast</label>
                          <input
                            id="mp-cast"
                            type="number"
                            min={1}
                            value={ammoForm.mp_per_cast}
                            onChange={(e) =>
                              setAmmoForm({
                                ...ammoForm,
                                mp_per_cast: Math.max(1, Math.round(numOrZero(e.target.value))),
                              })
                            }
                          />
                        </div>
                        <div className="field">
                          <label htmlFor="mesos-cast">Mesos / Cast (0 = None)</label>
                          <input
                            id="mesos-cast"
                            type="number"
                            min={0}
                            value={ammoForm.mesos_per_cast}
                            onChange={(e) =>
                              setAmmoForm({
                                ...ammoForm,
                                mesos_per_cast: numOrZero(e.target.value),
                              })
                            }
                          />
                        </div>
                        <div className="field">
                          <label htmlFor="refund-rate">Mastery Refund (0 – 0.5)</label>
                          <input
                            id="refund-rate"
                            type="number"
                            step="0.05"
                            min={0}
                            max={0.5}
                            value={ammoForm.refund_rate}
                            onChange={(e) =>
                              setAmmoForm({
                                ...ammoForm,
                                refund_rate: Math.min(0.5, numOrZero(e.target.value)),
                              })
                            }
                          />
                        </div>
                      </div>

                      <div className="horiz-card">
                        <div className="vital-head tabular">
                          <span className="metric-label">Critical Recovery</span>
                          <span>
                            Saved{" "}
                            {(
                              snap.economics.expected_crit_recovery_mesos_saved ?? 0
                            ).toLocaleString()}
                            m
                          </span>
                        </div>
                        <label className="checkbox-row">
                          <input
                            type="checkbox"
                            checked={critForm.enabled}
                            onChange={(e) =>
                              setCritForm({ ...critForm, enabled: e.target.checked })
                            }
                          />
                          Enable Critical Recovery
                        </label>
                        <label className="checkbox-row">
                          <input
                            type="checkbox"
                            checked={critForm.use_expected_offset_credit}
                            onChange={(e) =>
                              setCritForm({
                                ...critForm,
                                use_expected_offset_credit: e.target.checked,
                              })
                            }
                          />
                          Credit vs HP potion cost
                        </label>
                        <div className="field">
                          <label htmlFor="crit-chance">Crit Chance (default 0.2)</label>
                          <input
                            id="crit-chance"
                            type="number"
                            step="0.01"
                            min={0}
                            max={1}
                            value={critForm.crit_chance}
                            onChange={(e) =>
                              setCritForm({
                                ...critForm,
                                crit_chance: Math.min(1, numOrZero(e.target.value)),
                              })
                            }
                          />
                        </div>
                        <div className="field">
                          <label htmlFor="crit-hits">Hits / Cast</label>
                          <input
                            id="crit-hits"
                            type="number"
                            step="0.5"
                            min={1}
                            max={6}
                            value={critForm.hits_per_cast}
                            onChange={(e) =>
                              setCritForm({
                                ...critForm,
                                hits_per_cast: Math.max(1, numOrZero(e.target.value)),
                              })
                            }
                          />
                        </div>
                        <div className="field">
                          <label htmlFor="crit-heal">Avg Free Heal (HP)</label>
                          <input
                            id="crit-heal"
                            type="number"
                            min={0}
                            value={critForm.avg_heal_hp}
                            onChange={(e) =>
                              setCritForm({
                                ...critForm,
                                avg_heal_hp: numOrZero(e.target.value),
                              })
                            }
                          />
                        </div>
                      </div>
                    </div>
                  )}

                  <details className="other-niche-details">
                    <summary>Other / Niche Skills (Drain)</summary>
                    <div className="field" style={{ marginTop: 6 }}>
                      <label htmlFor="drain-hp">Drain / Life-Steal (HP per Cast, default 0)</label>
                      <input
                        id="drain-hp"
                        type="number"
                        min={0}
                        value={skillForm.drain_hp_per_cast}
                        onChange={(e) =>
                          setSkillForm({
                            ...skillForm,
                            drain_hp_per_cast: numOrZero(e.target.value),
                          })
                        }
                      />
                    </div>
                  </details>
                </div>
              </div>

              <div style={{ display: "flex", justifyContent: "flex-end" }}>
                <button id="btn-save-econ" type="submit" className="btn active">
                  Apply Economics Profile
                </button>
              </div>
            </form>
          )}

          {tab === "session" && (
            <form onSubmit={handleSaveSession} style={{ display: "flex", flexDirection: "column", gap: 10 }}>
              <label className="checkbox-row">
                <input
                  id="chk-no-reset"
                  type="checkbox"
                  checked={sessionForm.no_reset_on_map_change}
                  onChange={(e) =>
                    setSessionForm({ ...sessionForm, no_reset_on_map_change: e.target.checked })
                  }
                />
                No Reset on map change (keep one continuous session across portals)
              </label>
              <label className="checkbox-row">
                <input
                  id="chk-auto-party"
                  type="checkbox"
                  checked={sessionForm.auto_detect_party}
                  onChange={(e) =>
                    setSessionForm({ ...sessionForm, auto_detect_party: e.target.checked })
                  }
                />
                Auto-detect Party Size from Classic party HP bars
              </label>
              <div className="form-grid">
                <div className="field">
                  <label htmlFor="auto-pause-select">Auto-Pause Inactivity</label>
                  <select
                    id="auto-pause-select"
                    value={sessionForm.idle_pause_ms}
                    onChange={(e) =>
                      setSessionForm({ ...sessionForm, idle_pause_ms: Number(e.target.value) })
                    }
                  >
                    <option value={15000}>15 seconds (Classic Default)</option>
                    <option value={20000}>20 seconds</option>
                    <option value={30000}>30 seconds</option>
                    <option value={45000}>45 seconds</option>
                    <option value={60000}>60 seconds</option>
                    <option value={0}>Off (Manual only)</option>
                  </select>
                </div>
                <div className="field">
                  <label htmlFor="party-size-select">Party Size</label>
                  <select
                    id="party-size-select"
                    value={sessionForm.party_size}
                    onChange={(e) =>
                      setSessionForm({ ...sessionForm, party_size: Number(e.target.value) || 1 })
                    }
                  >
                    {[1, 2, 3, 4, 5, 6].map((n) => (
                      <option key={n} value={n}>
                        {n === 1 ? "Solo (1)" : `Party of ${n}`}
                      </option>
                    ))}
                  </select>
                </div>
                <div className="field">
                  <label htmlFor="class-select">Character Class</label>
                  <select
                    id="class-select"
                    value={sessionForm.class_name}
                    onChange={(e) =>
                      setSessionForm({ ...sessionForm, class_name: e.target.value })
                    }
                  >
                    {CLASSIC_CLASSES.map((cls) => (
                      <option key={cls} value={cls}>
                        {cls}
                      </option>
                    ))}
                  </select>
                </div>
                <div className="field">
                  <label htmlFor="manual-map">Override Map Name</label>
                  <input
                    id="manual-map"
                    type="text"
                    placeholder={snap.map_name}
                    value={mapInput}
                    onChange={(e) => setMapInput(e.target.value)}
                  />
                </div>
              </div>
              <div className="field">
                <label htmlFor="hud-opacity">Overlay Opacity ({hudOpacity}%)</label>
                <input
                  id="hud-opacity"
                  type="range"
                  min={45}
                  max={100}
                  value={hudOpacity}
                  onChange={(e) => setHudOpacity(Number(e.target.value))}
                />
              </div>
              <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center" }}>
                <span className="metric-sub">
                  Towns &amp; FM auto-pause automatically. Settings persist in local SQLite.
                </span>
                <button id="btn-save-session" type="submit" className="btn active">
                  Apply Session
                </button>
              </div>
            </form>
          )}
        </section>
      )}

      <footer className="footer-note tabular">
        <span>Maple Classic Meter (MCM) v0.1.0 · Screen-only · Zero Tesseract</span>
        <span>{runtimeLabel}</span>
      </footer>
    </main>
  );
}
