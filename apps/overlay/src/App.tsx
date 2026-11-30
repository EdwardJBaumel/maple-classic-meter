import { useEffect, useRef, useState } from "react";
import { Sparkline } from "./components/Sparkline";
import { DEFAULT_KEYBINDS, isTauriRuntime, overlayApi } from "./lib/bridge";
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
  CharacterSummary,
  CompletedRun,
  CritRecoveryInput,
  DiagnosticLogEntry,
  ErrorCodeSpec,
  HitCalcResult,
  HudMode,
  HudPlugin,
  KeybindMap,
  KeybindProfile,
  MapBuddyResponse,
  MarketWatchItem,
  ParsedItemTooltip,
  PersistedSettings,
  PopBrowserBookmark,
  PotionLoadoutInput,
  PricerSiteId,
  QuestScanMode,
  QueuedTelemetryRecord,
  SafeSellItem,
  SessionSettingsInput,
  SessionSnapshot,
  SkillBenefitsInput,
  TelemetryConsent,
  VitalsEvent,
} from "./types";

type DrawerTab =
  | "potions"
  | "economics"
  | "keybinds"
  | "log"
  | "session"
  | "privacy"
  | "errors"
  | "inspector";
type ClassBranch = "warrior" | "bowman" | "mage" | "thief";
type MapBuddySubTab = "for-you" | "search" | "quests" | "safe-sell" | "pricer" | "market";
type QuestFilterMode = "all" | "in-progress" | "available" | "completed";

interface MeowPotionPreset {
  name: string;
  restore: number;
  price: number;
  isPercent?: boolean;
}

/** Verified MapleStory Classic World HP consumables from MeowDB (`meowdb.com/msclassic`). */
const MEOWDB_HP_POTIONS: MeowPotionPreset[] = [
  { name: "Meat", restore: 160, price: 80 },
  { name: "Apple", restore: 40, price: 20 },
  { name: "Egg", restore: 60, price: 30 },
  { name: "Red Potion", restore: 100, price: 50 },
  { name: "Orange Potion", restore: 250, price: 150 },
  { name: "White Potion", restore: 500, price: 350 },
  { name: "Unagi", restore: 1000, price: 1000 },
  { name: "Melting Cheese", restore: 2000, price: 2000 },
  { name: "Reindeer Milk", restore: 2500, price: 2500 },
];

/** Verified MapleStory Classic World MP consumables from MeowDB (`meowdb.com/msclassic`). */
const MEOWDB_MP_POTIONS: MeowPotionPreset[] = [
  { name: "Lemon", restore: 150, price: 150 },
  { name: "Blue Potion", restore: 200, price: 220 },
  { name: "Pure Water", restore: 800, price: 1120 },
  { name: "Sunrise Dew", restore: 2000, price: 3000 },
  { name: "Mana Elixir", restore: 50, price: 620, isPercent: true },
];

/**
 * Verified MapleStory Classic World shop throwing star recharge costs from MeowDB (`meowdb.com/msclassic`).
 * Lucky Seven consumes 2 stars per cast (`mesosPerCast = 2 * mesoPerStar`).
 */
const MEOWDB_STAR_PRESETS: { label: string; mesosPerCast: number; note: string }[] = [
  { label: "Subi (0.6m)", mesosPerCast: 0.6, note: "0.3m/star · 150m per 500" },
  { label: "Kumbi (1.2m)", mesosPerCast: 1.2, note: "0.6m/star · 420m per 700" },
  { label: "Tobi (1.4m)", mesosPerCast: 1.4, note: "0.7m/star · 700m per 1000" },
  { label: "Ilbi (1.8m)", mesosPerCast: 1.8, note: "0.9m/star · 720m per 800" },
  { label: "Custom (33m)", mesosPerCast: 33, note: "User custom meso/cast" },
];

const BRANCH_SUBCLASSES: Record<ClassBranch, string[]> = {
  warrior: ["Fighter", "Page", "Spearman"],
  bowman: ["Hunter", "Crossbowman"],
  mage: ["Cleric", "Wizard (I/L)", "Wizard (F/P)"],
  thief: ["Assassin", "Bandit"],
};

const CLASSIC_CLASSES = [
  "Assassin",
  "Bandit",
  "Fighter",
  "Page",
  "Spearman",
  "Hunter",
  "Crossbowman",
  "Cleric",
  "Wizard (I/L)",
  "Wizard (F/P)",
  "Beginner",
];

interface BuffPreset {
  id: string;
  label: string;
  durationSecs: number;
  category: string;
  bindSlot?: keyof KeybindMap;
}

const CLASSIC_BUFF_TIMERS: BuffPreset[] = [
  { id: "crit_rec_cd", label: "Crit / Nimble CD", durationSecs: 30, category: "Thief Lockout" },
  {
    id: "mana_elixir_cd",
    label: "Mana Elixir CD",
    durationSecs: 30,
    category: "Potion CD",
    bindSlot: "mana_elixir",
  },
  { id: "haste", label: "Haste", durationSecs: 200, category: "Thief", bindSlot: "haste" },
  {
    id: "booster",
    label: "Weapon Booster",
    durationSecs: 200,
    category: "All 2nd Job",
    bindSlot: "booster",
  },
  {
    id: "soul_arrow",
    label: "Soul Arrow",
    durationSecs: 300,
    category: "Bowman",
    bindSlot: "soul_arrow",
  },
  {
    id: "magic_guard",
    label: "Magic Guard",
    durationSecs: 300,
    category: "Magician",
    bindSlot: "magic_guard",
  },
  {
    id: "meditation",
    label: "Meditation",
    durationSecs: 200,
    category: "Wizard",
    bindSlot: "meditation",
  },
  {
    id: "bless",
    label: "Bless / Invincible",
    durationSecs: 200,
    category: "Cleric",
    bindSlot: "bless",
  },
  {
    id: "rage",
    label: "Rage / Iron Body",
    durationSecs: 160,
    category: "Warrior",
    bindSlot: "rage",
  },
];

const KEYBIND_SLOTS: { key: keyof KeybindMap; label: string; group: string }[] = [
  { key: "inventory", label: "Inventory", group: "UI Windows" },
  { key: "world_map", label: "World Map", group: "UI Windows" },
  { key: "equip", label: "Equip", group: "UI Windows" },
  { key: "stats", label: "Ability / Stats", group: "UI Windows" },
  { key: "skills", label: "Skill Book", group: "UI Windows" },
  { key: "key_config", label: "Key Config", group: "UI Windows" },
  { key: "hp_potion", label: "HP Potion", group: "Combat & Pots" },
  { key: "mp_potion", label: "Mana Potion", group: "Combat & Pots" },
  { key: "mana_elixir", label: "Mana Elixir", group: "Combat & Pots" },
  { key: "primary_attack", label: "Attack", group: "Combat & Pots" },
  { key: "jump", label: "Jump", group: "Combat & Pots" },
  { key: "pickup", label: "Loot / Pickup", group: "Combat & Pots" },
  { key: "haste", label: "Haste", group: "Class Buffs" },
  { key: "booster", label: "Booster", group: "Class Buffs" },
  { key: "soul_arrow", label: "Soul Arrow", group: "Class Buffs" },
  { key: "magic_guard", label: "Magic Guard", group: "Class Buffs" },
  { key: "meditation", label: "Meditation", group: "Class Buffs" },
  { key: "bless", label: "Bless", group: "Class Buffs" },
  { key: "rage", label: "Rage", group: "Class Buffs" },
];

function formatKeyEventLabel(key: string): string {
  if (key === " ") return "Space";
  if (key === "Control") return "Ctrl";
  if (key === "PageUp") return "PgUp";
  if (key === "PageDown") return "PgDn";
  if (key === "Insert") return "Ins";
  if (key === "Delete") return "Del";
  if (key === "Escape") return "Esc";
  if (key.length === 1) return key.toUpperCase();
  return key;
}

function branchForClass(className: string): ClassBranch {
  const c = className.toLowerCase();
  if (
    c.includes("fighter") ||
    c.includes("page") ||
    c.includes("spearman") ||
    c.includes("warrior")
  ) {
    return "warrior";
  }
  if (
    c.includes("hunter") ||
    c.includes("crossbow") ||
    c.includes("bow") ||
    c.includes("sniper") ||
    c.includes("ranger")
  ) {
    return "bowman";
  }
  if (
    c.includes("cleric") ||
    c.includes("priest") ||
    c.includes("wizard") ||
    c.includes("mage")
  ) {
    return "mage";
  }
  return "thief";
}

function numOrZero(raw: string): number {
  if (raw.trim() === "") return 0;
  const n = Number(raw);
  return Number.isFinite(n) ? Math.max(0, n) : 0;
}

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

function calcClientHitPct(
  playerLv: number,
  playerAcc: number,
  mobLv: number,
  mobAvoid: number,
  isMage: boolean
): number {
  if (isMage || mobAvoid <= 0) return 100;
  const diff = Math.max(0, mobLv - playerLv);
  const acc100 = mobAvoid * (55.0 / 15.0 + (2.0 * diff) / 15.0);
  const acc0 = acc100 * (18.0 / 55.0);
  if (playerAcc >= acc100) return 100;
  if (playerAcc <= acc0) return 0;
  return Math.min(100, Math.max(0, ((playerAcc - acc0) / (acc100 - acc0)) * 100));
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
      label: `Skill Recovery (+${ev.SkillHeal.delta} HP, ${ev.SkillHeal.pct_of_max.toFixed(1)}%)`,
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
  const [plugin, setPlugin] = useState<HudPlugin>("grind");
  const [devMode, setDevMode] = useState<boolean>(false);
  const [classicTheme, setClassicTheme] = useState<boolean>(true);
  const [tab, setTab] = useState<DrawerTab>("potions");
  const [snap, setSnap] = useState<SessionSnapshot | null>(null);
  const [history, setHistory] = useState<CompletedRun[]>([]);
  const [csvStatus, setCsvStatus] = useState<string>("");
  const [wasmReady, setWasmReady] = useState<boolean>(false);
  const [capturingScreen, setCapturingScreen] = useState<boolean>(false);
  const [captureError, setCaptureError] = useState<string>("");
  const [selfTest, setSelfTest] = useState<ReplaySelfTestReport | null>(null);
  const [pngInspect, setPngInspect] = useState<PngInspectResult | null>(null);
  const captureRef = useRef<ScreenCaptureController | null>(null);
  const modeRef = useRef<HudMode>("expanded");
  const lastSkillHealsRef = useRef<number>(0);
  const lastWorldMapRef = useRef<boolean>(false);
  const lastCharRef = useRef<string>("Default");

  const [activeCharacter, setActiveCharacter] = useState<string>("Default");
  const [characters, setCharacters] = useState<CharacterSummary[]>([]);
  const [showCharDrawer, setShowCharDrawer] = useState<boolean>(false);
  const [newCharInput, setNewCharInput] = useState<string>("");
  const [clickThrough, setClickThrough] = useState<boolean>(false);
  const [hotkeysEnabled, setHotkeysEnabled] = useState<boolean>(true);
  const [webOverlayOpen, setWebOverlayOpen] = useState<boolean>(false);
  const [webOverlayNotice, setWebOverlayNotice] = useState<string>("");

  const [marketWatches, setMarketWatches] = useState<MarketWatchItem[]>([]);
  const [marketItemInput, setMarketItemInput] = useState<string>("");
  const [marketKindInput, setMarketKindInput] = useState<"buy_below" | "sell_above">("buy_below");
  const [marketTargetInput, setMarketTargetInput] = useState<number>(5_000_000);
  const [marketUrlInput, setMarketUrlInput] = useState<string>(
    "https://meowdb.com/msclassic/market"
  );
  const [marketNotesInput, setMarketNotesInput] = useState<string>("");
  const [marketPasteInput, setMarketPasteInput] = useState<string>("");
  const [marketScanNotice, setMarketScanNotice] = useState<string>("");

  // Pop-Browser Hubs, Hover Tooltip Auto-Pricer & Structured MCM-* Error Logs
  const [preferredPricerSite, setPreferredPricerSite] = useState<PricerSiteId>("mesowatch");
  const [popBookmarks, setPopBookmarks] = useState<PopBrowserBookmark[]>([
    { label: "MesoWatch", url: "https://maplestory.watch/" },
    { label: "Meso.watch", url: "https://meso.watch/" },
    { label: "MeowDB", url: "https://meowdb.com/msclassic/" },
    { label: "Cozy Market", url: "https://cozy.markets/" },
  ]);
  const [newBookmarkLabel, setNewBookmarkLabel] = useState<string>("");
  const [newBookmarkUrl, setNewBookmarkUrl] = useState<string>("");
  const [pricedItem, setPricedItem] = useState<ParsedItemTooltip | null>(null);
  const [pricerStatus, setPricerStatus] = useState<string>("");
  const [manualItemInput, setManualItemInput] = useState<string>("");
  const [diagLogs, setDiagLogs] = useState<DiagnosticLogEntry[]>([]);
  const [errorCatalog, setErrorCatalog] = useState<ErrorCodeSpec[]>([]);
  const [logFilePath, setLogFilePath] = useState<string>("");

  const [potionForm, setPotionForm] = useState<PotionLoadoutInput>({
    hp_potion_name: "Meat",
    hp_restore: 160,
    hp_price_mesos: 80,
    mp_potion_name: "Lemon",
    mp_restore: 150,
    mp_is_percent: false,
    mp_restore_pct: 50,
    mp_price_mesos: 150,
  });

  const [ammoForm, setAmmoForm] = useState<AmmoConfigInput>({
    enabled: false,
    skill_name: "Lucky Seven",
    mp_per_cast: 16,
    mesos_per_cast: 33,
    refund_rate: 0.25,
  });
  const [critForm, setCritForm] = useState<CritRecoveryInput>({
    enabled: true,
    crit_chance: 0.2,
    hits_per_cast: 2,
    proc_chance: 1.0,
    avg_heal_hp: 250,
    use_expected_offset_credit: false,
  });
  const [skillForm, setSkillForm] = useState<SkillBenefitsInput>({
    crit_damage_mult: 1.0,
    drain_hp_per_cast: 0,
    mp_eater_enabled: false,
    mp_eater_max_restore: 0,
    cleric_heal_enabled: false,
    magic_guard_enabled: false,
    improved_hp_recovery_bonus_pct: 0,
    improved_mp_recovery_bonus_pct: 0,
    improved_mp_recovery_bonus: 0,
    soul_arrow_enabled: false,
    nimble_recovery_enabled: false,
    basic_attacks_per_min: 0,
  });
  const [econBranch, setEconBranch] = useState<ClassBranch>("thief");
  const [sessionForm, setSessionForm] = useState<SessionSettingsInput>({
    class_name: "Assassin",
    party_size: 1,
    auto_detect_party: true,
    no_reset_on_map_change: false,
    idle_pause_ms: 15_000,
    hud_opacity: 100,
    classic_theme: true,
    dock_to_game: false,
    auto_hide_on_blur: false,
    auto_open_world_map: false,
    buff_alert_enabled: true,
  });
  const [mapInput, setMapInput] = useState<string>("");
  const [hudOpacity, setHudOpacity] = useState<number>(100);
  const [saveNotice, setSaveNotice] = useState<string>("");
  const [saveError, setSaveError] = useState<string>("");
  const [snapshotNotice, setSnapshotNotice] = useState<string>("");
  const [questScanNotice, setQuestScanNotice] = useState<string>("");
  const [showGrindTutorial, setShowGrindTutorial] = useState<boolean>(true);
  const [showQuestTutorial, setShowQuestTutorial] = useState<boolean>(true);
  const [showTimersTutorial, setShowTimersTutorial] = useState<boolean>(true);
  const [questFilter, setQuestFilter] = useState<QuestFilterMode>("all");

  // RuneLite QoL Plugins state (Map Buddy + Safe Sell combined)
  const [buddyQuery, setBuddyQuery] = useState<string>("");
  const [buddySubTab, setBuddySubTab] = useState<MapBuddySubTab>("for-you");
  const [buddyData, setBuddyData] = useState<MapBuddyResponse | null>(null);
  const [safeSellItems, setSafeSellItems] = useState<SafeSellItem[]>([]);
  const [activeTimers, setActiveTimers] = useState<Record<string, number>>({});
  const [nowSec, setNowSec] = useState<number>(() => Math.floor(Date.now() / 1000));
  const [hitPlayerAcc, setHitPlayerAcc] = useState<number>(85);
  const [spotAvgDamage, setSpotAvgDamage] = useState<number>(650);
  const [hitMobName, setHitMobName] = useState<string>("Wraith");
  const [hitMobLv, setHitMobLv] = useState<number>(48);
  const [hitMobAvoid, setHitMobAvoid] = useState<number>(22);
  const [hitResult, setHitResult] = useState<HitCalcResult | null>(null);

  // SQLite Keybind Profiles & Key Config OCR state
  const [keybindProfiles, setKeybindProfiles] = useState<KeybindProfile[]>([]);
  const [profileNameInput, setProfileNameInput] = useState<string>("Default Classic");
  const [keybindForm, setKeybindForm] = useState<KeybindMap>({ ...DEFAULT_KEYBINDS });
  const [listeningSlot, setListeningSlot] = useState<keyof KeybindMap | null>(null);
  const [keyScanStatus, setKeyScanStatus] = useState<string>("");

  // Granular Opt-In Player Telemetry state
  const [telemetryConsent, setTelemetryConsent] = useState<TelemetryConsent>({
    anonymous_client_id: "anon-local",
    opt_in_exp_rates: false,
    opt_in_economy: false,
    opt_in_drops_etcs: false,
    opt_in_build_keybinds: false,
    opt_in_parser_diagnostics: false,
    ingest_endpoint: "",
  });
  const [telemetryPreview, setTelemetryPreview] = useState<Record<string, unknown> | null>(null);
  const [telemetryOutbox, setTelemetryOutbox] = useState<QueuedTelemetryRecord[]>([]);

  const switchMode = (next: HudMode) => {
    modeRef.current = next;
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
      setPlugin("grind");
      setTab("inspector");
    } else if (tab === "inspector") {
      setTab("potions");
    }
    try {
      await overlayApi.setDevMode(next);
    } catch {
      // Ignore if unavailable
    }
  };

  const applySavedSettings = (saved: PersistedSettings, updateWindowMode = false) => {
    setAmmoForm(saved.ammo);
    setCritForm(saved.crit_recovery);
    setSkillForm({
      crit_damage_mult: saved.skill_benefits.crit_damage_mult ?? 1.0,
      drain_hp_per_cast: saved.skill_benefits.drain_hp_per_cast ?? 0,
      mp_eater_enabled: saved.skill_benefits.mp_eater_enabled ?? false,
      mp_eater_max_restore: saved.skill_benefits.mp_eater_max_restore ?? 0,
      cleric_heal_enabled: saved.skill_benefits.cleric_heal_enabled ?? false,
      magic_guard_enabled: saved.skill_benefits.magic_guard_enabled ?? false,
      improved_hp_recovery_bonus_pct: saved.skill_benefits.improved_hp_recovery_bonus_pct ?? 0,
      improved_mp_recovery_bonus_pct: saved.skill_benefits.improved_mp_recovery_bonus_pct ?? 0,
      improved_mp_recovery_bonus: saved.skill_benefits.improved_mp_recovery_bonus ?? 0,
      soul_arrow_enabled: saved.skill_benefits.soul_arrow_enabled ?? false,
      nimble_recovery_enabled: saved.skill_benefits.nimble_recovery_enabled ?? false,
      basic_attacks_per_min: saved.skill_benefits.basic_attacks_per_min ?? 0,
    });
    if (saved.potion_loadout) {
      setPotionForm(saved.potion_loadout);
    }
    const useClassic = saved.classic_theme ?? true;
    setClassicTheme(useClassic);
    setSessionForm({
      class_name: saved.class_name,
      party_size: saved.party_size,
      auto_detect_party: saved.auto_detect_party,
      no_reset_on_map_change: saved.no_reset_on_map_change,
      idle_pause_ms: saved.idle_pause_ms,
      hud_opacity: saved.hud_opacity,
      classic_theme: useClassic,
      dock_to_game: saved.dock_to_game ?? false,
      auto_hide_on_blur: saved.auto_hide_on_blur ?? false,
      auto_open_world_map: saved.auto_open_world_map ?? false,
      buff_alert_enabled: saved.buff_alert_enabled ?? true,
    });
    setEconBranch(branchForClass(saved.class_name));
    setHudOpacity(saved.hud_opacity || 100);
    if (saved.active_character) {
      lastCharRef.current = saved.active_character;
      setActiveCharacter(saved.active_character);
    }
    if (saved.hotkeys_enabled !== undefined) {
      setHotkeysEnabled(saved.hotkeys_enabled);
    }
    if (saved.preferred_pricer_site) {
      setPreferredPricerSite(saved.preferred_pricer_site);
    }
    if (saved.pop_browser_bookmarks && saved.pop_browser_bookmarks.length > 0) {
      setPopBookmarks(saved.pop_browser_bookmarks);
    }
    if (updateWindowMode && saved.hud_mode) {
      modeRef.current = saved.hud_mode;
      setMode(saved.hud_mode);
    }
    if (updateWindowMode && saved.dev_mode) {
      setDevMode(true);
      setTab("inspector");
    }
    if (saved.telemetry_consent) {
      setTelemetryConsent(saved.telemetry_consent);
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
        applySavedSettings(saved, true);
      } catch {
        // Fallback to defaults if settings unavailable
      }
      const [runs, buddy, safeItems, kbProfiles, outbox, preview, chars, watches, logs, catalog, lp] =
        await Promise.all([
          overlayApi.listHistory(),
          overlayApi.searchMapBuddy(""),
          overlayApi.getSafeSellItems(),
          overlayApi.listKeybindProfiles(),
          overlayApi.listTelemetryOutbox(),
          overlayApi.previewTelemetryPayload(),
          overlayApi.listCharacters(),
          overlayApi.listMarketWatches(),
          overlayApi.listDiagnosticLogs(),
          overlayApi.getErrorCatalog(),
          overlayApi.getLogFilePath(),
        ]);
      if (active) {
        setHistory(isTauriRuntime() ? runs : loadBrowserHistory(runs));
        setBuddyData(buddy);
        setSafeSellItems(safeItems);
        setKeybindProfiles(kbProfiles);
        const activeProf = kbProfiles.find((p) => p.is_active) ?? kbProfiles[0];
        if (activeProf) {
          setProfileNameInput(activeProf.profile_name);
          setKeybindForm(activeProf.bindings);
        }
        setTelemetryOutbox(outbox);
        setTelemetryPreview(preview);
        setCharacters(chars);
        setMarketWatches(watches);
        setDiagLogs(logs);
        setErrorCatalog(catalog);
        setLogFilePath(lp);
      }
    };
    void hydrate();

    return () => {
      active = false;
      captureRef.current?.stop();
    };
  }, []);

  // Persist user-resized window dimensions per HUD mode (debounced 400ms)
  useEffect(() => {
    let timer: number | undefined;
    const onResize = () => {
      if (timer) window.clearTimeout(timer);
      timer = window.setTimeout(() => {
        void overlayApi.saveWindowSize(modeRef.current, window.innerWidth, window.innerHeight);
      }, 400);
    };
    window.addEventListener("resize", onResize);
    return () => {
      if (timer) window.clearTimeout(timer);
      window.removeEventListener("resize", onResize);
    };
  }, []);

  // Live 1s poll + auto-docking + auto-trigger 30s Crit/Nimble cooldown timer
  useEffect(() => {
    if (capturingScreen) return;
    let active = true;
    const poll = async () => {
      const next = await overlayApi.getSnapshot();
      if (!active) return;
      setSnap(next);
      setNowSec(Math.floor(Date.now() / 1000));
      if (next.click_through !== undefined) {
        setClickThrough(next.click_through);
      }
      if (next.active_hud_mode && next.active_hud_mode !== modeRef.current) {
        modeRef.current = next.active_hud_mode;
        setMode(next.active_hud_mode);
      }
      const nextChar = next.character_name || "Default";
      if (nextChar.toLowerCase() !== lastCharRef.current.toLowerCase()) {
        lastCharRef.current = nextChar;
        setActiveCharacter(nextChar);
        const [saved, safeItems, buddy, chars, kbs] = await Promise.all([
          overlayApi.getSettings(),
          overlayApi.getSafeSellItems(),
          overlayApi.searchMapBuddy(""),
          overlayApi.listCharacters(),
          overlayApi.listKeybindProfiles(),
        ]);
        if (active) {
          applySavedSettings(saved, false);
          setSafeSellItems(safeItems);
          setBuddyData(buddy);
          setCharacters(chars);
          setKeybindProfiles(kbs);
          const activeProf = kbs.find((p) => p.is_active) ?? kbs[0];
          if (activeProf) {
            setProfileNameInput(activeProf.profile_name);
            setKeybindForm(activeProf.bindings);
          }
        }
      }

      const heals = next.economics.skill_heals_detected;
      if (heals > lastSkillHealsRef.current && lastSkillHealsRef.current > 0) {
        setActiveTimers((prev) => ({
          ...prev,
          crit_rec_cd: Math.floor(Date.now() / 1000) + 30,
        }));
      }
      lastSkillHealsRef.current = heals;

      const wmOpen = Boolean(next.diagnostics?.world_map_open);
      if (wmOpen && !lastWorldMapRef.current && sessionForm.auto_open_world_map) {
        if (modeRef.current !== "expanded") {
          switchMode("expanded");
        }
        setPlugin("map-buddy");
      }
      lastWorldMapRef.current = wmOpen;

      if (sessionForm.dock_to_game || sessionForm.auto_hide_on_blur) {
        void overlayApi.syncWindowDocking();
      }
    };
    void poll();
    const id = window.setInterval(() => {
      void poll();
    }, 1000);
    return () => {
      active = false;
      window.clearInterval(id);
    };
  }, [capturingScreen, sessionForm.dock_to_game, sessionForm.auto_hide_on_blur]);

  // Refresh Map Buddy when query, mode, or map changes (also feeds Card mode spot strip)
  useEffect(() => {
    if (mode !== "card" && plugin !== "map-buddy" && plugin !== "timers") return;
    let active = true;
    void overlayApi.searchMapBuddy(buddyQuery).then((res) => {
      if (active) setBuddyData(res);
    });
    return () => {
      active = false;
    };
  }, [mode, plugin, buddyQuery, snap?.map_name, snap?.level, snap?.class_name]);

  // Recompute 100% Hit Accuracy calculator
  useEffect(() => {
    let active = true;
    const lv = snap?.level ?? 49;
    void overlayApi.calcHitRate(lv, hitPlayerAcc, hitMobLv, hitMobAvoid).then((res) => {
      if (active) setHitResult(res);
    });
    return () => {
      active = false;
    };
  }, [snap?.level, hitPlayerAcc, hitMobLv, hitMobAvoid]);

  // Scoped in-window listener ONLY when user clicks a keybind slot button to bind a key
  useEffect(() => {
    if (!listeningSlot) return;
    const onKeyDown = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      const label = formatKeyEventLabel(e.key);
      setKeybindForm((prev) => ({ ...prev, [listeningSlot]: label }));
      setListeningSlot(null);
    };
    window.addEventListener("keydown", onKeyDown, true);
    return () => window.removeEventListener("keydown", onKeyDown, true);
  }, [listeningSlot]);

  // Browser-preview keyboard shortcut mirror (native exe handles global hotkeys in Rust)
  useEffect(() => {
    if (isTauriRuntime() || !hotkeysEnabled || listeningSlot) return;
    const onShortcut = (e: KeyboardEvent) => {
      if (!e.ctrlKey || !e.shiftKey) return;
      const tag = (e.target as HTMLElement | null)?.tagName?.toLowerCase();
      if (tag === "input" || tag === "textarea" || tag === "select") return;
      const k = e.key.toLowerCase();
      if (k === "l") {
        e.preventDefault();
        void overlayApi.setClickThrough(!clickThrough).then((v) => setClickThrough(v));
      } else if (k === "m") {
        e.preventDefault();
        void overlayApi.toggleWebOverlay().then((v) => setWebOverlayOpen(v));
      } else if (k === "c") {
        e.preventDefault();
        void overlayApi.scanHoveredItem(true).then(async (msg) => {
          setPricerStatus(msg);
          const pollState = await overlayApi.getLastPricedItem();
          if (pollState.item) setPricedItem(pollState.item);
          if (pollState.status) setPricerStatus(pollState.status);
          setWebOverlayOpen(true);
        });
      } else if (k === "p") {
        e.preventDefault();
        void overlayApi.togglePause().then((s) => setSnap(s));
      } else if (k === "r") {
        e.preventDefault();
        void overlayApi.resetSession().then(async (s) => {
          setSnap(s);
          setHistory(await overlayApi.listHistory());
        });
      } else if (k === "v") {
        e.preventDefault();
        const order: HudMode[] = ["expanded", "card", "bar", "mini"];
        const nextMode = order[(order.indexOf(modeRef.current) + 1) % order.length];
        switchMode(nextMode);
      }
    };
    window.addEventListener("keydown", onShortcut);
    return () => window.removeEventListener("keydown", onShortcut);
  }, [hotkeysEnabled, listeningSlot, clickThrough]);

  if (!snap) {
    return (
      <main className={`app-shell ${classicTheme ? "theme-classic" : ""}`}>
        <div className="panel">Initializing Maple Classic Meter capture engine...</div>
      </main>
    );
  }

  const isRunning = snap.state === "Running";
  const actionLabel =
    snap.state === "Running" ? "Pause" : snap.state === "Idle" ? "Start" : "Resume";
  const netClass = snap.net_mesos_per_hr >= 0 ? "positive" : "negative";
  const hpPct = snap.hp_max > 0 ? Math.min(100, (snap.hp / snap.hp_max) * 100) : 0;
  const mpPct = snap.mp_max > 0 ? Math.min(100, (snap.mp / snap.mp_max) * 100) : 0;

  const hpCostPerHr = snap.hp_potion_cost_per_hr ?? 0;
  const mpCostPerHr = snap.mp_potion_cost_per_hr ?? 0;
  const effHpHeal = Math.max(
    1,
    Math.round(
      potionForm.hp_restore * (1 + Math.max(0, skillForm.improved_hp_recovery_bonus_pct) / 100)
    )
  );
  const effMpHeal = potionForm.mp_is_percent
    ? Math.max(1, Math.round(((snap.mp_max || 800) * potionForm.mp_restore_pct) / 100))
    : Math.max(
        1,
        Math.round(
          potionForm.mp_restore *
            (1 + Math.max(0, skillForm.improved_mp_recovery_bonus_pct) / 100)
        )
      );
  const liveMesoPerHp = snap.mesos_per_hp ?? potionForm.hp_price_mesos / effHpHeal;
  const liveMesoPerMp = snap.mesos_per_mp ?? potionForm.mp_price_mesos / effMpHeal;

  const flashSaved = (msg: string) => {
    setSaveError("");
    setSaveNotice(msg);
    window.setTimeout(() => setSaveNotice(""), 3200);
  };

  const flashError = (err: unknown) => {
    const msg = err instanceof Error ? err.message : String(err);
    setSaveNotice("");
    setSaveError(`Save error: ${msg}`);
  };

  const handleTogglePause = async () => {
    if (capturingScreen && captureRef.current) {
      await captureRef.current.togglePause();
      return;
    }
    setSnap(await overlayApi.togglePause());
  };

  const handleSaveRunNow = async () => {
    try {
      const runs = await overlayApi.saveRunToDb();
      setHistory(runs);
      flashSaved(`Saved Run (#${runs.length})`);
    } catch (err) {
      flashError(err);
    }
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

  const handleSavePotions = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      setSnap(await overlayApi.updatePotionLoadout(potionForm));
      flashSaved("✓ Saved Potions to SQLite");
    } catch (err) {
      flashError(err);
    }
  };

  const handleSaveAmmo = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      if (capturingScreen && captureRef.current) {
        await captureRef.current.updateAmmo(ammoForm);
        flashSaved("✓ Applied");
        return;
      }
      const isClericClass = sessionForm.class_name.toLowerCase().includes("cleric");
      const cleanSkill: SkillBenefitsInput = {
        ...skillForm,
        crit_damage_mult: 1.0,
        cleric_heal_enabled: isClericClass ? skillForm.cleric_heal_enabled : false,
        mp_eater_enabled: skillForm.mp_eater_max_restore > 0 && skillForm.mp_eater_enabled,
        basic_attacks_per_min:
          econBranch === "thief" && !sessionForm.class_name.toLowerCase().includes("bandit")
            ? skillForm.basic_attacks_per_min ?? 0
            : 0,
      };
      await overlayApi.updateSessionSettings({
        ...sessionForm,
        hud_opacity: hudOpacity,
        classic_theme: classicTheme,
      });
      await overlayApi.updatePotionLoadout(potionForm);
      await overlayApi.updateAmmo(ammoForm);
      await overlayApi.updateCriticalRecovery(critForm);
      setSnap(await overlayApi.updateSkillBenefits(cleanSkill));
      flashSaved("✓ Saved Skills to SQLite");
    } catch (err) {
      flashError(err);
    }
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
      improved_hp_recovery_bonus_pct: 0,
      improved_mp_recovery_bonus_pct: 0,
      improved_mp_recovery_bonus: 0,
      soul_arrow_enabled: false,
      nimble_recovery_enabled: false,
      basic_attacks_per_min: 0,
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
        skill_name: "None",
        mp_per_cast: 16,
        mesos_per_cast: 0,
        refund_rate: 0,
      });
      setCritForm(zeroCrit);
      setSkillForm({
        ...zeroSkills,
        improved_hp_recovery_bonus_pct: 50,
      });
    } else if (branch === "bowman") {
      setAmmoForm({
        enabled: false,
        skill_name: "Arrow",
        mp_per_cast: 14,
        mesos_per_cast: 1,
        refund_rate: 0,
      });
      setCritForm(zeroCrit);
      setSkillForm({
        ...zeroSkills,
        soul_arrow_enabled: true,
      });
    } else if (branch === "mage") {
      const isCleric = chosenClass.toLowerCase().includes("cleric");
      setAmmoForm({
        enabled: false,
        skill_name: "None",
        mp_per_cast: 20,
        mesos_per_cast: 0,
        refund_rate: 0,
      });
      setCritForm(zeroCrit);
      setSkillForm({
        ...zeroSkills,
        cleric_heal_enabled: isCleric,
        magic_guard_enabled: true,
        improved_mp_recovery_bonus_pct: 25,
      });
    } else {
      const isBandit = chosenClass.toLowerCase().includes("bandit");
      setAmmoForm({
        enabled: false,
        skill_name: "Lucky Seven",
        mp_per_cast: 16,
        mesos_per_cast: isBandit ? 0 : 33,
        refund_rate: isBandit ? 0 : 0.25,
      });
      setCritForm(
        isBandit
          ? zeroCrit
          : {
              enabled: true,
              crit_chance: 0.2,
              hits_per_cast: 2,
              proc_chance: 1.0,
              avg_heal_hp: Math.round((snap.hp_max || 2500) * 0.1),
              use_expected_offset_credit: false,
            }
      );
      setSkillForm({
        ...zeroSkills,
        nimble_recovery_enabled: isBandit,
      });
    }
  };

  const handleSaveSession = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      let next = await overlayApi.updateSessionSettings({
        ...sessionForm,
        hud_opacity: hudOpacity,
        classic_theme: classicTheme,
      });
      if (mapInput.trim()) {
        next = await overlayApi.setMapName(mapInput.trim());
        setMapInput("");
        setHistory(await overlayApi.listHistory());
      }
      setSnap(next);
      flashSaved("✓ Saved Session to SQLite");
    } catch (err) {
      flashError(err);
    }
  };

  const handleToggleAutoWorldMap = async () => {
    const nextVal = !sessionForm.auto_open_world_map;
    const updatedForm = {
      ...sessionForm,
      auto_open_world_map: nextVal,
      hud_opacity: hudOpacity,
      classic_theme: classicTheme,
    };
    setSessionForm(updatedForm);
    try {
      setSnap(await overlayApi.updateSessionSettings(updatedForm));
      flashSaved(nextVal ? "Auto World Map: ON" : "Auto World Map: OFF");
    } catch (err) {
      flashError(err);
    }
  };

  const handleScanQuestWindow = async (scanMode: QuestScanMode) => {
    try {
      const msg = await overlayApi.scanQuestWindow(scanMode);
      setQuestScanNotice(msg);
      if (!isTauriRuntime()) {
        const rep = await overlayApi.getLastQuestScan();
        if (rep) {
          setQuestScanNotice(rep.message);
        }
        setSafeSellItems(await overlayApi.getSafeSellItems());
        setBuddyData(await overlayApi.searchMapBuddy(buddyQuery));
        flashSaved(
          scanMode === "completed"
            ? "✓ Synced Completed Quests"
            : "✓ Synced Active Quests"
        );
        return;
      }
      window.setTimeout(async () => {
        const rep = await overlayApi.getLastQuestScan();
        setSafeSellItems(await overlayApi.getSafeSellItems());
        setBuddyData(await overlayApi.searchMapBuddy(buddyQuery));
        if (rep) {
          setQuestScanNotice(rep.message);
          if (rep.newly_added_count > 0) {
            flashSaved(`✓ +${rep.newly_added_count} Quest(s) Saved to SQLite`);
          }
        }
      }, 1400);
    } catch (err) {
      flashError(err);
    }
  };

  const handleToggleQuest = async (questId: string) => {
    const updated = await overlayApi.toggleQuestCompleted(questId);
    setSafeSellItems(updated);
    setBuddyData(await overlayApi.searchMapBuddy(buddyQuery));
  };

  const handleToggleQuestInProgress = async (questId: string) => {
    await overlayApi.toggleQuestInProgress(questId);
    setBuddyData(await overlayApi.searchMapBuddy(buddyQuery));
  };

  const handleClearSyncedQuests = async () => {
    const updated = await overlayApi.clearSyncedQuests();
    setSafeSellItems(updated);
    setBuddyData(await overlayApi.searchMapBuddy(buddyQuery));
    setQuestScanNotice("Cleared synced Completed & In-Progress quests.");
  };

  const handleSaveKeybinds = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const list = await overlayApi.saveKeybindProfile(
        profileNameInput,
        sessionForm.class_name,
        true,
        keybindForm
      );
      setKeybindProfiles(list);
      flashSaved("✓ Saved Keybinds to SQLite");
    } catch (err) {
      flashError(err);
    }
  };

  const handleSelectKeybindProfile = async (id: number) => {
    const list = await overlayApi.activateKeybindProfile(id);
    setKeybindProfiles(list);
    const activeProf = list.find((p) => p.is_active) ?? list[0];
    if (activeProf) {
      setProfileNameInput(activeProf.profile_name);
      setKeybindForm(activeProf.bindings);
    }
  };

  const handleDeleteKeybindProfile = async (id: number) => {
    const list = await overlayApi.deleteKeybindProfile(id);
    setKeybindProfiles(list);
    const activeProf = list.find((p) => p.is_active) ?? list[0];
    if (activeProf) {
      setProfileNameInput(activeProf.profile_name);
      setKeybindForm(activeProf.bindings);
    }
  };

  const handleScanKeyConfig = async () => {
    const msg = await overlayApi.scanKeyConfig();
    setKeyScanStatus(msg);
    if (isTauriRuntime()) {
      window.setTimeout(async () => {
        const rep = await overlayApi.getLastKeyScan();
        const list = await overlayApi.listKeybindProfiles();
        setKeybindProfiles(list);
        const activeProf = list.find((p) => p.is_active) ?? list[0];
        if (activeProf) {
          setKeybindForm(activeProf.bindings);
        }
        if (rep) {
          setKeyScanStatus(rep.message);
        }
      }, 1400);
    }
  };

  const handleSaveTelemetryConsent = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const updated = await overlayApi.updateTelemetryConsent({
        opt_in_exp_rates: telemetryConsent.opt_in_exp_rates,
        opt_in_economy: telemetryConsent.opt_in_economy,
        opt_in_drops_etcs: telemetryConsent.opt_in_drops_etcs,
        opt_in_build_keybinds: telemetryConsent.opt_in_build_keybinds,
        opt_in_parser_diagnostics: telemetryConsent.opt_in_parser_diagnostics,
        ingest_endpoint: telemetryConsent.ingest_endpoint,
      });
      setTelemetryConsent(updated);
      setTelemetryPreview(await overlayApi.previewTelemetryPayload());
      setTelemetryOutbox(await overlayApi.listTelemetryOutbox());
      flashSaved("✓ Saved Opt-In to SQLite");
    } catch (err) {
      flashError(err);
    }
  };

  const handleRotateAnonId = async () => {
    const updated = await overlayApi.rotateAnonymousId();
    setTelemetryConsent(updated);
    setTelemetryPreview(await overlayApi.previewTelemetryPayload());
  };

  const handleClearTelemetryQueue = async () => {
    await overlayApi.clearTelemetryOutbox();
    setTelemetryOutbox([]);
  };

  const triggerBuffTimer = (buff: BuffPreset) => {
    const now = Math.floor(Date.now() / 1000);
    setNowSec(now);
    setActiveTimers((prev) => {
      const rem = (prev[buff.id] ?? 0) - now;
      if (rem > 0) {
        const copy = { ...prev };
        delete copy[buff.id];
        return copy;
      }
      return { ...prev, [buff.id]: now + buff.durationSecs };
    });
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

  const handleToggleClickThrough = async () => {
    const next = await overlayApi.setClickThrough(!clickThrough);
    setClickThrough(next);
  };

  const handleToggleHotkeys = async (enabled: boolean) => {
    const saved = await overlayApi.setHotkeysEnabled(enabled);
    setHotkeysEnabled(saved);
    flashSaved(saved ? "Global Hotkeys: ON" : "Global Hotkeys: OFF");
  };

  const handleToggleWebOverlay = async (targetUrl?: string) => {
    try {
      const opened = await overlayApi.toggleWebOverlay(targetUrl);
      setWebOverlayOpen(opened);
      const label = targetUrl
        ? `Opened in Overlay Browser: ${targetUrl}`
        : opened
          ? "MeowDB Overlay Browser Shown (Ctrl+Shift+M to Hide)"
          : "MeowDB Overlay Browser Hidden";
      setWebOverlayNotice(label);
      window.setTimeout(() => setWebOverlayNotice(""), 3200);
    } catch (err) {
      flashError(err);
    }
  };

  const handleSwitchCharacter = async (targetName: string) => {
    const trimmed = targetName.trim();
    if (!trimmed) return;
    try {
      const nextSettings = await overlayApi.switchCharacter(trimmed);
      applySavedSettings(nextSettings, false);
      const [nextSnap, safeItems, buddy, chars, kbs, runs] = await Promise.all([
        overlayApi.getSnapshot(),
        overlayApi.getSafeSellItems(),
        overlayApi.searchMapBuddy(buddyQuery),
        overlayApi.listCharacters(),
        overlayApi.listKeybindProfiles(),
        overlayApi.listHistory(),
      ]);
      setSnap(nextSnap);
      setSafeSellItems(safeItems);
      setBuddyData(buddy);
      setCharacters(chars);
      setKeybindProfiles(kbs);
      setHistory(runs);
      const activeProf = kbs.find((p) => p.is_active) ?? kbs[0];
      if (activeProf) {
        setProfileNameInput(activeProf.profile_name);
        setKeybindForm(activeProf.bindings);
      }
      setNewCharInput("");
      flashSaved(`✓ Switched Character: ${nextSettings.active_character ?? trimmed}`);
    } catch (err) {
      flashError(err);
    }
  };

  const handleDeleteCharacter = async (name: string) => {
    try {
      const chars = await overlayApi.deleteCharacter(name);
      setCharacters(chars);
    } catch (err) {
      flashError(err);
    }
  };

  const handleAddMarketWatch = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!marketItemInput.trim()) return;
    try {
      const list = await overlayApi.upsertMarketWatch({
        item_name: marketItemInput.trim(),
        watch_kind: marketKindInput,
        target_mesos: Math.max(0, Math.round(marketTargetInput)),
        market_url: marketUrlInput.trim(),
        notes: marketNotesInput.trim(),
      });
      setMarketWatches(list);
      setMarketItemInput("");
      setMarketNotesInput("");
      flashSaved("✓ Saved Market Watch to SQLite");
    } catch (err) {
      flashError(err);
    }
  };

  const handleDeleteMarketWatch = async (id: string) => {
    setMarketWatches(await overlayApi.deleteMarketWatch(id));
  };

  const handleAckMarketWatch = async (id: string) => {
    setMarketWatches(await overlayApi.ackMarketWatchAlert(id));
  };

  const handleScanMarketScreen = async () => {
    const msg = await overlayApi.scanMarketScreen();
    setMarketScanNotice(msg);
    if (!isTauriRuntime()) {
      const rep = await overlayApi.getLastMarketScan();
      if (rep) setMarketScanNotice(rep.message);
      setMarketWatches(await overlayApi.listMarketWatches());
      return;
    }
    window.setTimeout(async () => {
      const rep = await overlayApi.getLastMarketScan();
      setMarketWatches(await overlayApi.listMarketWatches());
      if (rep) setMarketScanNotice(rep.message);
    }, 1400);
  };

  const handleCheckMarketText = async () => {
    if (!marketPasteInput.trim()) return;
    const rep = await overlayApi.checkMarketText(marketPasteInput);
    setMarketScanNotice(rep.message);
    setMarketWatches(await overlayApi.listMarketWatches());
    setDiagLogs(await overlayApi.listDiagnosticLogs());
  };

  const handleScanHoveredItem = async (openBrowser = true) => {
    try {
      if (mode !== "expanded") switchMode("expanded");
      setPlugin("map-buddy");
      setBuddySubTab("pricer");
      const msg = await overlayApi.scanHoveredItem(openBrowser);
      setPricerStatus(msg);
      const refreshPricer = async () => {
        const st = await overlayApi.getLastPricedItem();
        if (st.item) {
          setPricedItem(st.item);
          if (navigator.clipboard) {
            try {
              await navigator.clipboard.writeText(st.item.canonical_name);
            } catch {
              // Clipboard permission optional
            }
          }
        }
        if (st.status) setPricerStatus(st.status);
        if (openBrowser && st.item) setWebOverlayOpen(true);
        setDiagLogs(await overlayApi.listDiagnosticLogs());
      };
      if (!isTauriRuntime()) {
        await refreshPricer();
      } else {
        window.setTimeout(() => void refreshPricer(), 1300);
      }
    } catch (err) {
      flashError(err);
    }
  };

  const handleManualPriceCheck = async (e: React.FormEvent) => {
    e.preventDefault();
    try {
      const parsed = await overlayApi.priceItemByName(manualItemInput, true);
      setPricedItem(parsed);
      setPricerStatus(
        parsed
          ? `✓ ${parsed.canonical_name} (${Math.round(parsed.match_confidence * 100)}% match)`
          : "[MCM-PRC-301] Enter a valid item name or hover tooltip text."
      );
      if (parsed) {
        setWebOverlayOpen(true);
        if (navigator.clipboard) {
          try {
            await navigator.clipboard.writeText(parsed.canonical_name);
          } catch {
            // Optional
          }
        }
      }
      setDiagLogs(await overlayApi.listDiagnosticLogs());
    } catch (err) {
      flashError(err);
    }
  };

  const handleChangePricerSite = async (site: PricerSiteId) => {
    const saved = await overlayApi.setPreferredPricerSite(site);
    setPreferredPricerSite(saved);
    flashSaved(`Default Pricer: ${saved}`);
  };

  const handleAddPopBookmark = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newBookmarkLabel.trim() || !newBookmarkUrl.trim()) return;
    const rawUrl = newBookmarkUrl.trim();
    const normUrl =
      rawUrl.startsWith("http://") || rawUrl.startsWith("https://")
        ? rawUrl
        : `https://${rawUrl}`;
    const updated = await overlayApi.savePopBrowserBookmarks([
      ...popBookmarks,
      { label: newBookmarkLabel.trim(), url: normUrl },
    ]);
    setPopBookmarks(updated);
    setNewBookmarkLabel("");
    setNewBookmarkUrl("");
  };

  const handleRemovePopBookmark = async (idx: number) => {
    const next = popBookmarks.filter((_, i) => i !== idx);
    if (next.length === 0) return;
    setPopBookmarks(await overlayApi.savePopBrowserBookmarks(next));
  };

  const handleClearDiagLogs = async () => {
    await overlayApi.clearDiagnosticLogs();
    setDiagLogs([]);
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
  const themeClass = classicTheme ? "theme-classic" : "";

  const detectedBuffs = snap.detected_buff_secs ?? [];
  const manualExpiringSecs = Object.values(activeTimers)
    .map((exp) => exp - nowSec)
    .filter((rem) => rem > 0 && rem <= 10)
    .sort((a, b) => a - b);
  const ocrSoonestSec = detectedBuffs.length > 0 ? detectedBuffs[0] : null;
  const ocrExpiringSec =
    ocrSoonestSec !== null && ocrSoonestSec <= 10 ? ocrSoonestSec : null;
  const expiringBuffSec =
    sessionForm.buff_alert_enabled === false
      ? null
      : ocrExpiringSec !== null
        ? ocrExpiringSec
        : manualExpiringSecs.length > 0
          ? manualExpiringSecs[0]
          : null;
  const hitsTaken = snap.hits_taken ?? snap.economics.hits_taken ?? 0;
  const hitsPerMin = snap.hits_per_min ?? 0;
  const totalHpLost = snap.total_hp_lost ?? snap.economics.total_hp_lost ?? 0;
  const avgDmgPerHit =
    snap.avg_damage_per_hit ?? (hitsTaken > 0 ? totalHpLost / hitsTaken : 0);
  const totalPotPerHr = hpCostPerHr + mpCostPerHr;
  const triggeredWatches = marketWatches.filter((w) => w.triggered);

  if (mode === "mini") {
    return (
      <main className={`app-shell mode-mini ${themeClass}`} style={opacityStyle}>
        <section className="mini-pill" aria-label="Mini corner pill" data-tauri-drag-region>
          <div className="mini-metrics tabular" data-tauri-drag-region>
            <span className={`status-dot ${isRunning ? "running" : "paused"}`} />
            <span style={{ color: "var(--accent-gold)" }}>{fmtRate(snap.exp_per_hr)}/h</span>
            <span className="mini-sep">·</span>
            <span>{fmtDuration(snap.time_to_level_secs)}</span>
            <span className="mini-sep">·</span>
            <span
              style={{
                color:
                  snap.net_mesos_per_hr >= 0 ? "var(--accent-emerald)" : "var(--accent-coral)",
              }}
            >
              {fmtSignedRate(snap.net_mesos_per_hr)}
            </span>
            {expiringBuffSec !== null && (
              <>
                <span className="mini-sep">·</span>
                <span style={{ color: "var(--accent-gold)", fontWeight: 700 }}>
                  ⚠ {expiringBuffSec}s
                </span>
              </>
            )}
            {clickThrough && (
              <>
                <span className="mini-sep">·</span>
                <span title="Press Ctrl+Shift+L to Unlock">🔒</span>
              </>
            )}
          </div>
          <div className="mini-hover-actions">
            <button
              id="btn-mini-pause"
              className="btn"
              onClick={handleTogglePause}
              title={`${actionLabel} session`}
            >
              {actionLabel}
            </button>
            <button
              id="btn-mini-reset"
              className="btn"
              onClick={handleReset}
              title="Reset session"
            >
              ↺
            </button>
            <button
              id="btn-mini-expand"
              className="btn"
              onClick={() => switchMode("expanded")}
              title="Expand to Full HUD"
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
      <main className={`app-shell mode-bar ${themeClass}`} style={opacityStyle}>
        <section className="bar-strip" aria-label="Compact farming bar" data-tauri-drag-region>
          <div className="bar-metrics" data-tauri-drag-region>
            <span className={`status-dot ${isRunning ? "running" : "paused"}`} />
            <div className="bar-metric">
              <span className="bar-label">LV {snap.level}</span>
              <span className="bar-value" style={{ maxWidth: 145, overflow: "hidden", textOverflow: "ellipsis", whiteSpace: "nowrap" }}>
                {snap.map_name}
              </span>
            </div>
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
                  color:
                    snap.net_mesos_per_hr >= 0 ? "var(--accent-emerald)" : "var(--accent-coral)",
                }}
              >
                {fmtSignedRate(snap.net_mesos_per_hr)}
              </span>
            </div>
            <div className="bar-metric">
              <span className="bar-label">Pots/hr</span>
              <span className="bar-value tabular" style={{ color: "var(--accent-coral)" }}>
                -{fmtRate(totalPotPerHr)}
              </span>
            </div>
            <div className="bar-metric">
              <span className="bar-label">Hits</span>
              <span className="bar-value tabular">
                {hitsTaken} ({Math.round(avgDmgPerHit)}d)
              </span>
            </div>
            {expiringBuffSec !== null && (
              <div className="bar-metric">
                <span className="bar-label" style={{ color: "var(--accent-gold)" }}>
                  Buff Alert
                </span>
                <span
                  className="bar-value tabular"
                  style={{ color: "var(--accent-gold)", fontWeight: 700 }}
                >
                  ⚠ {expiringBuffSec}s
                </span>
              </div>
            )}
            {triggeredWatches.length > 0 && (
              <div className="bar-metric">
                <span className="bar-label" style={{ color: "var(--accent-emerald)" }}>
                  Market
                </span>
                <span className="bar-value tabular" style={{ color: "var(--accent-emerald)" }}>
                  🔔 {triggeredWatches.length}
                </span>
              </div>
            )}
            {clickThrough && (
              <div className="bar-metric">
                <span className="bar-label" style={{ color: "#7cc0ff" }}>
                  Locked
                </span>
                <span className="bar-value tabular">Ctrl+Shift+L</span>
              </div>
            )}
          </div>
          <div className="controls-row">
            <button
              id="btn-meowdb-bar"
              className={`btn ${webOverlayOpen ? "active" : ""}`}
              onClick={() => void handleToggleWebOverlay()}
              title="Toggle MeowDB & Market Overlay Browser (Ctrl+Shift+M)"
            >
              MeowDB
            </button>
            <button
              id="btn-lock-bar"
              className={`btn ${clickThrough ? "active" : ""}`}
              onClick={() => void handleToggleClickThrough()}
              title="Click-Through Overlay Lock (Ctrl+Shift+L)"
            >
              Lock
            </button>
            <button id="btn-pause-bar" className="btn" onClick={handleTogglePause}>
              {actionLabel}
            </button>
            <button id="btn-save-run-bar" className="btn" onClick={handleSaveRunNow}>
              Save Run
            </button>
            <button id="btn-reset-bar" className="btn" onClick={handleReset}>
              Reset
            </button>
            {/* Biggest -> Smallest: Full, Card, Bar, Mini */}
            <button id="btn-mode-full" className="btn" onClick={() => switchMode("expanded")}>
              Full
            </button>
            <button id="btn-mode-card" className="btn" onClick={() => switchMode("card")}>
              Card
            </button>
            <button id="btn-mode-mini" className="btn" onClick={() => switchMode("mini")}>
              Mini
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
    skillForm.nimble_recovery_enabled ||
    skillForm.cleric_heal_enabled ||
    skillForm.improved_hp_recovery_bonus_pct > 0 ||
    (skillForm.mp_eater_enabled && skillForm.mp_eater_max_restore > 0);
  const econPillTone: "ok" | "idle" = econActive ? "ok" : "idle";
  const econPillLabel =
    critForm.enabled && critForm.crit_chance > 0
      ? `Skills: CritRec ${Math.round(critForm.crit_chance * 100)}%`
      : skillForm.nimble_recovery_enabled
        ? "Skills: NimbleRec"
        : skillForm.improved_hp_recovery_bonus_pct > 0
          ? `Skills: +${skillForm.improved_hp_recovery_bonus_pct}% HP`
          : ammoForm.enabled
            ? `Ammo: ${ammoForm.skill_name}`
            : "Econ: Potions";

  const mesoSynced = Boolean(diag?.meso_synced || snap.gross_mesos > 0);
  const mesoPillTone: "ok" | "warn" = mesoSynced ? "ok" : "warn";
  const mesoPillLabel = mesoSynced
    ? "Mesos: Synced"
    : `Mesos: Scan (${keybindForm.inventory})`;

  const dbPillTone: "ok" | "idle" = nativeTauri && (diag?.sqlite_ok ?? true) ? "ok" : "idle";
  const dbPillLabel =
    nativeTauri && (diag?.sqlite_ok ?? true)
      ? `DB: SQLite (${history.length})`
      : `DB: Local (${history.length})`;

  const activeTimerCount = Object.values(activeTimers).filter((exp) => exp > nowSec).length;
  const qLower = buddyQuery.trim().toLowerCase();
  const filteredSafeSell = (buddyData?.safe_sell ?? safeSellItems).filter(
    (it) =>
      !qLower ||
      it.item_name.toLowerCase().includes(qLower) ||
      it.dropped_by.toLowerCase().includes(qLower) ||
      it.usages.some((u) => u.quest_name.toLowerCase().includes(qLower))
  );
  const allQuests = buddyData?.quests ?? [];
  const completedQuestCount = allQuests.filter((q) => q.completed).length;
  const inProgressQuestCount = allQuests.filter((q) => !q.completed && q.in_progress).length;
  const availableQuestCount = allQuests.filter(
    (q) => !q.completed && !q.in_progress && q.min_level <= snap.level
  ).length;
  const displayedQuests = allQuests.filter((qt) => {
    if (questFilter === "completed") return qt.completed;
    if (questFilter === "in-progress") return !qt.completed && Boolean(qt.in_progress);
    if (questFilter === "available") {
      return !qt.completed && !qt.in_progress && qt.min_level <= snap.level;
    }
    return true;
  });
  const safeToSellCount = filteredSafeSell.filter((i) => i.safe_to_sell).length;

  return (
    <main className={`app-shell mode-${mode} ${themeClass}`} style={opacityStyle}>
      <header className="hud-header" data-tauri-drag-region>
        <div className="brand-block" data-tauri-drag-region>
          <span
            className={`status-dot ${isRunning ? "running" : "paused"}`}
            title={`State: ${snap.state}`}
          />
          <h1 className="map-title">{snap.map_name}</h1>
          <span className="level-tag tabular">LV {snap.level}</span>
          <button
            id="btn-char-switcher"
            type="button"
            className={`char-pill ${showCharDrawer ? "active" : ""}`}
            onClick={() => {
              setShowCharDrawer((v) => !v);
              void overlayApi.listCharacters().then((c) => setCharacters(c));
            }}
            title="Multi-Account / Multi-Character Profile Switcher (Auto-switches via bottom HUD OCR)"
          >
            👤 {activeCharacter}
          </button>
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
          <button
            id="btn-meowdb-overlay"
            type="button"
            className={`btn ${webOverlayOpen ? "active" : ""}`}
            onClick={() => void handleToggleWebOverlay()}
            title="Toggle Always-on-Top Pop-Browser: MesoWatch · MeowDB · Cozy (Ctrl+Shift+M)"
          >
            MeowDB
          </button>
          <button
            id="btn-hover-price"
            type="button"
            className="btn"
            onClick={() => void handleScanHoveredItem(true)}
            title="Hover over an item in MapleStory and click (or press Ctrl+Shift+C) to Auto-Price on MesoWatch"
          >
            Price
          </button>
          <button
            id="btn-click-through"
            type="button"
            className={`btn ${clickThrough ? "active" : ""}`}
            onClick={() => void handleToggleClickThrough()}
            title="Toggle Click-Through Overlay Lock (Ctrl+Shift+L to Lock / Unlock)"
          >
            Lock
          </button>
          <button id="btn-pause" className="btn" onClick={handleTogglePause}>
            {actionLabel}
          </button>
          <button
            id="btn-save-run"
            className="btn"
            onClick={handleSaveRunNow}
            title="Save current session snapshot directly to SQLite Session Log"
          >
            Save Run
          </button>
          <button id="btn-reset" className="btn" onClick={handleReset}>
            Reset
          </button>
          {/* Window sizes strictly Biggest -> Smallest: Full, Card, Bar, Mini */}
          <button
            id="btn-view-full"
            className={`btn ${mode === "expanded" ? "active" : ""}`}
            onClick={() => switchMode("expanded")}
            title="Full Analytics & RuneLite Plugins"
          >
            Full
          </button>
          <button
            id="btn-view-card"
            className={`btn ${mode === "card" ? "active" : ""}`}
            onClick={() => switchMode("card")}
            title="Compact Telemetry Card"
          >
            Card
          </button>
          <button
            id="btn-view-bar"
            className="btn"
            onClick={() => switchMode("bar")}
            title="Slim Farming Bar"
          >
            Bar
          </button>
          <button
            id="btn-view-mini"
            className="btn"
            onClick={() => switchMode("mini")}
            title="Smallest Corner Pill"
          >
            Mini
          </button>
          <button
            id="btn-dev-mode"
            className={`btn dev-toggle ${devMode ? "active" : ""}`}
            onClick={() => void toggleDevMode()}
            title="Toggle technical Dev Mode (Component status pills, Frame Inspector & live ROI crops)"
          >
            Dev
          </button>
        </div>
      </header>

      {clickThrough && (
        <div className="click-through-banner tabular" role="status">
          <span>🔒 Click-Through Active — Mouse clicks pass straight into MapleStory</span>
          <span>Press Ctrl+Shift+L to Unlock</span>
        </div>
      )}

      {webOverlayNotice && (
        <div className="buff-strip-calm tabular" role="status">
          <span>🌐 {webOverlayNotice}</span>
          <span>Ctrl+Shift+M</span>
        </div>
      )}

      {triggeredWatches.length > 0 && (
        <div className="market-alert-banner tabular" role="status">
          <span>
            🔔 Market Alert:{" "}
            {triggeredWatches
              .map(
                (w) =>
                  `${w.item_name}${w.last_seen_mesos !== null ? ` (${fmtRate(w.last_seen_mesos)}m)` : ""}`
              )
              .join(" · ")}
          </span>
          <div className="controls-row">
            <button
              type="button"
              className="btn active"
              onClick={() =>
                void handleToggleWebOverlay(
                  triggeredWatches[0].market_url || "https://meowdb.com/msclassic/market"
                )
              }
            >
              Open Market
            </button>
            <button
              type="button"
              className="btn"
              onClick={() => void handleAckMarketWatch(triggeredWatches[0].id)}
            >
              Dismiss
            </button>
          </div>
        </div>
      )}

      {showCharDrawer && (
        <section className="char-drawer" aria-label="Character profile switcher">
          <div className="vital-head">
            <strong style={{ fontSize: 11.5, color: "var(--accent-gold)" }}>
              Character &amp; Multi-Account Profiles (Auto-OCR: LV. XX &lt;IGN&gt;)
            </strong>
            <span className="metric-sub">
              {snap.character_auto_detected ? "Auto-Synced from HUD" : "Local SQLite Slot"}
            </span>
          </div>
          <span className="metric-sub">
            Logging onto an alt automatically swaps its Class, Potions, Keybinds, Completed Quests,
            and Safe Sell ETCs after 3 matching status-bar frames.
          </span>
          <div className="preset-row">
            {characters.map((ch) => {
              const isCur = ch.name.toLowerCase() === activeCharacter.toLowerCase();
              return (
                <div key={ch.name} style={{ display: "inline-flex", gap: 2 }}>
                  <button
                    type="button"
                    className={`btn ${isCur ? "active" : ""}`}
                    onClick={() => void handleSwitchCharacter(ch.name)}
                  >
                    {ch.name} (Lv.{ch.last_level} {ch.class_name} · {ch.completed_quests_count}Q)
                  </button>
                  {!isCur && (
                    <button
                      type="button"
                      className="btn"
                      aria-label={`Delete character ${ch.name}`}
                      onClick={() => void handleDeleteCharacter(ch.name)}
                    >
                      ×
                    </button>
                  )}
                </div>
              );
            })}
          </div>
          <div className="buddy-search-row">
            <input
              type="text"
              aria-label="New or alt character name"
              placeholder="Enter main or alt IGN (e.g. NightLordEd, ClericMule)..."
              value={newCharInput}
              onChange={(e) => setNewCharInput(e.target.value)}
            />
            <button
              type="button"
              className="btn active"
              onClick={() => void handleSwitchCharacter(newCharInput)}
            >
              Switch / Add Char
            </button>
          </div>
        </section>
      )}

      {/* Technical Component Status Pills are strictly shown ONLY when Dev Mode is ON */}
      {devMode && (
        <section className="status-pills-bar" aria-label="Component health pills">
          <button
            type="button"
            className={`comp-pill ${winPillTone}`}
            onClick={() => {
              setPlugin("grind");
              setTab("inspector");
            }}
            title={`Window Hook: ${snap.inspector.captured_window_title || (nativeTauri ? "Searching for MapleStory window..." : runtimeLabel)} · Capture: ${diag?.capture_method ?? "Mock"}`}
          >
            <span className="comp-dot" />
            <span>{winPillLabel}</span>
          </button>
          <button
            type="button"
            className={`comp-pill ${hudPillTone}`}
            onClick={() => {
              setPlugin("grind");
              setTab("inspector");
            }}
            title={`Status Bar Parser (${diag?.hud_parser_source ?? "GlyphBank"}): ${snap.inspector.quality} · ${(snap.inspector.confidence * 100).toFixed(0)}% conf · ${snap.inspector.parse_us} μs`}
          >
            <span className="comp-dot" />
            <span>{hudPillLabel}</span>
          </button>
          <button
            type="button"
            className={`comp-pill ${mapPillTone}`}
            onClick={() => {
              setPlugin("grind");
              setTab("inspector");
            }}
            title={`Minimap Session Gate: ${snap.map_name}`}
          >
            <span className="comp-dot" />
            <span>{mapPillLabel}</span>
          </button>
          <button
            type="button"
            className={`comp-pill ${ocrPillTone}`}
            onClick={() => {
              setPlugin("grind");
              setTab("inspector");
            }}
          >
            <span className="comp-dot" />
            <span>{ocrPillLabel}</span>
          </button>
          <button
            type="button"
            className={`comp-pill ${partyPillTone}`}
            onClick={() => {
              if (mode !== "expanded") switchMode("expanded");
              setPlugin("grind");
              setTab("session");
            }}
          >
            <span className="comp-dot" />
            <span>{partyPillLabel}</span>
          </button>
          <button
            type="button"
            className={`comp-pill ${econPillTone}`}
            onClick={() => {
              if (mode !== "expanded") switchMode("expanded");
              setPlugin("grind");
              setTab("economics");
            }}
          >
            <span className="comp-dot" />
            <span>{econPillLabel}</span>
          </button>
          <button
            type="button"
            className={`comp-pill ${mesoPillTone}`}
            onClick={() => {
              if (nativeTauri) void handleSnapshotMesos();
            }}
          >
            <span className="comp-dot" />
            <span>{mesoPillLabel}</span>
          </button>
          <button
            type="button"
            className={`comp-pill ${dbPillTone}`}
            onClick={() => {
              if (mode !== "expanded") switchMode("expanded");
              setPlugin("grind");
              setTab("log");
            }}
          >
            <span className="comp-dot" />
            <span>{dbPillLabel}</span>
          </button>
          {snapshotNotice && <span className="metric-sub tabular">{snapshotNotice}</span>}
        </section>
      )}

      <section className="panel" aria-label="Live session telemetry">
        {expiringBuffSec !== null ? (
          <div className="buff-alert-banner tabular" role="status">
            <span>⚠ Buff / Potion Expiring ({expiringBuffSec}s left)</span>
            <span>
              Top-Right OCR:{" "}
              {detectedBuffs.length > 0
                ? detectedBuffs.map((s) => `${s}s`).join(" · ")
                : `${expiringBuffSec}s`}
            </span>
          </div>
        ) : (
          detectedBuffs.length > 0 && (
            <div className="buff-strip-calm tabular">
              <span>Top-Right Buffs (OCR)</span>
              <span>{detectedBuffs.map((s) => `${s}s`).join(" · ")}</span>
            </div>
          )
        )}

        <div className="primary-grid">
          <div className="metric-block">
            <span className="metric-label">EXP / Hour</span>
            <span className="metric-hero gold tabular">{fmtRate(snap.exp_per_hr)}</span>
            <span className="metric-sub tabular">
              5m: {fmtRate(snap.rolling_5m_exp_per_hr)} · TTL {fmtDuration(snap.time_to_level_secs)}{" "}
              · +{fmtRate(snap.exp_gained)} EXP
            </span>
          </div>
          <div className="metric-block">
            <span className="metric-label">Net Mesos / Hour</span>
            <span className={`metric-hero ${netClass} tabular`}>
              {fmtSignedRate(snap.net_mesos_per_hr)}
            </span>
            <span className="metric-sub tabular">
              Active {fmtDuration(snap.active_secs)} · {snap.party_size ?? 1}p{" "}
              {snap.class_name ?? sessionForm.class_name}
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

        {/* Hit Counter & HP Lost Min-Max Telemetry (weak frequent hits vs hard hits) */}
        <div className="hit-stats-strip tabular" aria-label="Damage taken telemetry">
          <div className="hit-stat-cell">
            <span className="metric-label">Times Hit</span>
            <span className="ledger-val">
              {hitsTaken} <span className="metric-sub">({hitsPerMin.toFixed(1)}/m)</span>
            </span>
          </div>
          <div className="hit-stat-cell">
            <span className="metric-label">HP Lost (Meso Driver)</span>
            <span className="ledger-val neg">
              -{totalHpLost.toLocaleString()}{" "}
              <span className="metric-sub">({Math.round(avgDmgPerHit)} avg/hit)</span>
            </span>
          </div>
          <div className="hit-stat-cell">
            <span className="metric-label">Free Skill Heals</span>
            <span className="ledger-val pos">
              {snap.economics.skill_heals_detected}{" "}
              <span className="metric-sub">procs (0m)</span>
            </span>
          </div>
        </div>

        {/* 4-cell ledger splitting HP Cost vs Mana Cost explicitly */}
        <div className="ledger ledger-4">
          <div className="ledger-cell">
            <span className="metric-label">Mesos In</span>
            <span className="ledger-val pos tabular">+{fmtRate(snap.gross_mesos_per_hr)}/h</span>
            <span className="metric-sub tabular">{snap.gross_mesos.toLocaleString()}m</span>
          </div>
          <div className="ledger-cell">
            <span className="metric-label">HP Cost</span>
            <span className="ledger-val neg tabular">-{fmtRate(hpCostPerHr)}/h</span>
            <span className="metric-sub tabular">
              {snap.economics.hp_potions_used}× {potionForm.hp_potion_name} ·{" "}
              {liveMesoPerHp.toFixed(2)}m/HP
            </span>
          </div>
          <div className="ledger-cell">
            <span className="metric-label">Mana Cost</span>
            <span className="ledger-val neg tabular">-{fmtRate(mpCostPerHr)}/h</span>
            <span className="metric-sub tabular">
              {snap.economics.mp_potions_used}× {potionForm.mp_potion_name} ·{" "}
              {liveMesoPerMp.toFixed(2)}m/MP
            </span>
          </div>
          <div className="ledger-cell">
            <span className="metric-label">Stars / Ammo</span>
            <span className="ledger-val neg tabular">
              -{fmtRate(skillForm.soul_arrow_enabled ? 0 : snap.ammo_cost_per_hr)}/h
            </span>
            <span className="metric-sub tabular">
              {skillForm.soul_arrow_enabled
                ? "Soul Arrow (0m)"
                : ammoForm.enabled
                  ? `${snap.economics.estimated_casts} casts`
                  : "Implicit in MP"}
            </span>
          </div>
        </div>

        {mode === "card" && (
          <div className="card-spot-strip tabular">
            {(() => {
              const currentMapMatch = buddyData?.for_you?.find(
                (r) => r.map_name.toLowerCase() === snap.map_name.toLowerCase()
              );
              const spot = currentMapMatch ?? buddyData?.for_you?.[0];
              if (!spot) {
                return (
                  <>
                    <span>Spot: {snap.map_name}</span>
                    <span>Saves ({history.length})</span>
                  </>
                );
              }
              const killsEst =
                spot.mob_exp > 0 ? Math.round((snap.exp_gained || 0) / spot.mob_exp) : 0;
              return (
                <>
                  <span>
                    <strong>{spot.primary_mob}</strong> (Lv.{spot.mob_level} · {spot.mob_exp} EXP
                    {killsEst > 0 ? ` · ~${killsEst} kills` : ""})
                  </span>
                  <span className="acc-badge">100% Hit: {spot.acc_needed} ACC</span>
                </>
              );
            })()}
          </div>
        )}

        <div className="sparkline-box">
          <Sparkline samples={snap.sparkline} />
        </div>
      </section>

      {mode === "expanded" && (
        <>
          {/* RuneLite-style Top Plugin Switcher (Map Buddy + Safe Sell combined) */}
          <nav className="plugin-rail" aria-label="RuneLite plugin switcher">
            <button
              type="button"
              className={`plugin-btn ${plugin === "grind" ? "active" : ""}`}
              onClick={() => setPlugin("grind")}
            >
              Grind &amp; Econ
            </button>
            <button
              type="button"
              className={`plugin-btn ${plugin === "map-buddy" ? "active" : ""}`}
              onClick={() => setPlugin("map-buddy")}
            >
              Map Buddy
              {diag?.world_map_open && <span className="plugin-badge">W</span>}
            </button>
            <button
              type="button"
              className={`plugin-btn ${plugin === "timers" ? "active" : ""}`}
              onClick={() => setPlugin("timers")}
            >
              Timers &amp; Hit%
              {activeTimerCount > 0 && (
                <span className="plugin-badge">{activeTimerCount}</span>
              )}
            </button>
          </nav>

          {/* PLUGIN 1: GRIND & ECONOMICS */}
          {plugin === "grind" && (
            <section className="panel" aria-label="Analytics and diagnostics">
              <div className="tab-bar">
                <div className="tab-group" style={{ flexWrap: "wrap" }}>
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
                    id="tab-potions"
                    className={`btn ${tab === "potions" ? "active" : ""}`}
                    onClick={() => setTab("potions")}
                  >
                    Potions &amp; Mana
                  </button>
                  <button
                    id="tab-economics"
                    className={`btn ${tab === "economics" ? "active" : ""}`}
                    onClick={() => setTab("economics")}
                  >
                    Class Skills
                  </button>
                  <button
                    id="tab-keybinds"
                    className={`btn ${tab === "keybinds" ? "active" : ""}`}
                    onClick={() => setTab("keybinds")}
                  >
                    Keybinds
                  </button>
                  <button
                    id="tab-log"
                    className={`btn ${tab === "log" ? "active" : ""}`}
                    onClick={() => setTab("log")}
                  >
                    Session Log ({history.length})
                  </button>
                  <button
                    id="tab-session"
                    className={`btn ${tab === "session" ? "active" : ""}`}
                    onClick={() => setTab("session")}
                  >
                    Session
                  </button>
                  <button
                    id="tab-privacy"
                    className={`btn ${tab === "privacy" ? "active" : ""}`}
                    onClick={() => {
                      setTab("privacy");
                      void overlayApi
                        .previewTelemetryPayload()
                        .then((p) => setTelemetryPreview(p));
                      void overlayApi.listTelemetryOutbox().then((q) => setTelemetryOutbox(q));
                    }}
                  >
                    Data Opt-In
                  </button>
                  <button
                    id="tab-errors"
                    className={`btn ${tab === "errors" ? "active" : ""}`}
                    onClick={() => {
                      setTab("errors");
                      void overlayApi.listDiagnosticLogs().then((l) => setDiagLogs(l));
                    }}
                  >
                    Logs &amp; Codes
                    {diagLogs.some((d) => d.severity !== "Info") && (
                      <span className="plugin-badge">
                        {diagLogs.filter((d) => d.severity !== "Info").length}
                      </span>
                    )}
                  </button>
                </div>
                <div className="controls-row">
                  {tab === "log" && (
                    <button id="btn-export-csv" className="btn" onClick={handleExportCsv}>
                      {csvStatus || "Copy CSV"}
                    </button>
                  )}
                  <button
                    id="btn-toggle-grind-tutorial"
                    type="button"
                    className={`btn ${showGrindTutorial ? "active" : ""}`}
                    onClick={() => setShowGrindTutorial((v) => !v)}
                  >
                    {showGrindTutorial ? "Hide Guide" : "? Guide"}
                  </button>
                  {saveNotice && <span className="state-badge running">{saveNotice}</span>}
                </div>
              </div>

              {showGrindTutorial && (
                <div
                  className="quest-tutorial-box"
                  role="region"
                  aria-label="Grind and economy tutorial"
                >
                  <div className="vital-head">
                    <strong style={{ fontSize: 11.5, color: "var(--accent-gold)" }}>
                      Grind &amp; Econ Quick Guide (Listed Steps)
                    </strong>
                    <span className="metric-sub">100% Read-Only</span>
                  </div>
                  <ol className="tutorial-ordered-list">
                    <li>
                      <strong>Set Potions (Potions &amp; Mana):</strong> Pick your HP &amp; MP
                      potions (defaults to Classic <em>Meat</em> +160 HP &amp; <em>Lemon</em> +150
                      MP) and click <strong>Apply Potions &amp; Mana</strong>.
                    </li>
                    <li>
                      <strong>Set Class Passives (Class Skills):</strong> Pick your 1st–2nd job
                      class so recovery passives (<em>Improved HP/MP</em>,{" "}
                      <em>Critical / Nimble Recovery</em>, <em>Claw Mastery</em>,{" "}
                      <em>Cleric Heal</em>, <em>Soul Arrow</em>) adjust your Meso math.
                    </li>
                    <li>
                      <strong>Sync Keybinds (Optional):</strong> Open MapleStory{" "}
                      <strong>Key Config ({keybindForm.key_config})</strong> → click{" "}
                      <strong>Scan In-Game Key Config</strong> in <strong>Keybinds</strong>, or
                      click any keycap to rebind.
                    </li>
                    <li>
                      <strong>Grind &amp; Save Runs:</strong> Gain EXP in-game (auto-pauses in
                      Towns/idle) and click <strong>Save Run</strong> anytime to record to SQLite (
                      <strong>Session Log</strong>).
                    </li>
                  </ol>
                </div>
              )}

              {/* POTIONS & MANA COST DEDICATED WINDOW */}
              {tab === "potions" && (
                <form
                  onSubmit={handleSavePotions}
                  style={{ display: "flex", flexDirection: "column", gap: 10 }}
                >
                  <div className="potion-split">
                    <div className="potion-card hp-tint">
                      <div className="vital-head tabular">
                        <span className="metric-label" style={{ color: "#ff858d" }}>
                          HP Potion Cost <span className="keycap-badge">{keybindForm.hp_potion}</span>
                        </span>
                        <strong>{liveMesoPerHp.toFixed(2)} meso / HP</strong>
                      </div>
                      <div className="potion-rate-strip tabular">
                        <div>
                          <span className="metric-label">Spend / Hr</span>
                          <div className="ledger-val neg">-{fmtRate(hpCostPerHr)}m</div>
                        </div>
                        <div>
                          <span className="metric-label">Used / Free</span>
                          <div>
                            {snap.economics.hp_potions_used} pots ·{" "}
                            {snap.economics.skill_heals_detected} skill
                          </div>
                        </div>
                      </div>
                      <div className="field">
                        <label htmlFor="hp-pot-preset">MeowDB Classic HP Preset</label>
                        <select
                          id="hp-pot-preset"
                          value={
                            MEOWDB_HP_POTIONS.some((p) => p.name === potionForm.hp_potion_name)
                              ? potionForm.hp_potion_name
                              : "Custom"
                          }
                          onChange={(e) => {
                            const preset = MEOWDB_HP_POTIONS.find(
                              (p) => p.name === e.target.value
                            );
                            if (preset) {
                              setPotionForm({
                                ...potionForm,
                                hp_potion_name: preset.name,
                                hp_restore: preset.restore,
                                hp_price_mesos: preset.price,
                              });
                            }
                          }}
                        >
                          {MEOWDB_HP_POTIONS.map((p) => (
                            <option key={p.name} value={p.name}>
                              {p.name} (+{p.restore} HP · {p.price}m)
                            </option>
                          ))}
                        </select>
                      </div>
                      <div className="form-grid">
                        <div className="field">
                          <label htmlFor="hp-pot-restore">HP Restored</label>
                          <input
                            id="hp-pot-restore"
                            type="number"
                            min={1}
                            value={potionForm.hp_restore}
                            onChange={(e) =>
                              setPotionForm({
                                ...potionForm,
                                hp_restore: Math.max(1, Math.round(numOrZero(e.target.value))),
                              })
                            }
                          />
                        </div>
                        <div className="field">
                          <label htmlFor="hp-pot-price">Price (Mesos)</label>
                          <input
                            id="hp-pot-price"
                            type="number"
                            min={0}
                            value={potionForm.hp_price_mesos}
                            onChange={(e) =>
                              setPotionForm({
                                ...potionForm,
                                hp_price_mesos: Math.round(numOrZero(e.target.value)),
                              })
                            }
                          />
                        </div>
                      </div>
                      {skillForm.improved_hp_recovery_bonus_pct > 0 && (
                        <span className="metric-sub tabular">
                          Warrior Improved HP (+{skillForm.improved_hp_recovery_bonus_pct}%) →{" "}
                          <strong>+{effHpHeal} HP</strong> per {potionForm.hp_potion_name}
                        </span>
                      )}
                    </div>

                    <div className="potion-card mp-tint">
                      <div className="vital-head tabular">
                        <span className="metric-label" style={{ color: "#7cc0ff" }}>
                          Mana (MP) Cost <span className="keycap-badge">{keybindForm.mp_potion}</span>
                        </span>
                        <strong>{liveMesoPerMp.toFixed(2)} meso / MP</strong>
                      </div>
                      <div className="potion-rate-strip tabular">
                        <div>
                          <span className="metric-label">Spend / Hr</span>
                          <div className="ledger-val neg">-{fmtRate(mpCostPerHr)}m</div>
                        </div>
                        <div>
                          <span className="metric-label">MP Pots Used</span>
                          <div>
                            {snap.economics.mp_potions_used}× {potionForm.mp_potion_name}
                          </div>
                        </div>
                      </div>
                      <div className="field">
                        <label htmlFor="mp-pot-preset">MeowDB Classic Mana Preset</label>
                        <select
                          id="mp-pot-preset"
                          value={
                            MEOWDB_MP_POTIONS.some((p) => p.name === potionForm.mp_potion_name)
                              ? potionForm.mp_potion_name
                              : "Custom"
                          }
                          onChange={(e) => {
                            const preset = MEOWDB_MP_POTIONS.find(
                              (p) => p.name === e.target.value
                            );
                            if (preset) {
                              setPotionForm({
                                ...potionForm,
                                mp_potion_name: preset.name,
                                mp_restore: preset.restore,
                                mp_is_percent: Boolean(preset.isPercent),
                                mp_restore_pct: preset.isPercent ? preset.restore : 50,
                                mp_price_mesos: preset.price,
                              });
                            }
                          }}
                        >
                          {MEOWDB_MP_POTIONS.map((p) => (
                            <option key={p.name} value={p.name}>
                              {p.name} (+{p.restore}
                              {p.isPercent ? "% MP" : " MP"} · {p.price}m)
                            </option>
                          ))}
                        </select>
                      </div>
                      <div className="form-grid">
                        <div className="field">
                          <label htmlFor="mp-pot-restore">
                            {potionForm.mp_is_percent ? "MP % Restored" : "MP Restored"}
                          </label>
                          <input
                            id="mp-pot-restore"
                            type="number"
                            min={1}
                            value={
                              potionForm.mp_is_percent
                                ? potionForm.mp_restore_pct
                                : potionForm.mp_restore
                            }
                            onChange={(e) => {
                              const v = Math.max(1, Math.round(numOrZero(e.target.value)));
                              if (potionForm.mp_is_percent) {
                                setPotionForm({
                                  ...potionForm,
                                  mp_restore_pct: Math.min(100, v),
                                });
                              } else {
                                setPotionForm({ ...potionForm, mp_restore: v });
                              }
                            }}
                          />
                        </div>
                        <div className="field">
                          <label htmlFor="mp-pot-price">Price (Mesos)</label>
                          <input
                            id="mp-pot-price"
                            type="number"
                            min={0}
                            value={potionForm.mp_price_mesos}
                            onChange={(e) =>
                              setPotionForm({
                                ...potionForm,
                                mp_price_mesos: Math.round(numOrZero(e.target.value)),
                              })
                            }
                          />
                        </div>
                      </div>
                      <span className="metric-sub tabular">
                        Effective heal: <strong>+{effMpHeal} MP</strong> per{" "}
                        {potionForm.mp_potion_name}
                        {skillForm.improved_mp_recovery_bonus_pct > 0
                          ? ` (+${skillForm.improved_mp_recovery_bonus_pct}% Mage Bonus)`
                          : ""}
                      </span>
                    </div>
                  </div>

                  <div
                    style={{
                      display: "flex",
                      justifyContent: "space-between",
                      alignItems: "center",
                      gap: 8,
                    }}
                  >
                    <span className="metric-sub">
                      Defaults to Classic World Meat (+160 HP / 80m) &amp; Lemon (+150 MP / 150m).
                    </span>
                    <div className="controls-row">
                      {saveNotice && <span className="save-feedback ok">{saveNotice}</span>}
                      {saveError && <span className="save-feedback err">{saveError}</span>}
                      <button id="btn-save-potions" type="submit" className="btn active">
                        Apply Potions &amp; Mana
                      </button>
                    </div>
                  </div>
                </form>
              )}

              {/* CLASS SKILLS (1ST–2ND JOB MEOWDB RECOVERY & PASSIVE ECONOMY) */}
              {tab === "economics" && (
                <form
                  onSubmit={handleSaveAmmo}
                  style={{ display: "flex", flexDirection: "column", gap: 10 }}
                >
                  <span className="metric-sub">
                    Attack MP burn is already tracked implicitly via MP potions. Only 1st–2nd job{" "}
                    <strong>recovery passives</strong> &amp; optional physical ammo alter Meso math:
                  </span>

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
                        <div className="horiz-card">
                          <span className="metric-label">
                            1st Job Swordsman · Improved HP Recovery (MeowDB)
                          </span>
                          <div className="field">
                            <label htmlFor="warrior-imp-hp">
                              Improved HP Item Bonus % (Lv 1 = 20% · Max Lv 15 = 50%)
                            </label>
                            <input
                              id="warrior-imp-hp"
                              type="number"
                              min={0}
                              max={80}
                              value={skillForm.improved_hp_recovery_bonus_pct}
                              onChange={(e) =>
                                setSkillForm({
                                  ...skillForm,
                                  improved_hp_recovery_bonus_pct: Math.min(
                                    80,
                                    numOrZero(e.target.value)
                                  ),
                                })
                              }
                            />
                          </div>
                          <div className="preset-row">
                            {[
                              { pct: 0, label: "Off (0%)" },
                              { pct: 20, label: "Lv 1 (+20%)" },
                              { pct: 35, label: "Lv 8 (+35%)" },
                              { pct: 50, label: "Max Lv 15 (+50%)" },
                            ].map((p) => (
                              <button
                                key={p.pct}
                                type="button"
                                className="btn"
                                onClick={() =>
                                  setSkillForm({
                                    ...skillForm,
                                    improved_hp_recovery_bonus_pct: p.pct,
                                  })
                                }
                              >
                                {p.label}
                              </button>
                            ))}
                          </div>
                          <span className="metric-sub tabular">
                            Scales {potionForm.hp_potion_name} to <strong>+{effHpHeal} HP</strong>{" "}
                            at unchanged {potionForm.hp_price_mesos}m price (
                            {(potionForm.hp_price_mesos / effHpHeal).toFixed(2)}m/HP).
                          </span>
                        </div>
                      )}

                      {econBranch === "bowman" && (
                        <div className="horiz-card">
                          <span className="metric-label">
                            2nd Job Hunter / Crossbowman · Soul Arrow
                          </span>
                          <label className="checkbox-row">
                            <input
                              id="chk-soul-arrow"
                              type="checkbox"
                              checked={skillForm.soul_arrow_enabled}
                              onChange={(e) => {
                                const on = e.target.checked;
                                setSkillForm({ ...skillForm, soul_arrow_enabled: on });
                                if (on) {
                                  setAmmoForm({ ...ammoForm, enabled: false });
                                }
                              }}
                            />
                            Soul Arrow Active (0 meso arrow cost)
                          </label>
                          {!skillForm.soul_arrow_enabled && (
                            <div className="field">
                              <label htmlFor="mesos-cast">Arrow Price / Shot (Mesos)</label>
                              <input
                                id="mesos-cast"
                                type="number"
                                step="0.1"
                                min={0}
                                value={ammoForm.mesos_per_cast}
                                onChange={(e) => {
                                  const v = numOrZero(e.target.value);
                                  setAmmoForm({
                                    ...ammoForm,
                                    enabled: v > 0,
                                    mesos_per_cast: v,
                                  });
                                }}
                              />
                            </div>
                          )}
                          <span className="metric-sub">
                            Double Shot / Arrow Bomb MP is already captured by your MP potions.
                          </span>
                        </div>
                      )}

                      {econBranch === "mage" && (
                        <div className="horiz-split">
                          <div className="horiz-card">
                            <span className="metric-label">
                              1st–2nd Job Magician MP Recovery (MeowDB)
                            </span>
                            <div className="field">
                              <label htmlFor="mage-imp-mp">
                                Improved MP Item Bonus % (Lv 1 = 10% · Max Lv 15 = 25%)
                              </label>
                              <input
                                id="mage-imp-mp"
                                type="number"
                                min={0}
                                max={60}
                                value={skillForm.improved_mp_recovery_bonus_pct}
                                onChange={(e) =>
                                  setSkillForm({
                                    ...skillForm,
                                    improved_mp_recovery_bonus_pct: Math.min(
                                      60,
                                      numOrZero(e.target.value)
                                    ),
                                  })
                                }
                              />
                            </div>
                            <div className="preset-row">
                              {[
                                { pct: 0, label: "Off (0%)" },
                                { pct: 10, label: "Lv 1 (+10%)" },
                                { pct: 25, label: "Max Lv 15 (+25%)" },
                              ].map((p) => (
                                <button
                                  key={p.pct}
                                  type="button"
                                  className="btn"
                                  onClick={() =>
                                    setSkillForm({
                                      ...skillForm,
                                      improved_mp_recovery_bonus_pct: p.pct,
                                    })
                                  }
                                >
                                  {p.label}
                                </button>
                              ))}
                            </div>
                            <div className="field">
                              <label htmlFor="mp-eater-max">
                                MP Eater Max Restore (0 = Off)
                              </label>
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
                          </div>
                          <div className="horiz-card">
                            {sessionForm.class_name.toLowerCase().includes("cleric") ? (
                              <>
                                <span className="metric-label">Cleric Heal &amp; Magic Guard</span>
                                <label className="checkbox-row">
                                  <input
                                    id="chk-cleric-heal"
                                    type="checkbox"
                                    checked={skillForm.cleric_heal_enabled}
                                    onChange={(e) =>
                                      setSkillForm({
                                        ...skillForm,
                                        cleric_heal_enabled: e.target.checked,
                                      })
                                    }
                                  />
                                  Cleric Heal (credits non-potion HP jumps at 0m)
                                </label>
                              </>
                            ) : (
                              <span className="metric-label">Wizard Mitigation (Magic Guard)</span>
                            )}
                            <label className="checkbox-row">
                              <input
                                id="chk-magic-guard"
                                type="checkbox"
                                checked={skillForm.magic_guard_enabled}
                                onChange={(e) =>
                                  setSkillForm({
                                    ...skillForm,
                                    magic_guard_enabled: e.target.checked,
                                  })
                                }
                              />
                              Magic Guard (80% hit damage absorbed by MP)
                            </label>
                            <span className="metric-sub tabular">
                              {sessionForm.class_name.toLowerCase().includes("cleric")
                                ? `${potionForm.mp_potion_name} → +${effMpHeal} MP + Cleric free HP heals.`
                                : `Only Clerics have Heal — Wizard HP restores bill ${potionForm.hp_potion_name}.`}
                            </span>
                          </div>
                        </div>
                      )}

                      {econBranch === "thief" &&
                        (sessionForm.class_name.toLowerCase().includes("bandit") ? (
                          <div className="horiz-card">
                            <span className="metric-label">
                              Bandit · Nimble / Agile Recovery (MeowDB)
                            </span>
                            <label className="checkbox-row">
                              <input
                                id="chk-nimble-rec"
                                type="checkbox"
                                checked={skillForm.nimble_recovery_enabled}
                                onChange={(e) =>
                                  setSkillForm({
                                    ...skillForm,
                                    nimble_recovery_enabled: e.target.checked,
                                  })
                                }
                              />
                              Nimble / Agile Recovery (10% Max HP + 10% Max MP on Evade, 30s CD)
                            </label>
                            <span className="metric-sub">
                              Bandit uses daggers (zero star recharge). Simultaneous 10% HP &amp;
                              10% MP evade procs are detected and credited at 0 mesos.
                            </span>
                          </div>
                        ) : (
                          <div className="horiz-split">
                            <div className="horiz-card">
                              <div className="vital-head tabular">
                                <span className="metric-label">
                                  Assassin · Critical Recovery (MeowDB)
                                </span>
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
                                  id="chk-crit-rec"
                                  type="checkbox"
                                  checked={critForm.enabled}
                                  onChange={(e) =>
                                    setCritForm({ ...critForm, enabled: e.target.checked })
                                  }
                                />
                                Critical Recovery (10% Max HP + 10% Max MP on Crit, 30s CD)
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
                                Credit free heal vs HP potion cost
                              </label>
                              <div className="form-grid">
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

                            <div className="horiz-card">
                              <span className="metric-label">
                                Star Recharge, Claw Mastery &amp; Basic Throws
                              </span>
                              <label className="checkbox-row">
                                <input
                                  id="chk-star-recharge"
                                  type="checkbox"
                                  checked={ammoForm.enabled}
                                  onChange={(e) =>
                                    setAmmoForm({ ...ammoForm, enabled: e.target.checked })
                                  }
                                />
                                Track Star Recharge Mesos (Lucky Seven = 2★ · Basic = 1★)
                              </label>
                              <div className="preset-row">
                                {MEOWDB_STAR_PRESETS.map((st) => (
                                  <button
                                    key={st.label}
                                    type="button"
                                    className="btn"
                                    title={st.note}
                                    onClick={() =>
                                      setAmmoForm({
                                        ...ammoForm,
                                        enabled: true,
                                        mesos_per_cast: st.mesosPerCast,
                                      })
                                    }
                                  >
                                    {st.label}
                                  </button>
                                ))}
                              </div>
                              <div className="form-grid">
                                <div className="field">
                                  <label htmlFor="mesos-cast">
                                    Mesos / Lucky Seven (2 stars)
                                  </label>
                                  <input
                                    id="mesos-cast"
                                    type="number"
                                    step="0.1"
                                    min={0}
                                    value={ammoForm.mesos_per_cast}
                                    onChange={(e) =>
                                      setAmmoForm({
                                        ...ammoForm,
                                        enabled: true,
                                        mesos_per_cast: numOrZero(e.target.value),
                                      })
                                    }
                                  />
                                </div>
                                <div className="field">
                                  <label htmlFor="claw-mastery-refund">
                                    Claw Mastery Star Refund % (Max 25%)
                                  </label>
                                  <input
                                    id="claw-mastery-refund"
                                    type="number"
                                    step="1"
                                    min={0}
                                    max={50}
                                    value={Math.round(ammoForm.refund_rate * 100)}
                                    onChange={(e) =>
                                      setAmmoForm({
                                        ...ammoForm,
                                        refund_rate: Math.min(0.5, numOrZero(e.target.value) / 100),
                                      })
                                    }
                                  />
                                </div>
                              </div>
                              <div className="preset-row">
                                {[
                                  { pct: 0, label: "No Mastery (0%)" },
                                  { pct: 0.05, label: "Lv 1 (5%)" },
                                  { pct: 0.14, label: "Lv 10 (14%)" },
                                  { pct: 0.25, label: "Max Lv 20 (25%)" },
                                ].map((m) => (
                                  <button
                                    key={m.label}
                                    type="button"
                                    className={`btn ${Math.abs(ammoForm.refund_rate - m.pct) < 0.005 ? "active" : ""}`}
                                    onClick={() =>
                                      setAmmoForm({ ...ammoForm, refund_rate: m.pct })
                                    }
                                  >
                                    {m.label}
                                  </button>
                                ))}
                              </div>
                              <div className="field">
                                <label htmlFor="basic-throws-min">
                                  Basic Attack Throws / Min (1 star, 0 MP — still crits &amp; procs Crit Rec)
                                </label>
                                <div className="preset-row">
                                  {[
                                    { val: 0, label: "0 (Skills Only)" },
                                    { val: 20, label: "20/m (Weave)" },
                                    { val: 55, label: "55/m (Basic Only)" },
                                  ].map((b) => (
                                    <button
                                      key={b.label}
                                      type="button"
                                      className={`btn ${(skillForm.basic_attacks_per_min ?? 0) === b.val ? "active" : ""}`}
                                      onClick={() =>
                                        setSkillForm({
                                          ...skillForm,
                                          basic_attacks_per_min: b.val,
                                        })
                                      }
                                    >
                                      {b.label}
                                    </button>
                                  ))}
                                  <input
                                    id="basic-throws-min"
                                    type="number"
                                    min={0}
                                    max={200}
                                    style={{ maxWidth: 74 }}
                                    value={skillForm.basic_attacks_per_min ?? 0}
                                    onChange={(e) =>
                                      setSkillForm({
                                        ...skillForm,
                                        basic_attacks_per_min: Math.min(
                                          200,
                                          numOrZero(e.target.value)
                                        ),
                                      })
                                    }
                                  />
                                </div>
                              </div>
                              <span className="metric-sub tabular">
                                Effective w/ Claw Mastery:{" "}
                                <strong>
                                  {(ammoForm.mesos_per_cast * (1 - ammoForm.refund_rate)).toFixed(2)}
                                  m
                                </strong>{" "}
                                / Lucky Seven ·{" "}
                                <strong>
                                  {(
                                    0.5 *
                                    ammoForm.mesos_per_cast *
                                    (1 - ammoForm.refund_rate)
                                  ).toFixed(2)}
                                  m
                                </strong>{" "}
                                / Basic Throw
                              </span>
                            </div>
                          </div>
                        ))}

                      <details className="other-niche-details">
                        <summary>Other / Niche Skills (Drain)</summary>
                        <div className="field" style={{ marginTop: 6 }}>
                          <label htmlFor="drain-hp">
                            Drain / Life-Steal (HP per Cast, default 0)
                          </label>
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

                  <div
                    style={{
                      display: "flex",
                      justifyContent: "flex-end",
                      alignItems: "center",
                      gap: 8,
                    }}
                  >
                    {saveNotice && <span className="save-feedback ok">{saveNotice}</span>}
                    {saveError && <span className="save-feedback err">{saveError}</span>}
                    <button id="btn-save-econ" type="submit" className="btn active">
                      Apply Economics Profile
                    </button>
                  </div>
                </form>
              )}

              {/* SESSION LOG */}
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
                              run.net_mesos_per_hr >= 0
                                ? "var(--accent-emerald)"
                                : "var(--accent-coral)",
                          }}
                        >
                          {fmtSignedRate(run.net_mesos_per_hr)}
                        </td>
                      </tr>
                    ))}
                  </tbody>
                </table>
              )}

              {/* SESSION & NATIVE MAPLESTORY UI INTEGRATION */}
              {tab === "session" && (
                <form
                  onSubmit={handleSaveSession}
                  style={{ display: "flex", flexDirection: "column", gap: 10 }}
                >
                  <label className="checkbox-row">
                    <input
                      id="chk-global-hotkeys"
                      type="checkbox"
                      checked={hotkeysEnabled}
                      onChange={(e) => void handleToggleHotkeys(e.target.checked)}
                    />
                    Global In-Game Hotkeys (Ctrl+Shift + L Lock, M Browser, C Price, P Pause, R Reset, V View)
                  </label>
                  <label className="checkbox-row">
                    <input
                      id="chk-classic-theme"
                      type="checkbox"
                      checked={classicTheme}
                      onChange={(e) => {
                        setClassicTheme(e.target.checked);
                        setSessionForm({ ...sessionForm, classic_theme: e.target.checked });
                      }}
                    />
                    Classic MapleStory Item Tooltip Chrome (pixel border &amp; segmented gauges)
                  </label>
                  <label className="checkbox-row">
                    <input
                      id="chk-buff-alert"
                      type="checkbox"
                      checked={sessionForm.buff_alert_enabled !== false}
                      onChange={(e) =>
                        setSessionForm({
                          ...sessionForm,
                          buff_alert_enabled: e.target.checked,
                        })
                      }
                    />
                    Top-Right Buff &amp; Potion Countdown Alert (pulses when &lt;= 10s)
                  </label>
                  <label className="checkbox-row">
                    <input
                      id="chk-dock-game"
                      type="checkbox"
                      checked={Boolean(sessionForm.dock_to_game)}
                      onChange={(e) =>
                        setSessionForm({ ...sessionForm, dock_to_game: e.target.checked })
                      }
                    />
                    Dock HUD flush to MapleStory right window edge (RuneLite Sidebar feel)
                  </label>
                  <label className="checkbox-row">
                    <input
                      id="chk-auto-hide"
                      type="checkbox"
                      checked={Boolean(sessionForm.auto_hide_on_blur)}
                      onChange={(e) =>
                        setSessionForm({ ...sessionForm, auto_hide_on_blur: e.target.checked })
                      }
                    />
                    Auto-hide overlay when Alt-Tabbed away from MapleStory
                  </label>
                  <label className="checkbox-row">
                    <input
                      id="chk-no-reset"
                      type="checkbox"
                      checked={sessionForm.no_reset_on_map_change}
                      onChange={(e) =>
                        setSessionForm({
                          ...sessionForm,
                          no_reset_on_map_change: e.target.checked,
                        })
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
                          setSessionForm({
                            ...sessionForm,
                            idle_pause_ms: Number(e.target.value),
                          })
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
                          setSessionForm({
                            ...sessionForm,
                            party_size: Number(e.target.value) || 1,
                          })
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
                  <div
                    style={{
                      display: "flex",
                      justifyContent: "space-between",
                      alignItems: "center",
                    }}
                  >
                    <span className="metric-sub">
                      Window size &amp; mode persist automatically across restarts.
                    </span>
                    <div className="controls-row">
                      {saveNotice && <span className="save-feedback ok">{saveNotice}</span>}
                      {saveError && <span className="save-feedback err">{saveError}</span>}
                      <button id="btn-save-session" type="submit" className="btn active">
                        Apply Session
                      </button>
                    </div>
                  </div>
                </form>
              )}

              {/* SQLITE KEYBIND PROFILES & IN-GAME KEY CONFIG SCREEN READER */}
              {tab === "keybinds" && (
                <form
                  onSubmit={handleSaveKeybinds}
                  style={{ display: "flex", flexDirection: "column", gap: 10 }}
                >
                  <div className="form-grid">
                    <div className="field">
                      <label htmlFor="kb-profile-select">Saved SQLite Keybind Profile</label>
                      <select
                        id="kb-profile-select"
                        value={
                          keybindProfiles.find((p) => p.is_active)?.id ??
                          keybindProfiles[0]?.id ??
                          1
                        }
                        onChange={(e) => void handleSelectKeybindProfile(Number(e.target.value))}
                      >
                        {keybindProfiles.map((p) => (
                          <option key={p.id ?? p.profile_name} value={p.id ?? 1}>
                            {p.profile_name} ({p.class_name})
                          </option>
                        ))}
                      </select>
                    </div>
                    <div className="field">
                      <label htmlFor="kb-profile-name">Profile Name (Save / Create New)</label>
                      <input
                        id="kb-profile-name"
                        type="text"
                        value={profileNameInput}
                        onChange={(e) => setProfileNameInput(e.target.value)}
                      />
                    </div>
                  </div>

                  <div className="diag-actions">
                    <button
                      id="btn-scan-keyconfig"
                      type="button"
                      className="btn"
                      onClick={() => void handleScanKeyConfig()}
                      title="Open Key Config in MapleStory and click to OCR bound keys automatically"
                    >
                      Scan In-Game Key Config ({keybindForm.key_config})
                    </button>
                    {keybindProfiles.length > 1 && (
                      <button
                        type="button"
                        className="btn"
                        onClick={() => {
                          const activeId = keybindProfiles.find((p) => p.is_active)?.id;
                          if (activeId != null) void handleDeleteKeybindProfile(activeId);
                        }}
                      >
                        Delete Profile
                      </button>
                    )}
                    {keyScanStatus && <span className="metric-sub">{keyScanStatus}</span>}
                  </div>

                  {(["UI Windows", "Combat & Pots", "Class Buffs"] as const).map((group) => (
                    <div key={group} style={{ display: "flex", flexDirection: "column", gap: 5 }}>
                      <span className="metric-label">{group} (Click keycap to rebind)</span>
                      <div className="keybind-grid">
                        {KEYBIND_SLOTS.filter((s) => s.group === group).map((slot) => {
                          const listening = listeningSlot === slot.key;
                          return (
                            <div className="keybind-slot" key={slot.key}>
                              <span className="keybind-slot-label">{slot.label}</span>
                              <button
                                id={`kb-slot-${slot.key}`}
                                type="button"
                                aria-label={`Bind ${slot.label}`}
                                className={`keybind-capture-btn ${listening ? "listening" : ""}`}
                                onClick={() =>
                                  setListeningSlot(listening ? null : slot.key)
                                }
                              >
                                {listening ? "Press..." : keybindForm[slot.key]}
                              </button>
                            </div>
                          );
                        })}
                      </div>
                    </div>
                  ))}

                  <div
                    style={{
                      display: "flex",
                      justifyContent: "space-between",
                      alignItems: "center",
                    }}
                  >
                    <span className="metric-sub">
                      Stored in SQLite `keybind_profiles` · Zero OS keyloggers.
                    </span>
                    <div className="controls-row">
                      {saveNotice && <span className="save-feedback ok">{saveNotice}</span>}
                      {saveError && <span className="save-feedback err">{saveError}</span>}
                      <button id="btn-save-keybinds" type="submit" className="btn active">
                        Save Keybind Profile
                      </button>
                    </div>
                  </div>
                </form>
              )}

              {/* GRANULAR OPT-IN PLAYER DATA COLLECTION & SQLITE OUTBOX */}
              {tab === "privacy" && (
                <form
                  onSubmit={handleSaveTelemetryConsent}
                  style={{ display: "flex", flexDirection: "column", gap: 9 }}
                >
                  <span className="metric-sub">
                    100% Opt-In per category (all OFF by default). Never collects character names,
                    window titles, or screenshots.
                  </span>

                  <label className="checkbox-row">
                    <input
                      id="opt-exp-rates"
                      type="checkbox"
                      checked={telemetryConsent.opt_in_exp_rates}
                      onChange={async (e) => {
                        const next = {
                          ...telemetryConsent,
                          opt_in_exp_rates: e.target.checked,
                        };
                        setTelemetryConsent(next);
                        await overlayApi.updateTelemetryConsent(next);
                        setTelemetryPreview(await overlayApi.previewTelemetryPayload());
                      }}
                    />
                    Opt-In: Map EXP/hr, Level, Class &amp; Party Benchmarks
                  </label>
                  <label className="checkbox-row">
                    <input
                      id="opt-economy"
                      type="checkbox"
                      checked={telemetryConsent.opt_in_economy}
                      onChange={async (e) => {
                        const next = {
                          ...telemetryConsent,
                          opt_in_economy: e.target.checked,
                        };
                        setTelemetryConsent(next);
                        await overlayApi.updateTelemetryConsent(next);
                        setTelemetryPreview(await overlayApi.previewTelemetryPayload());
                      }}
                    />
                    Opt-In: Meso/hr, Potion Spend/hr &amp; Ammo Burn Economy
                  </label>
                  <label className="checkbox-row">
                    <input
                      id="opt-drops"
                      type="checkbox"
                      checked={telemetryConsent.opt_in_drops_etcs}
                      onChange={async (e) => {
                        const next = {
                          ...telemetryConsent,
                          opt_in_drops_etcs: e.target.checked,
                        };
                        setTelemetryConsent(next);
                        await overlayApi.updateTelemetryConsent(next);
                        setTelemetryPreview(await overlayApi.previewTelemetryPayload());
                      }}
                    />
                    Opt-In: Monster Drops &amp; Quest ETC Trends
                  </label>
                  <label className="checkbox-row">
                    <input
                      id="opt-build"
                      type="checkbox"
                      checked={telemetryConsent.opt_in_build_keybinds}
                      onChange={async (e) => {
                        const next = {
                          ...telemetryConsent,
                          opt_in_build_keybinds: e.target.checked,
                        };
                        setTelemetryConsent(next);
                        await overlayApi.updateTelemetryConsent(next);
                        setTelemetryPreview(await overlayApi.previewTelemetryPayload());
                      }}
                    />
                    Opt-In: Class Skill &amp; Keybind Layout Meta
                  </label>
                  <label className="checkbox-row">
                    <input
                      id="opt-diag"
                      type="checkbox"
                      checked={telemetryConsent.opt_in_parser_diagnostics}
                      onChange={async (e) => {
                        const next = {
                          ...telemetryConsent,
                          opt_in_parser_diagnostics: e.target.checked,
                        };
                        setTelemetryConsent(next);
                        await overlayApi.updateTelemetryConsent(next);
                        setTelemetryPreview(await overlayApi.previewTelemetryPayload());
                      }}
                    />
                    Opt-In: HUD Parser Confidence &amp; Scale Reliability
                  </label>

                  <div className="form-grid">
                    <div className="field">
                      <label>Anonymous Client Token</label>
                      <div className="diag-actions">
                        <span className="keycap-badge">{telemetryConsent.anonymous_client_id}</span>
                        <button
                          type="button"
                          className="btn"
                          onClick={() => void handleRotateAnonId()}
                        >
                          Rotate ID
                        </button>
                      </div>
                    </div>
                    <div className="field">
                      <label htmlFor="ingest-url">Community Ingest URL (Optional)</label>
                      <input
                        id="ingest-url"
                        type="text"
                        placeholder="Local SQLite staging only"
                        value={telemetryConsent.ingest_endpoint}
                        onChange={(e) =>
                          setTelemetryConsent({
                            ...telemetryConsent,
                            ingest_endpoint: e.target.value,
                          })
                        }
                      />
                    </div>
                  </div>

                  <div className="vital-head">
                    <span className="metric-label">
                      Exact Scrubbed Payload Preview (SQLite Queued: {telemetryOutbox.length})
                    </span>
                    {telemetryOutbox.length > 0 && (
                      <button
                        type="button"
                        className="btn"
                        onClick={() => void handleClearTelemetryQueue()}
                      >
                        Clear Queue
                      </button>
                    )}
                  </div>
                  <pre className="json-preview-box" aria-label="Telemetry payload preview">
                    {telemetryPreview
                      ? JSON.stringify(telemetryPreview, null, 2)
                      : "0 categories opted in — nothing collected or queued."}
                  </pre>

                  <div
                    style={{
                      display: "flex",
                      justifyContent: "flex-end",
                      alignItems: "center",
                      gap: 8,
                    }}
                  >
                    {saveNotice && <span className="save-feedback ok">{saveNotice}</span>}
                    {saveError && <span className="save-feedback err">{saveError}</span>}
                    <button id="btn-save-privacy" type="submit" className="btn active">
                      Save Opt-In Choices
                    </button>
                  </div>
                </form>
              )}

              {/* STRUCTURED MCM-* ERROR CODES & PERSISTENT DIAGNOSTIC LOGS */}
              {tab === "errors" && (
                <div
                  style={{ display: "flex", flexDirection: "column", gap: 8 }}
                  aria-label="Diagnostic logs and error codes"
                >
                  <div className="vital-head">
                    <span className="metric-sub tabular">
                      Log file: <strong>{logFilePath || "%APPDATA%\\MapleClassicMeter\\mcm.log"}</strong>
                    </span>
                    <div className="controls-row">
                      <button
                        type="button"
                        className="btn"
                        onClick={() =>
                          void overlayApi.listDiagnosticLogs().then((l) => setDiagLogs(l))
                        }
                      >
                        Refresh
                      </button>
                      <button
                        type="button"
                        className="btn"
                        onClick={() => void handleClearDiagLogs()}
                      >
                        Clear Logs
                      </button>
                    </div>
                  </div>

                  <div className="buddy-list" style={{ maxHeight: 190 }}>
                    {diagLogs.length === 0 ? (
                      <div className="buddy-card">
                        <span className="metric-sub">
                          0 warnings or errors recorded in current session.
                        </span>
                      </div>
                    ) : (
                      diagLogs.map((entry) => (
                        <div className="buddy-card" key={entry.seq}>
                          <div className="buddy-head">
                            <span className="buddy-title tabular">
                              <span
                                className={
                                  entry.severity === "Error"
                                    ? "keep-badge"
                                    : entry.severity === "Warn"
                                      ? "warn-badge"
                                      : "in-progress-badge"
                                }
                              >
                                {entry.code}
                              </span>{" "}
                              {entry.title}
                              {entry.occurrences > 1 ? ` (×${entry.occurrences})` : ""}
                            </span>
                            <span className="level-tag">{entry.subsystem}</span>
                          </div>
                          <span className="metric-sub">{entry.detail}</span>
                          <span className="metric-sub" style={{ color: "var(--accent-gold)" }}>
                            Fix: {entry.remediation}
                          </span>
                        </div>
                      ))
                    )}
                  </div>

                  <details className="other-niche-details" open>
                    <summary>MCM-* Error Code Reference Catalog ({errorCatalog.length})</summary>
                    <div className="buddy-list" style={{ maxHeight: 180, marginTop: 6 }}>
                      {errorCatalog.map((spec) => (
                        <div className="buddy-card" key={spec.code}>
                          <div className="buddy-head">
                            <span className="buddy-title tabular">
                              <strong>{spec.code}</strong> · {spec.title}
                            </span>
                            <span className="level-tag">
                              {spec.subsystem} · {spec.severity}
                            </span>
                          </div>
                          <span className="metric-sub">Fix: {spec.remediation}</span>
                        </div>
                      ))}
                    </div>
                  </details>
                </div>
              )}

              {/* DEV MODE FRAME INSPECTOR */}
              {devMode && tab === "inspector" && (
                <>
                  <div className="dev-banner tabular">
                    <span>
                      <strong>DEV MODE</strong> · Tick #{diag?.tick_count ?? 0} (
                      {diag?.loop_interval_ms ?? 1000}ms)
                    </span>
                    <span>
                      {diag?.capture_backend ?? "Engine"} · {diag?.capture_method ?? "Mock"}
                    </span>
                  </div>

                  <div className="dev-grid tabular">
                    <div className="dev-cell">
                      <span className="metric-label">Target Window</span>
                      <span className="dev-val">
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
                        OCR:{" "}
                        {diag?.minimap_raw_ocr
                          ? `"${diag.minimap_raw_ocr}" → ${snap.map_name}`
                          : "(waiting for minimap OCR)"}
                      </div>
                    </div>
                  </div>

                  {isTauriRuntime() ? (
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
                      >
                        Scan Inventory Mesos ({keybindForm.inventory})
                      </button>
                      {snapshotNotice && <span className="metric-sub">{snapshotNotice}</span>}
                    </div>
                  ) : (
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
                    <div
                      className={`diag-result tabular ${selfTest.failures.length === 0 ? "ok" : "warn"}`}
                    >
                      <strong>
                        Rust WASM Self-Test: {selfTest.passed_cases}/{selfTest.total_cases} (
                        {selfTest.accuracy_pct.toFixed(1)}%) in {selfTest.elapsed_ms.toFixed(1)} ms
                      </strong>
                    </div>
                  )}

                  {pngInspect && (
                    <div
                      className={`diag-result tabular ${pngInspect.reading.quality === "Valid" ? "ok" : "warn"}`}
                    >
                      <strong>
                        PNG Parse ({pngInspect.reading.quality}) · {pngInspect.reading.parse_us} μs
                      </strong>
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
            </section>
          )}

          {/* PLUGIN 2: UNIFIED MAP BUDDY (SPOTS, SEARCH, QUESTS + OCR TUTORIAL, SAFE SELL) */}
          {plugin === "map-buddy" && (
            <section className="panel" aria-label="Maple Map Buddy companion">
              <div className="tab-bar">
                <div className="tab-group" style={{ flexWrap: "wrap" }}>
                  <button
                    type="button"
                    className={`btn ${buddySubTab === "for-you" ? "active" : ""}`}
                    onClick={() => setBuddySubTab("for-you")}
                  >
                    For You (LV {snap.level})
                  </button>
                  <button
                    type="button"
                    className={`btn ${buddySubTab === "search" ? "active" : ""}`}
                    onClick={() => setBuddySubTab("search")}
                  >
                    Search ({(buddyData?.monsters.length ?? 0) + (buddyData?.maps.length ?? 0)})
                  </button>
                  <button
                    type="button"
                    className={`btn ${buddySubTab === "quests" ? "active" : ""}`}
                    onClick={() => setBuddySubTab("quests")}
                  >
                    Quests ({completedQuestCount}/{allQuests.length})
                  </button>
                  <button
                    type="button"
                    className={`btn ${buddySubTab === "safe-sell" ? "active" : ""}`}
                    onClick={() => setBuddySubTab("safe-sell")}
                  >
                    Safe Sell ({safeToSellCount}/{filteredSafeSell.length})
                  </button>
                  <button
                    type="button"
                    className={`btn ${buddySubTab === "pricer" ? "active" : ""}`}
                    onClick={() => setBuddySubTab("pricer")}
                  >
                    Auto-Pricer
                  </button>
                  <button
                    type="button"
                    className={`btn ${buddySubTab === "market" ? "active" : ""}`}
                    onClick={() => setBuddySubTab("market")}
                  >
                    Market Watch ({marketWatches.length})
                    {triggeredWatches.length > 0 && (
                      <span className="plugin-badge">!</span>
                    )}
                  </button>
                </div>
                <div className="controls-row">
                  <button
                    id="btn-toggle-auto-worldmap"
                    type="button"
                    className={`btn ${sessionForm.auto_open_world_map ? "active" : ""}`}
                    onClick={() => void handleToggleAutoWorldMap()}
                    title="Toggle auto-switching to Map Buddy when opening World Map in-game"
                  >
                    Auto {keybindForm.world_map}: {sessionForm.auto_open_world_map ? "ON" : "OFF"}
                  </button>
                  <button
                    id="btn-toggle-quest-tutorial"
                    type="button"
                    className={`btn ${showQuestTutorial ? "active" : ""}`}
                    onClick={() => setShowQuestTutorial((v) => !v)}
                  >
                    {showQuestTutorial ? "Hide Guide" : "? Guide"}
                  </button>
                  <span className="metric-sub">From: {snap.map_name}</span>
                </div>
              </div>

              {showQuestTutorial && (
                <div
                  className="quest-tutorial-box"
                  role="region"
                  aria-label="Quest OCR sync tutorial"
                >
                  <div className="vital-head">
                    <strong style={{ fontSize: 11.5, color: "var(--accent-gold)" }}>
                      Map Buddy &amp; Quest OCR Quick Guide (Listed Steps)
                    </strong>
                    <span className="metric-sub">Find Spot → Walk Route → Sync Quests</span>
                  </div>
                  <ol className="tutorial-ordered-list">
                    <li>
                      <strong>Find Any Mob or Map &amp; Go There (Search):</strong> Type a monster,
                      map, or drop name to see where it spawns and follow the{" "}
                      <strong>Portal Route</strong> from <strong>{snap.map_name}</strong>.
                    </li>
                    <li>
                      <strong>Check Economic Spots (For You):</strong> Enter{" "}
                      <strong>Your Accuracy</strong> &amp; <strong>Avg Damage</strong> below to see
                      your exact <strong>Hit %</strong> and <strong>Hits-to-Kill</strong> before
                      walking over.
                    </li>
                    <li>
                      <strong>OCR Completed Quests (Quests tab):</strong> Press <strong>Q</strong>{" "}
                      in MapleStory → click the <strong>Completed</strong> tab → click{" "}
                      <strong>✓ Scan Completed Tab (Q)</strong>{" "}
                      <em>(scroll down &amp; click Scan again to add more pages)</em>.
                    </li>
                    <li>
                      <strong>OCR Active Quests &amp; Check Safe Sell:</strong> Switch to{" "}
                      <strong>In Progress</strong> in-game → click{" "}
                      <strong>★ Scan Active / Available (Q)</strong>, then open{" "}
                      <strong>Safe Sell</strong> to see which ETCs are{" "}
                      <strong>SAFE TO SELL</strong>.
                    </li>
                    <li>
                      <strong>Hover &amp; Price -&gt; MesoWatch (Ctrl+Shift+C):</strong> Hover over
                      any item in Inventory (<strong>I</strong>) or FM so its dark tooltip shows,
                      then press <strong>Ctrl+Shift+C</strong> (or use <strong>Auto-Pricer</strong>)
                      to jump straight to <strong>MesoWatch</strong> / <strong>Cozy</strong> /{" "}
                      <strong>MeowDB</strong>.
                    </li>
                  </ol>
                </div>
              )}

              <div className="meowdb-launch-strip" aria-label="MeowDB context shortcuts">
                {popBookmarks.map((bm, idx) => (
                  <div key={`${bm.label}-${idx}`} style={{ display: "inline-flex", gap: 2 }}>
                    <button
                      type="button"
                      className={`btn ${idx === 0 ? "active" : ""}`}
                      onClick={() => void handleToggleWebOverlay(bm.url)}
                      title={`Open ${bm.label} (${bm.url}) in Pop-Browser`}
                    >
                      🌐 {bm.label}
                    </button>
                    {popBookmarks.length > 1 && idx >= 4 && (
                      <button
                        type="button"
                        className="btn"
                        aria-label={`Remove bookmark ${bm.label}`}
                        onClick={() => void handleRemovePopBookmark(idx)}
                      >
                        ×
                      </button>
                    )}
                  </div>
                ))}
                <button
                  type="button"
                  className="btn"
                  onClick={() => void handleToggleWebOverlay("https://meowdb.com/msclassic/maps")}
                >
                  🗺 Maps ({snap.map_name})
                </button>
                <button
                  type="button"
                  className="btn"
                  onClick={() =>
                    void handleToggleWebOverlay(
                      "https://meowdb.com/msclassic/tools/training-advisor"
                    )
                  }
                >
                  🎯 Training Advisor
                </button>
              </div>

              {buddySubTab !== "market" && buddySubTab !== "pricer" && (
                <div className="buddy-search-row">
                  <input
                    id="map-buddy-search"
                    type="text"
                    placeholder="Search monsters, maps, quests, or ETC drops (e.g. Wraith, Tablecloth, Icarus)..."
                    value={buddyQuery}
                    onChange={(e) => {
                      setBuddyQuery(e.target.value);
                      if (e.target.value.trim() && buddySubTab === "for-you") {
                        setBuddySubTab("search");
                      }
                    }}
                  />
                  {buddyQuery && (
                    <button
                      type="button"
                      className="btn"
                      onClick={() => setBuddyQuery("")}
                      title="Clear search filter"
                    >
                      Clear
                    </button>
                  )}
                </div>
              )}

              {buddySubTab === "for-you" && (
                <div className="spot-check-bar" aria-label="Spot accuracy and damage check">
                  <div className="field">
                    <label htmlFor="buddy-player-acc">Your Accuracy (Checks Hit %)</label>
                    <input
                      id="buddy-player-acc"
                      type="number"
                      min={1}
                      value={hitPlayerAcc}
                      onChange={(e) =>
                        setHitPlayerAcc(Math.max(1, Math.round(numOrZero(e.target.value))))
                      }
                    />
                  </div>
                  <div className="field">
                    <label htmlFor="buddy-avg-dmg">Avg Damage / Attack (Hits-to-Kill)</label>
                    <input
                      id="buddy-avg-dmg"
                      type="number"
                      min={1}
                      value={spotAvgDamage}
                      onChange={(e) =>
                        setSpotAvgDamage(Math.max(1, Math.round(numOrZero(e.target.value))))
                      }
                    />
                  </div>
                </div>
              )}

              {buddySubTab === "quests" && (
                <>
                  <div className="quest-scan-bar">
                    <button
                      id="btn-scan-completed-quests"
                      type="button"
                      className="btn active"
                      onClick={() => void handleScanQuestWindow("completed")}
                      title="Open Quest Log (Q) -> Completed tab in MapleStory, then click to mark visible quests Completed"
                    >
                      ✓ Scan Completed Tab (Q)
                    </button>
                    <button
                      id="btn-scan-active-quests"
                      type="button"
                      className="btn"
                      onClick={() => void handleScanQuestWindow("in_progress")}
                      title="Open Quest Log (Q) -> In Progress or Available tab in MapleStory, then click to track active quests"
                    >
                      ★ Scan Active / Available (Q)
                    </button>
                    {(completedQuestCount > 0 || inProgressQuestCount > 0) && (
                      <button
                        type="button"
                        className="btn"
                        onClick={() => void handleClearSyncedQuests()}
                        title="Reset synced Completed & In-Progress quests (e.g. when switching characters)"
                      >
                        Reset Quests
                      </button>
                    )}
                  </div>

                  {questScanNotice && (
                    <span className="metric-sub tabular">{questScanNotice}</span>
                  )}

                  <div className="quest-filter-row">
                    <div className="tab-group" style={{ flexWrap: "wrap" }}>
                      <button
                        type="button"
                        className={`btn ${questFilter === "all" ? "active" : ""}`}
                        onClick={() => setQuestFilter("all")}
                      >
                        All ({allQuests.length})
                      </button>
                      <button
                        type="button"
                        className={`btn ${questFilter === "in-progress" ? "active" : ""}`}
                        onClick={() => setQuestFilter("in-progress")}
                      >
                        In Progress ({inProgressQuestCount})
                      </button>
                      <button
                        type="button"
                        className={`btn ${questFilter === "available" ? "active" : ""}`}
                        onClick={() => setQuestFilter("available")}
                      >
                        Available LV {snap.level} ({availableQuestCount})
                      </button>
                      <button
                        type="button"
                        className={`btn ${questFilter === "completed" ? "active" : ""}`}
                        onClick={() => setQuestFilter("completed")}
                      >
                        Completed ({completedQuestCount})
                      </button>
                    </div>
                  </div>
                </>
              )}

              {buddySubTab === "safe-sell" && (
                <div className="safe-sync-callout">
                  <span>
                    Synced with <strong>{completedQuestCount}</strong> Completed quest(s). Scan your{" "}
                    <strong>Completed (Q)</strong> tab to auto-unlock safe NPC sales:
                  </span>
                  <button
                    type="button"
                    className="btn active"
                    onClick={() => {
                      setBuddySubTab("quests");
                      setShowQuestTutorial(true);
                    }}
                  >
                    Open Quest OCR Sync (Q)
                  </button>
                </div>
              )}

              <div className="buddy-list">
                {buddySubTab === "for-you" &&
                  (buddyData?.for_you ?? []).map((rec) => {
                    const isMageClass = econBranch === "mage";
                    const hitPct = calcClientHitPct(
                      snap.level,
                      hitPlayerAcc,
                      rec.mob_level,
                      rec.mob_avoid ?? 0,
                      isMageClass || rec.acc_needed === 0
                    );
                    const mobHp = rec.mob_hp ?? 0;
                    const htk =
                      mobHp > 0 && spotAvgDamage > 0
                        ? Math.max(1, Math.ceil(mobHp / spotAvgDamage))
                        : null;
                    return (
                      <div className="buddy-card" key={`${rec.map_name}-${rec.primary_mob}`}>
                        <div className="buddy-head">
                          <span className="buddy-title">
                            {rec.map_name} · {rec.primary_mob} (Lv.{rec.mob_level})
                          </span>
                          <div className="controls-row">
                            {htk !== null && (
                              <span className="level-tag tabular">~{htk} hit kill</span>
                            )}
                            {hitPct >= 99.9 ? (
                              <span className="acc-badge tabular">
                                100% Hit ({rec.acc_needed} ACC)
                              </span>
                            ) : (
                              <span className="warn-badge tabular">
                                {hitPct.toFixed(0)}% Hit · Need {rec.acc_needed} ACC
                              </span>
                            )}
                          </div>
                        </div>
                        <span className="metric-sub tabular">
                          {mobHp > 0 ? `HP ${mobHp.toLocaleString()} · ` : ""}
                          {rec.mob_exp} EXP · {rec.terrain} · {rec.reason}
                        </span>
                        {rec.route_from_current.length > 1 && (
                          <div className="route-crumbs">
                            Route: {rec.route_from_current.join(" → ")}
                          </div>
                        )}
                      </div>
                    );
                  })}

                {buddySubTab === "search" && (
                  <>
                    {(buddyData?.monsters ?? []).map((m) => (
                      <div className="buddy-card" key={m.name}>
                        <div className="buddy-head">
                          <span className="buddy-title">
                            {m.name} (Lv.{m.level}) {m.undead ? "· Undead" : ""}
                          </span>
                          <span className="acc-badge tabular">
                            100% Hit: {m.acc_for_100_hit} ACC
                          </span>
                        </div>
                        <span className="metric-sub tabular">
                          HP {m.hp.toLocaleString()} · EXP {m.exp} · Avoid {m.avoid} · Drops:{" "}
                          {m.drops.join(", ")}
                        </span>
                        <span className="metric-sub">Maps: {m.spawn_maps.join(" · ")}</span>
                        {m.closest_route && m.closest_route.length > 1 && (
                          <div className="route-crumbs">
                            Route: {m.closest_route.join(" → ")}
                          </div>
                        )}
                      </div>
                    ))}
                    {(buddyData?.maps ?? []).map((mp) => (
                      <div className="buddy-card" key={mp.name}>
                        <div className="buddy-head">
                          <span className="buddy-title">
                            {mp.name} ({mp.region})
                          </span>
                          <span className="level-tag">{mp.terrain}</span>
                        </div>
                        <span className="metric-sub">
                          Mobs: {mp.monsters.join(", ") || "Town / Safe Zone"}
                        </span>
                        {mp.route_from_current.length > 1 && (
                          <div className="route-crumbs">
                            Route: {mp.route_from_current.join(" → ")}
                          </div>
                        )}
                      </div>
                    ))}
                    {qLower &&
                      filteredSafeSell.map((item) => (
                        <div className="buddy-card" key={`search-etc-${item.item_name}`}>
                          <div className="buddy-head">
                            <span className="buddy-title">
                              ETC: {item.item_name}{" "}
                              <span className="metric-sub tabular">
                                ({item.dropped_by} · {item.npc_price}m NPC)
                              </span>
                            </span>
                            {item.safe_to_sell ? (
                              <span className="sell-badge">SAFE TO SELL</span>
                            ) : (
                              <span className="keep-badge tabular">
                                KEEP {item.remaining_needed}
                              </span>
                            )}
                          </div>
                        </div>
                      ))}
                  </>
                )}

                {buddySubTab === "quests" &&
                  displayedQuests.map((qt) => (
                    <div className="buddy-card" key={qt.id}>
                      <div className="buddy-head">
                        <label className="checkbox-row">
                          <input
                            type="checkbox"
                            checked={qt.completed}
                            onChange={() => void handleToggleQuest(qt.id)}
                          />
                          <span className="buddy-title">
                            {qt.name} (Lv.{qt.min_level}+ · {qt.npc})
                          </span>
                        </label>
                        <div className="controls-row">
                          {qt.completed ? (
                            <span className="sell-badge">DONE</span>
                          ) : qt.in_progress ? (
                            <span className="in-progress-badge">IN PROGRESS</span>
                          ) : null}
                          {!qt.completed && (
                            <button
                              type="button"
                              className={`btn ${qt.in_progress ? "active" : ""}`}
                              onClick={() => void handleToggleQuestInProgress(qt.id)}
                              title="Pin or unpin quest as In Progress"
                            >
                              {qt.in_progress ? "Pinned" : "Track"}
                            </button>
                          )}
                          <span className="level-tag">{qt.region}</span>
                        </div>
                      </div>
                      <span className="metric-sub">
                        {qt.requirements.length > 0 ? (
                          <>
                            Needs:{" "}
                            {qt.requirements.map((r) => `${r.qty}× ${r.item_name}`).join(", ")} →{" "}
                          </>
                        ) : (
                          "Jump / Story Quest → "
                        )}
                        <strong>{qt.reward}</strong>
                      </span>
                    </div>
                  ))}

                {buddySubTab === "safe-sell" &&
                  filteredSafeSell.map((item) => (
                    <div className="buddy-card" key={item.item_name}>
                      <div className="buddy-head">
                        <span className="buddy-title">
                          {item.item_name}{" "}
                          <span className="metric-sub tabular">
                            ({item.dropped_by} · {item.npc_price}m NPC)
                          </span>
                        </span>
                        {item.safe_to_sell ? (
                          <span className="sell-badge">SAFE TO SELL</span>
                        ) : (
                          <span className="keep-badge tabular">KEEP {item.remaining_needed}</span>
                        )}
                      </div>
                      {item.usages.length === 0 ? (
                        <span className="metric-sub">
                          0 future Classic quests require this ETC.
                        </span>
                      ) : (
                        item.usages.map((u) => (
                          <label
                            className="checkbox-row"
                            key={u.quest_id}
                            style={{ fontSize: 11 }}
                          >
                            <input
                              type="checkbox"
                              checked={u.completed}
                              onChange={() => void handleToggleQuest(u.quest_id)}
                            />
                            <span>
                              {u.quest_name} (Lv.{u.min_level}+ · {u.qty}×)
                            </span>
                          </label>
                        ))
                      )}
                    </div>
                  ))}

                {buddySubTab === "pricer" && (
                  <div
                    style={{ display: "flex", flexDirection: "column", gap: 8 }}
                    aria-label="Inventory hover auto-pricer"
                  >
                    <div className="horiz-card">
                      <div className="vital-head">
                        <span className="metric-label">
                          Hover Tooltip Auto-Pricer (Ctrl+Shift+C -&gt; MesoWatch)
                        </span>
                        <span className="metric-sub">Copies Item Name + Opens Pop-Browser</span>
                      </div>
                      <span className="metric-sub">
                        Hover your mouse over any item in MapleStory Inventory (<strong>I</strong>)
                        or Free Market so its dark tooltip box appears, then press{" "}
                        <strong>Ctrl+Shift+C</strong> or click below:
                      </span>
                      <div className="diag-actions">
                        <button
                          id="btn-scan-hovered-item"
                          type="button"
                          className="btn active"
                          onClick={() => void handleScanHoveredItem(true)}
                        >
                          🔍 Scan Hovered Item &amp; Open Market (Ctrl+Shift+C)
                        </button>
                        <select
                          aria-label="Preferred price check site"
                          value={preferredPricerSite}
                          onChange={(e) =>
                            void handleChangePricerSite(e.target.value as PricerSiteId)
                          }
                          style={{
                            background: "var(--bg-canvas)",
                            color: "var(--text-primary)",
                            border: "1px solid var(--border-hairline)",
                            borderRadius: 4,
                            padding: "4px 6px",
                            fontSize: 11,
                          }}
                        >
                          <option value="mesowatch">Default: MesoWatch (maplestory.watch)</option>
                          <option value="meso_dot_watch">Default: Meso.watch</option>
                          <option value="cozy">Default: Cozy Market</option>
                          <option value="meowdb">Default: MeowDB Market</option>
                        </select>
                      </div>
                      <form onSubmit={handleManualPriceCheck} className="buddy-search-row">
                        <input
                          type="text"
                          aria-label="Manual item or tooltip text"
                          placeholder="Or type/paste item name or tooltip (e.g. Work Gloves (+3), Gloves for ATT 60%)..."
                          value={manualItemInput}
                          onChange={(e) => setManualItemInput(e.target.value)}
                        />
                        <button id="btn-manual-price-check" type="submit" className="btn">
                          Price Check
                        </button>
                      </form>
                      {pricerStatus && (
                        <span className="metric-sub tabular">{pricerStatus}</span>
                      )}
                    </div>

                    {pricedItem && (
                      <div className="buddy-card" aria-label="Priced item card">
                        <div className="buddy-head">
                          <span className="buddy-title">
                            {pricedItem.canonical_name}{" "}
                            <span className="level-tag">{pricedItem.category}</span>
                          </span>
                          <div className="controls-row">
                            {pricedItem.quest_safe_to_sell === true && (
                              <span className="sell-badge">SAFE TO SELL</span>
                            )}
                            {pricedItem.quest_safe_to_sell === false && (
                              <span className="keep-badge tabular">
                                KEEP {pricedItem.quest_remaining_qty}
                              </span>
                            )}
                            {pricedItem.diagnostic_code && (
                              <span className="warn-badge">{pricedItem.diagnostic_code}</span>
                            )}
                          </div>
                        </div>
                        {pricedItem.stat_summary.length > 0 && (
                          <span className="metric-sub tabular">
                            Stats: {pricedItem.stat_summary.join(" · ")}
                          </span>
                        )}
                        <div className="preset-row" style={{ marginTop: 4 }}>
                          <button
                            type="button"
                            className="btn active"
                            onClick={() =>
                              void handleToggleWebOverlay(pricedItem.links.mesowatch_url)
                            }
                          >
                            MesoWatch
                          </button>
                          <button
                            type="button"
                            className="btn"
                            onClick={() =>
                              void handleToggleWebOverlay(pricedItem.links.meso_dot_watch_url)
                            }
                          >
                            Meso.watch
                          </button>
                          <button
                            type="button"
                            className="btn"
                            onClick={() => void handleToggleWebOverlay(pricedItem.links.cozy_url)}
                          >
                            Cozy Market
                          </button>
                          <button
                            type="button"
                            className="btn"
                            onClick={() =>
                              void handleToggleWebOverlay(pricedItem.links.meowdb_url)
                            }
                          >
                            MeowDB
                          </button>
                          <button
                            type="button"
                            className="btn"
                            onClick={() => {
                              setMarketItemInput(pricedItem.canonical_name);
                              setMarketUrlInput(pricedItem.links.mesowatch_url);
                              setBuddySubTab("market");
                            }}
                          >
                            + Watch Price
                          </button>
                        </div>
                      </div>
                    )}

                    <form onSubmit={handleAddPopBookmark} className="horiz-card">
                      <span className="metric-label">
                        Pin Custom Site to Pop-Browser Bar (Discord, Guild Sheet, Tracker)
                      </span>
                      <div className="buddy-search-row">
                        <input
                          type="text"
                          aria-label="Custom bookmark label"
                          placeholder="Label (e.g. FM Owls)"
                          style={{ maxWidth: 135 }}
                          value={newBookmarkLabel}
                          onChange={(e) => setNewBookmarkLabel(e.target.value)}
                        />
                        <input
                          type="text"
                          aria-label="Custom bookmark URL"
                          placeholder="https://..."
                          value={newBookmarkUrl}
                          onChange={(e) => setNewBookmarkUrl(e.target.value)}
                        />
                        <button type="submit" className="btn">
                          + Pin Site
                        </button>
                      </div>
                    </form>
                  </div>
                )}

                {buddySubTab === "market" && (
                  <div style={{ display: "flex", flexDirection: "column", gap: 8 }}>
                    <form
                      onSubmit={handleAddMarketWatch}
                      className="horiz-card"
                      aria-label="Market watch form"
                    >
                      <span className="metric-label">
                        Persistent Market Watch (Survives MapleStory Restarts &amp; Alt Switches)
                      </span>
                      <div className="form-grid">
                        <div className="field">
                          <label htmlFor="mw-item-name">Item Name</label>
                          <input
                            id="mw-item-name"
                            type="text"
                            placeholder="e.g. Ilbi Throwing-Stars, Work Gloves"
                            value={marketItemInput}
                            onChange={(e) => setMarketItemInput(e.target.value)}
                          />
                        </div>
                        <div className="field">
                          <label htmlFor="mw-kind">Alert Condition</label>
                          <select
                            id="mw-kind"
                            value={marketKindInput}
                            onChange={(e) =>
                              setMarketKindInput(e.target.value as "buy_below" | "sell_above")
                            }
                          >
                            <option value="buy_below">Buy Alert (Price &lt;= Target)</option>
                            <option value="sell_above">Sell Alert (Price &gt;= Target)</option>
                          </select>
                        </div>
                        <div className="field">
                          <label htmlFor="mw-target">Target Price (Mesos)</label>
                          <input
                            id="mw-target"
                            type="number"
                            min={0}
                            value={marketTargetInput}
                            onChange={(e) =>
                              setMarketTargetInput(Math.round(numOrZero(e.target.value)))
                            }
                          />
                        </div>
                        <div className="field">
                          <label htmlFor="mw-url">Market / Tracker URL</label>
                          <input
                            id="mw-url"
                            type="text"
                            placeholder="https://meowdb.com/msclassic/market"
                            value={marketUrlInput}
                            onChange={(e) => setMarketUrlInput(e.target.value)}
                          />
                        </div>
                      </div>
                      <div className="buddy-search-row">
                        <input
                          id="mw-notes"
                          type="text"
                          placeholder="Optional note (e.g. FM Ch1 Rm2, Discord listing)"
                          value={marketNotesInput}
                          onChange={(e) => setMarketNotesInput(e.target.value)}
                        />
                        <button type="submit" className="btn active">
                          + Add Watch
                        </button>
                      </div>
                    </form>

                    <div className="horiz-card">
                      <div className="diag-actions">
                        <button
                          id="btn-scan-market-ocr"
                          type="button"
                          className="btn active"
                          onClick={() => void handleScanMarketScreen()}
                        >
                          Scan FM / Game Screen (OCR)
                        </button>
                        <button
                          type="button"
                          className="btn"
                          onClick={() =>
                            void handleToggleWebOverlay("https://meowdb.com/msclassic/market")
                          }
                        >
                          Open MeowDB Market (Ctrl+Shift+M)
                        </button>
                      </div>
                      <div className="buddy-search-row">
                        <input
                          type="text"
                          aria-label="Paste market listing text"
                          placeholder="Or paste FM / Discord listing text (e.g. Ilbi Throwing-Stars 8.2m)..."
                          value={marketPasteInput}
                          onChange={(e) => setMarketPasteInput(e.target.value)}
                        />
                        <button
                          type="button"
                          className="btn"
                          onClick={() => void handleCheckMarketText()}
                        >
                          Check Prices
                        </button>
                      </div>
                      {marketScanNotice && (
                        <span className="metric-sub tabular">{marketScanNotice}</span>
                      )}
                    </div>

                    {marketWatches.map((w) => (
                      <div className="buddy-card" key={w.id}>
                        <div className="buddy-head">
                          <span className="buddy-title">
                            {w.item_name}{" "}
                            <span className="metric-sub tabular">
                              ({w.watch_kind === "sell_above" ? "Sell >=" : "Buy <="}{" "}
                              {w.target_mesos.toLocaleString()}m)
                            </span>
                          </span>
                          <div className="controls-row">
                            {w.triggered ? (
                              <span className="sell-badge">ALERT HIT</span>
                            ) : (
                              <span className="level-tag">WATCHING</span>
                            )}
                            <button
                              type="button"
                              className="btn"
                              onClick={() =>
                                void handleToggleWebOverlay(
                                  w.market_url || "https://meowdb.com/msclassic/market"
                                )
                              }
                            >
                              Open
                            </button>
                            <button
                              type="button"
                              className="btn"
                              aria-label={`Delete watch ${w.item_name}`}
                              onClick={() => void handleDeleteMarketWatch(w.id)}
                            >
                              ×
                            </button>
                          </div>
                        </div>
                        <span className="metric-sub tabular">
                          Last seen:{" "}
                          {w.last_seen_mesos !== null
                            ? `${w.last_seen_mesos.toLocaleString()} mesos`
                            : "Not scanned yet"}
                          {w.notes ? ` · ${w.notes}` : ""}
                        </span>
                      </div>
                    ))}
                  </div>
                )}
              </div>
            </section>
          )}

          {/* PLUGIN 3: RUNELITE INFOBOX TIMERS & 100% HIT ACCURACY CALCULATOR */}
          {plugin === "timers" && (
            <section className="panel" aria-label="Buff timers and accuracy calculator">
              <div className="vital-head">
                <span className="metric-label">
                  RuneLite Infobox Buff &amp; Cooldown Timers (Click to Start / Stop)
                </span>
                <div className="controls-row">
                  <span className="metric-sub">Pulses under 10s</span>
                  <button
                    id="btn-toggle-timers-tutorial"
                    type="button"
                    className={`btn ${showTimersTutorial ? "active" : ""}`}
                    onClick={() => setShowTimersTutorial((v) => !v)}
                  >
                    {showTimersTutorial ? "Hide Guide" : "? Guide"}
                  </button>
                </div>
              </div>

              {showTimersTutorial && (
                <div
                  className="quest-tutorial-box"
                  role="region"
                  aria-label="Timers and accuracy tutorial"
                >
                  <div className="vital-head">
                    <strong style={{ fontSize: 11.5, color: "var(--accent-gold)" }}>
                      Timers &amp; Hit% Quick Guide (Listed Steps)
                    </strong>
                    <span className="metric-sub">Buff OCR + Accuracy Check</span>
                  </div>
                  <ol className="tutorial-ordered-list">
                    <li>
                      <strong>Automatic Top-Right Buff OCR:</strong> Keep MapleStory&apos;s
                      top-right buff &amp; potion icons uncovered—MCM reads live countdown digits
                      and flashes <strong>⚠ Buff / Potion Expiring</strong> at{" "}
                      <strong>&lt;= 10s</strong> across Full, Card, Bar, and Mini.
                    </li>
                    <li>
                      <strong>Manual Cooldown &amp; Buff Tiles:</strong> Click any tile below (
                      <em>Haste</em>, <em>Weapon Booster</em>, <em>Soul Arrow</em>,{" "}
                      <em>Magic Guard</em>, <em>Mana Elixir 30s CD</em>) to start or cancel a
                      manual timer.
                    </li>
                    <li>
                      <strong>100% Hit-Rate Check:</strong> Select any Classic monster and enter{" "}
                      <strong>Your Accuracy</strong> below to check your exact hit % before heading
                      to a higher-level map.
                    </li>
                  </ol>
                </div>
              )}
              <div className="infobox-grid">
                {CLASSIC_BUFF_TIMERS.map((b) => {
                  const rem = Math.max(0, (activeTimers[b.id] ?? 0) - nowSec);
                  const active = rem > 0;
                  const expiring = active && rem <= 10;
                  const boundKey = b.bindSlot ? keybindForm[b.bindSlot] : null;
                  return (
                    <button
                      key={b.id}
                      type="button"
                      className={`infobox-tile tabular ${active ? "active" : ""} ${expiring ? "expiring" : ""}`}
                      onClick={() => triggerBuffTimer(b)}
                    >
                      <div className="vital-head" style={{ width: "100%" }}>
                        <span style={{ fontSize: 11.5, fontWeight: 600 }}>{b.label}</span>
                        {boundKey && <span className="keycap-badge">{boundKey}</span>}
                      </div>
                      <span className="metric-sub">
                        {active ? fmtDuration(rem) : `${b.durationSecs}s · ${b.category}`}
                      </span>
                    </button>
                  );
                })}
              </div>

              <div className="section-divider">
                <div className="vital-head">
                  <span className="metric-label">100% Hit-Rate Accuracy Calculator</span>
                  {hitResult && (
                    <span className="acc-badge tabular">
                      Need {hitResult.acc_for_100} ACC · Current Hit{" "}
                      {hitResult.hit_rate_pct.toFixed(1)}%
                    </span>
                  )}
                </div>
                <div className="form-grid">
                  <div className="field">
                    <label htmlFor="hit-mob-select">Target Classic Monster</label>
                    <select
                      id="hit-mob-select"
                      value={hitMobName}
                      onChange={(e) => {
                        const found = (buddyData?.monsters ?? []).find(
                          (m) => m.name === e.target.value
                        );
                        setHitMobName(e.target.value);
                        if (found) {
                          setHitMobLv(found.level);
                          setHitMobAvoid(found.avoid);
                        }
                      }}
                    >
                      {(buddyData?.monsters ?? []).map((m) => (
                        <option key={m.name} value={m.name}>
                          {m.name} (Lv.{m.level} · {m.avoid} Avoid)
                        </option>
                      ))}
                    </select>
                  </div>
                  <div className="field">
                    <label htmlFor="hit-player-acc">Your Accuracy (LV {snap.level})</label>
                    <input
                      id="hit-player-acc"
                      type="number"
                      min={1}
                      value={hitPlayerAcc}
                      onChange={(e) =>
                        setHitPlayerAcc(Math.max(1, Math.round(numOrZero(e.target.value))))
                      }
                    />
                  </div>
                </div>
              </div>
            </section>
          )}
        </>
      )}

      <footer className="footer-note tabular">
        <span>Maple Classic Meter (MCM) · Classic Tooltip UI · Read-Only</span>
        <span>{runtimeLabel}</span>
      </footer>
    </main>
  );
}
