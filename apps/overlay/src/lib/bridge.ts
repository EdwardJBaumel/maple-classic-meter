import type {
  AmmoConfigInput,
  CharacterSummary,
  CompletedRun,
  CritRecoveryInput,
  DiagnosticLogEntry,
  ErrorCodeSpec,
  HitCalcResult,
  HudMode,
  KeybindMap,
  KeybindProfile,
  KeybindScanReport,
  MapBuddyResponse,
  MarketScanReport,
  MarketWatchInput,
  MarketWatchItem,
  ParsedItemTooltip,
  PersistedSettings,
  PopBrowserBookmark,
  PotionLoadoutInput,
  PricerPollState,
  PricerSiteId,
  QuestScanMode,
  QuestScanReport,
  QueuedTelemetryRecord,
  SafeSellItem,
  SessionSettingsInput,
  SessionSnapshot,
  SkillBenefitsInput,
  TelemetryConsent,
  VitalsEvent,
} from "../types";

export const DEFAULT_KEYBINDS: KeybindMap = {
  inventory: "I",
  world_map: "W",
  equip: "E",
  stats: "S",
  skills: "K",
  key_config: "\\",
  primary_attack: "Ctrl",
  jump: "Alt",
  pickup: "Z",
  hp_potion: "End",
  mp_potion: "PgDn",
  mana_elixir: "Del",
  haste: "Shift",
  booster: "Ins",
  soul_arrow: "Home",
  magic_guard: "Home",
  meditation: "PgUp",
  bless: "PgUp",
  rage: "Home",
};

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && Boolean(window.__TAURI_INTERNALS__);
}

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

function mockAccFor100(playerLv: number, mobLv: number, mobAvoid: number): number {
  const diff = Math.max(0, mobLv - playerLv);
  const raw =
    diff === 0 ? mobAvoid * (55.0 / 15.0) : mobAvoid * (55.0 / 15.0 + (2.0 * diff) / 15.0);
  return Math.max(1, Math.ceil(raw));
}

function mockHitRate(playerLv: number, playerAcc: number, mobLv: number, mobAvoid: number): number {
  if (mobAvoid === 0) return 100;
  const diff = Math.max(0, mobLv - playerLv);
  const acc100 = mobAvoid * (55.0 / 15.0 + (2.0 * diff) / 15.0);
  const acc0 = acc100 * (18.0 / 55.0);
  if (playerAcc >= acc100) return 100;
  if (playerAcc <= acc0) return 0;
  return Math.min(100, Math.max(0, ((playerAcc - acc0) / (acc100 - acc0)) * 100));
}

const MOCK_QUESTS = [
  {
    id: "roger_apple",
    name: "Roger's Apple",
    min_level: 1,
    npc: "Roger",
    region: "Maple Island",
    requirements: [],
    reward: "Red Potion x3 + Apple x3",
  },
  {
    id: "maya_medicine",
    name: "Maya and the Weird Medicine",
    min_level: 15,
    npc: "Maya",
    region: "Henesys",
    requirements: [{ item_name: "Squishy Liquid", qty: 50 }],
    reward: "Brown Bamboo Hat + 2,200 EXP",
  },
  {
    id: "ming_worry_1",
    name: "Mrs. Ming Ming's First Worry",
    min_level: 15,
    npc: "Mrs. Ming Ming",
    region: "Henesys",
    requirements: [
      { item_name: "Slime Bubble", qty: 20 },
      { item_name: "Bubbling's Huge Bubble", qty: 50 },
      { item_name: "Pig's Ribbon", qty: 100 },
    ],
    reward: "3,500 EXP + Fame",
  },
  {
    id: "ming_worry_2",
    name: "Mrs. Ming Ming's Second Worry",
    min_level: 21,
    npc: "Mrs. Ming Ming",
    region: "Henesys",
    requirements: [
      { item_name: "Pig's Head", qty: 10 },
      { item_name: "Octopus Leg", qty: 30 },
    ],
    reward: "Ribbon Pig Headband + 6,000 EXP",
  },
  {
    id: "arwen_glass_shoe",
    name: "Arwen and the Glass Shoes",
    min_level: 22,
    npc: "Arwen the Fairy",
    region: "Ellinia",
    requirements: [
      { item_name: "Stump's Teardrop", qty: 1 },
      { item_name: "Fire Boar's Tooth", qty: 50 },
    ],
    reward: "Fairy's Wand / 7,000 EXP",
  },
  {
    id: "jane_alchemist",
    name: "Jane and the Wild Boar",
    min_level: 25,
    npc: "Jane",
    region: "Lith Harbor",
    requirements: [
      { item_name: "Wild Boar's Tooth", qty: 100 },
      { item_name: "Horny Mushroom Cap", qty: 120 },
    ],
    reward: "60% Gloves for ATT / Weapon Scroll + Potion Shop",
  },
  {
    id: "sabitrama_diet",
    name: "Sabitrama and the Diet Medicine",
    min_level: 25,
    npc: "Sabitrama",
    region: "Sleepywood",
    requirements: [],
    reward: "Overall Armor for DEX 60% / 10%",
  },
  {
    id: "wetbottom_sauna",
    name: "Mr. Wetbottom's Secret Book",
    min_level: 30,
    npc: "Mr. Wetbottom",
    region: "Sleepywood",
    requirements: [
      { item_name: "Lupin's Banana", qty: 50 },
      { item_name: "Curse Eye Tail", qty: 50 },
      { item_name: "Pig's Head", qty: 5 },
    ],
    reward: "Sauna Robe (Lv 30 Overall)",
  },
  {
    id: "icarus_balloon",
    name: "Icarus and the Balloon",
    min_level: 32,
    npc: "Icarus",
    region: "Kerning City",
    requirements: [
      { item_name: "Tablecloth", qty: 100 },
      { item_name: "Alligator Skin Pouch", qty: 10 },
    ],
    reward: "13,000 EXP + Unlocks Flying Pill",
  },
  {
    id: "rowen_cursed_dolls",
    name: "Rowen the Fairy and the Cursed Dolls",
    min_level: 35,
    npc: "Rowen the Fairy",
    region: "Ellinia",
    requirements: [{ item_name: "Cursed Doll", qty: 600 }],
    reward: "Gloves for ATK 60% / 10% + Fame",
  },
  {
    id: "florina_clang",
    name: "Special Taste of Florina Beach",
    min_level: 38,
    npc: "Riel",
    region: "Florina Beach",
    requirements: [
      { item_name: "Lorang Claw", qty: 100 },
      { item_name: "Clang Claw", qty: 100 },
    ],
    reward: "28,000 EXP + Sunrise Dew x15",
  },
  {
    id: "icarus_pill",
    name: "Icarus and the Flying Pill",
    min_level: 42,
    npc: "Icarus",
    region: "Kerning City",
    requirements: [
      { item_name: "Tablecloth", qty: 50 },
      { item_name: "Witch Grass Leaf", qty: 20 },
      { item_name: "Medicine With Weird Vibes", qty: 50 },
    ],
    reward: "Icarus Cape (Speed / Jump / Avoid)",
  },
  {
    id: "alcaster_cape",
    name: "Alcaster and the Dark Crystal",
    min_level: 55,
    npc: "Alcaster",
    region: "El Nath",
    requirements: [{ item_name: "Zombie's Lost Tooth", qty: 200 }],
    reward: "Unlocks Magic/Summoning Rock Shop",
  },
  {
    id: "scadur_fur_coat",
    name: "Scadur's New Fur Coat",
    min_level: 60,
    npc: "Scadur",
    region: "El Nath",
    requirements: [
      { item_name: "Hector's Tail", qty: 300 },
      { item_name: "White Pang's Tail", qty: 300 },
      { item_name: "Yeti's Horn", qty: 100 },
    ],
    reward: "65,000 EXP + Cape Warmness Scroll",
  },
];

const MOCK_ETCS = [
  { item_name: "Tablecloth", dropped_by: "Jr. Wraith", npc_price: 35 },
  { item_name: "Alligator Skin Pouch", dropped_by: "Ligator", npc_price: 30 },
  { item_name: "Medicine With Weird Vibes", dropped_by: "Wraith", npc_price: 45 },
  { item_name: "Big Tablecloth", dropped_by: "Wraith", npc_price: 55 },
  { item_name: "Squishy Liquid", dropped_by: "Slime / Bubbling", npc_price: 5 },
  { item_name: "Wild Boar's Tooth", dropped_by: "Wild Boar", npc_price: 22 },
  { item_name: "Horny Mushroom Cap", dropped_by: "Horny Mushroom", npc_price: 17 },
  { item_name: "Curse Eye Tail", dropped_by: "Curse Eye", npc_price: 35 },
  { item_name: "Cursed Doll", dropped_by: "Zombie Lupin", npc_price: 40 },
  { item_name: "Lorang Claw", dropped_by: "Lorang", npc_price: 42 },
  { item_name: "Zombie's Lost Tooth", dropped_by: "Coolie Zombie", npc_price: 65 },
];

const MOCK_ERROR_CATALOG: ErrorCodeSpec[] = [
  {
    code: "MCM-CAP-101",
    severity: "Warn",
    subsystem: "Capture",
    title: "MapleStory window not attached",
    remediation: "Launch MapleStory Classic World; MCM attaches to MapleStoryClass.",
  },
  {
    code: "MCM-CAP-103",
    severity: "Error",
    subsystem: "Capture",
    title: "All-black capture frame (exclusive fullscreen)",
    remediation: "Press Alt+Enter in MapleStory to switch to Windowed or Borderless mode.",
  },
  {
    code: "MCM-OCR-201",
    severity: "Error",
    subsystem: "Ocr",
    title: "Windows Media OCR engine unavailable",
    remediation: "Install the English (en-US) OCR pack under Windows Language Settings.",
  },
  {
    code: "MCM-PRC-301",
    severity: "Warn",
    subsystem: "Pricer",
    title: "No hovered item tooltip detected on screen",
    remediation: "Hover over an item in Inventory (I) or FM so its tooltip box shows first.",
  },
  {
    code: "MCM-PRC-302",
    severity: "Info",
    subsystem: "Pricer",
    title: "Unlisted item title read via raw OCR",
    remediation: "Verify item spelling in Auto-Pricer before jumping to MesoWatch.",
  },
  {
    code: "MCM-DB-403",
    severity: "Info",
    subsystem: "Database",
    title: "Active character profile switched",
    remediation: "Class, Potions, Quests, Safe Sell, and Keybinds swapped to active IGN.",
  },
  {
    code: "MCM-HK-501",
    severity: "Warn",
    subsystem: "Hotkeys",
    title: "Global shortcut registration conflict",
    remediation: "Another app claimed a Ctrl+Shift hotkey; use HUD buttons or close it.",
  },
  {
    code: "MCM-WEB-601",
    severity: "Error",
    subsystem: "PopBrowser",
    title: "Invalid Pop-Browser URL",
    remediation: "Enter a valid https:// URL (e.g. https://meso.watch).",
  },
];

/** Browser-only deterministic simulator fallback so `npm run dev` works without Tauri. */
class BrowserSimulator {
  private paused = false;
  private tick = 0;
  private activeSecs = 0;
  private level = 49;
  private expCap = 655_200;
  private exp = 245_000;
  private expGained = 0;
  private hp = 2380;
  private hpMax = 2500;
  private mp = 720;
  private mpMax = 800;
  private grossMesos = 0;
  private hpPots = 0;
  private mpPots = 0;
  private skillHeals = 0;
  private hpPotCost = 0;
  private mpPotCost = 0;
  private hpRestored = 0;
  private mpRestored = 0;
  private hitsTaken = 0;
  private totalHpLost = 0;
  private casts = 0;
  private ammoCost = 0;
  private mapName = "Forgotten Hollow";
  private className = "Assassin";
  private partySize = 1;
  private autoDetectParty = true;
  private noResetOnMapChange = false;
  private idlePauseMs = 15_000;
  private hudOpacity = 100;
  private devMode = false;
  private hudMode: HudMode = "expanded";
  private classicTheme = true;
  private dockToGame = false;
  private autoHideOnBlur = false;
  private autoOpenWorldMap = false;
  private activeCharacter = "Default";
  private clickThrough = false;
  private hotkeysEnabled = true;
  private webOverlayOpen = false;
  private lastWebOverlayUrl = "https://maplestory.watch/";
  private preferredPricerSite: PricerSiteId = "mesowatch";
  private popBrowserBookmarks: PopBrowserBookmark[] = [
    { label: "MesoWatch", url: "https://maplestory.watch/" },
    { label: "Meso.watch", url: "https://meso.watch/" },
    { label: "MeowDB", url: "https://meowdb.com/msclassic/" },
    { label: "Cozy Market", url: "https://cozy.markets/" },
  ];
  private lastPricedItem: ParsedItemTooltip | null = null;
  private lastPricerStatus = "";
  private diagLogs: DiagnosticLogEntry[] = [
    {
      seq: 1,
      timestamp_ms: Date.now(),
      code: "MCM-DB-403",
      severity: "Info",
      subsystem: "Database",
      title: "Active character profile switched",
      detail: "Loaded profile 'Default'",
      remediation: "Class, Potions, Quests, Safe Sell, and Keybinds swapped to active IGN.",
      occurrences: 1,
    },
  ];
  private buffAlertEnabled = true;
  private customWindowSizes: Record<string, [number, number]> = {};
  private completedQuests: string[] = [];
  private inProgressQuests: string[] = [];
  private lastQuestScanReport: QuestScanReport | null = null;
  private lastMarketScanReport: MarketScanReport | null = null;
  private charSlots: Record<
    string,
    {
      name: string;
      class_name: string;
      last_level: number;
      ammo: AmmoConfigInput;
      crit_recovery: CritRecoveryInput;
      skill_benefits: SkillBenefitsInput;
      potion_loadout: PotionLoadoutInput;
      completed_quest_ids: string[];
      in_progress_quest_ids: string[];
      keybind_profile_name: string;
      updated_at_ms: number;
    }
  > = {};
  private marketWatches: MarketWatchItem[] = [
    {
      id: "mw-seed-ilbi",
      item_name: "Ilbi Throwing-Stars",
      watch_kind: "buy_below",
      target_mesos: 8_500_000,
      market_url: "https://meowdb.com/msclassic/market",
      last_seen_mesos: null,
      triggered: false,
      notes: "FM Ch1 Target",
      updated_at_ms: Date.now(),
    },
  ];
  private keybindProfiles: KeybindProfile[] = [
    {
      id: 1,
      profile_name: "Default Classic",
      class_name: "Assassin",
      is_active: true,
      bindings: { ...DEFAULT_KEYBINDS },
      updated_at_ms: Date.now(),
    },
  ];
  private telemetryConsent: TelemetryConsent = {
    anonymous_client_id: "anon-sim-7f3a91c2",
    opt_in_exp_rates: false,
    opt_in_economy: false,
    opt_in_drops_etcs: false,
    opt_in_build_keybinds: false,
    opt_in_parser_diagnostics: false,
    ingest_endpoint: "",
  };
  private telemetryOutbox: QueuedTelemetryRecord[] = [];
  private potionLoadout: PotionLoadoutInput = {
    hp_potion_name: "Meat",
    hp_restore: 160,
    hp_price_mesos: 80,
    mp_potion_name: "Lemon",
    mp_restore: 150,
    mp_is_percent: false,
    mp_restore_pct: 50,
    mp_price_mesos: 150,
  };
  private critRecovery: CritRecoveryInput = {
    enabled: true,
    crit_chance: 0.2,
    hits_per_cast: 2,
    proc_chance: 1.0,
    avg_heal_hp: 250,
    use_expected_offset_credit: false,
  };
  private skillBenefits: SkillBenefitsInput = {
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
  private events: VitalsEvent[] = [];
  private sparkline: { elapsed_secs: number; exp_per_hr: number; net_mesos_per_hr: number }[] = [];
  private history: CompletedRun[] = [
    {
      id: 1,
      started_at_ms: Date.now() - 3_600_000,
      ended_at_ms: Date.now() - 2_700_000,
      active_secs: 900,
      map_name: "Forgotten Hollow",
      level_start: 49,
      level_end: 49,
      class_name: "Assassin",
      party_size: 1,
      exp_gained: 79_420,
      exp_per_hr: 317_680,
      gross_mesos: 41_200,
      potion_cost: 6_300,
      ammo_cost: 22_800,
      etc_value: 4_850,
      net_mesos_per_hr: 67_800,
      notes: "Solo Kumbi",
    },
    {
      id: 2,
      started_at_ms: Date.now() - 7_200_000,
      ended_at_ms: Date.now() - 6_300_000,
      active_secs: 900,
      map_name: "Lorang and Clang",
      level_start: 49,
      level_end: 49,
      class_name: "Assassin",
      party_size: 1,
      exp_gained: 64_100,
      exp_per_hr: 256_400,
      gross_mesos: 33_500,
      potion_cost: 8_400,
      ammo_cost: 19_200,
      etc_value: 2_600,
      net_mesos_per_hr: 34_000,
      notes: "Meat + Lemon",
    },
  ];
  private ammo: AmmoConfigInput = {
    enabled: false,
    skill_name: "Lucky Seven",
    mp_per_cast: 16,
    mesos_per_cast: 33,
    refund_rate: 0.25,
  };

  step(): SessionSnapshot {
    const effHpHeal = Math.max(
      1,
      Math.round(
        this.potionLoadout.hp_restore *
          (1 + Math.max(0, this.skillBenefits.improved_hp_recovery_bonus_pct) / 100)
      )
    );
    const effMpHeal = this.potionLoadout.mp_is_percent
      ? Math.max(1, Math.round((this.mpMax * this.potionLoadout.mp_restore_pct) / 100))
      : Math.max(
          1,
          Math.round(
            this.potionLoadout.mp_restore *
              (1 + Math.max(0, this.skillBenefits.improved_mp_recovery_bonus_pct) / 100)
          )
        );

    if (!this.paused) {
      this.tick += 1;
      this.activeSecs += 1;
      const mobExp = [133, 107, 98, 107, 0][this.tick % 5];
      if (mobExp > 0) {
        this.exp += mobExp;
        this.expGained += mobExp;
        const c = this.tick % 4 === 0 ? 1 : 2;
        const mpSpend = c * this.ammo.mp_per_cast;
        this.mp = Math.max(0, this.mp - mpSpend);
        if (this.ammo.enabled) {
          const perCast = this.skillBenefits.soul_arrow_enabled ? 0 : this.ammo.mesos_per_cast;
          const cost = Math.round(c * perCast * (1 - this.ammo.refund_rate));
          this.casts += c;
          this.ammoCost += cost;
          this.pushEvent({ AmmoCast: { casts: c, mp_spent: mpSpend, cost_mesos: cost } });
        }
        this.grossMesos += 145 + (this.tick % 4) * 40;
      }
      if (this.tick % 7 === 0) {
        const dmg = 95 + (this.tick % 3) * 25;
        this.hp = Math.max(400, this.hp - dmg);
        this.hitsTaken += 1;
        this.totalHpLost += dmg;
      }
      if (this.tick % 19 === 0 && this.hp + 250 <= this.hpMax) {
        this.hp = Math.min(this.hpMax, this.hp + 250);
        this.mp = Math.min(this.mpMax, this.mp + 80);
        this.skillHeals += 1;
        this.pushEvent({ SkillHeal: { delta: 250, pct_of_max: 10.0 } });
      } else if (this.hp <= 2050) {
        this.hp = Math.min(this.hpMax, this.hp + effHpHeal);
        this.hpPots += 1;
        this.hpPotCost += this.potionLoadout.hp_price_mesos;
        this.hpRestored += effHpHeal;
        this.pushEvent({
          HpPotion: {
            delta: effHpHeal,
            matched_name: this.potionLoadout.hp_potion_name,
            cost_mesos: this.potionLoadout.hp_price_mesos,
          },
        });
      }
      if (this.mp <= 450) {
        this.mp = Math.min(this.mpMax, this.mp + effMpHeal);
        this.mpPots += 1;
        this.mpPotCost += this.potionLoadout.mp_price_mesos;
        this.mpRestored += effMpHeal;
        this.pushEvent({
          MpPotion: {
            delta: effMpHeal,
            matched_name: this.potionLoadout.mp_potion_name,
            cost_mesos: this.potionLoadout.mp_price_mesos,
          },
        });
      }
    }

    const hrs = Math.max(this.activeSecs / 3600, 1 / 3600);
    const expPerHr = this.expGained / hrs;
    const potTotal = this.hpPotCost + this.mpPotCost;
    const netMesos = this.grossMesos - potTotal - this.ammoCost;
    const netPerHr = netMesos / hrs;

    if (!this.paused && (this.activeSecs % 3 === 0 || this.sparkline.length === 0)) {
      this.sparkline.push({
        elapsed_secs: this.activeSecs,
        exp_per_hr: expPerHr,
        net_mesos_per_hr: netPerHr,
      });
      if (this.sparkline.length > 48) this.sparkline.shift();
    }

    const expPct = (this.exp / this.expCap) * 100;
    const remaining = Math.max(0, this.expCap - this.exp);
    const ttl = expPerHr > 1 ? Math.round((remaining / expPerHr) * 3600) : null;

    return {
      state: this.paused ? "ManuallyPaused" : "Running",
      map_name: this.mapName,
      in_town: false,
      character_name: this.activeCharacter,
      character_auto_detected: false,
      click_through: this.clickThrough,
      active_hud_mode: this.hudMode,
      class_name: this.className,
      party_size: this.partySize,
      auto_detect_party: this.autoDetectParty,
      no_reset_on_map_change: this.noResetOnMapChange,
      idle_pause_ms: this.idlePauseMs,
      crit_dps_multiplier:
        1 + this.critRecovery.crit_chance * Math.max(0, this.skillBenefits.crit_damage_mult - 1),
      level: this.level,
      hp: this.hp,
      hp_max: this.hpMax,
      mp: this.mp,
      mp_max: this.mpMax,
      exp: this.exp,
      exp_cap: this.expCap,
      exp_pct: expPct,
      active_secs: this.activeSecs,
      exp_gained: this.expGained,
      exp_per_hr: expPerHr,
      rolling_5m_exp_per_hr: expPerHr * (0.98 + (this.tick % 5) * 0.01),
      time_to_level_secs: ttl,
      estimated_kills_per_hr: expPerHr / 107,
      gross_mesos: this.grossMesos,
      gross_mesos_per_hr: this.grossMesos / hrs,
      potion_cost: potTotal,
      potion_cost_per_hr: potTotal / hrs,
      hp_potion_cost_per_hr: this.hpPotCost / hrs,
      mp_potion_cost_per_hr: this.mpPotCost / hrs,
      mesos_per_hp:
        this.hpRestored > 0
          ? this.hpPotCost / this.hpRestored
          : this.potionLoadout.hp_price_mesos / effHpHeal,
      mesos_per_mp:
        this.mpRestored > 0
          ? this.mpPotCost / this.mpRestored
          : this.potionLoadout.mp_price_mesos / effMpHeal,
      hits_taken: this.hitsTaken,
      hits_per_min: this.activeSecs > 0 ? this.hitsTaken / (this.activeSecs / 60) : 0,
      total_hp_lost: this.totalHpLost,
      avg_damage_per_hit: this.hitsTaken > 0 ? this.totalHpLost / this.hitsTaken : 0,
      detected_buff_secs: this.buffAlertEnabled
        ? [Math.max(3, 10 - (this.tick % 8)), 48, 165]
        : [],
      ammo_cost: this.ammoCost,
      ammo_cost_per_hr: this.ammoCost / hrs,
      etc_value: 0,
      net_mesos: netMesos,
      net_mesos_per_hr: netPerHr,
      economics: {
        hp_potions_used: this.hpPots,
        mp_potions_used: this.mpPots,
        skill_heals_detected: this.skillHeals,
        hp_potion_cost: this.hpPotCost,
        mp_potion_cost: this.mpPotCost,
        hp_restored_by_potions: this.hpRestored,
        mp_restored_by_potions: this.mpRestored,
        hits_taken: this.hitsTaken,
        total_hp_lost: this.totalHpLost,
        estimated_casts: this.casts,
        ammo_cost: this.ammoCost,
      },
      recent_events: [...this.events],
      sparkline: [...this.sparkline],
      inspector: {
        raw_text: `${this.level} [${this.hp}/${this.hpMax}] [${this.mp}/${this.mpMax}] ${this.exp.toLocaleString()} [${expPct.toFixed(2)}%]`,
        quality: "Valid",
        confidence: 0.94,
        parse_us: 380 + (this.tick % 90),
        scale_factor: 2.0,
        filter_mode: "BilinearFiltered",
        glyph_count: 34,
        valid_frames: this.tick,
        rejected_frames: 0,
      },
      diagnostics: {
        capture_backend: "Simulator",
        capture_method: "Mock",
        window_attached: false,
        ocr_available: true,
        hud_parser_source: "GlyphBank",
        status_roi_size: [640, 28],
        minimap_roi_size: [220, 32],
        minimap_raw_ocr: this.mapName,
        minimap_match_score: 1.0,
        minimap_preview_data_url: null,
        tick_count: this.tick,
        loop_interval_ms: this.paused ? 2000 : 1000,
        meso_synced: true,
        last_meso_balance: 1_592_500 + this.grossMesos,
        last_meso_status: "Synced (Sim)",
        sqlite_ok: false,
        saved_runs_count: this.history.length,
        world_map_open: false,
      },
    };
  }

  togglePause() {
    this.paused = !this.paused;
    return this.step();
  }

  reset() {
    if (this.activeSecs > 0 && this.expGained > 0) {
      const snap = this.step();
      this.history.unshift({
        id: this.history.length + 1,
        started_at_ms: Date.now() - this.activeSecs * 1000,
        ended_at_ms: Date.now(),
        active_secs: this.activeSecs,
        map_name: this.mapName,
        level_start: this.level,
        level_end: this.level,
        class_name: this.className,
        party_size: this.partySize,
        exp_gained: this.expGained,
        exp_per_hr: snap.exp_per_hr,
        gross_mesos: this.grossMesos,
        potion_cost: this.hpPotCost + this.mpPotCost,
        ammo_cost: this.ammoCost,
        etc_value: 0,
        net_mesos_per_hr: snap.net_mesos_per_hr,
        notes: "",
      });
    }
    this.activeSecs = 0;
    this.expGained = 0;
    this.grossMesos = 0;
    this.hpPots = 0;
    this.mpPots = 0;
    this.skillHeals = 0;
    this.hpPotCost = 0;
    this.mpPotCost = 0;
    this.hpRestored = 0;
    this.mpRestored = 0;
    this.hitsTaken = 0;
    this.totalHpLost = 0;
    this.casts = 0;
    this.ammoCost = 0;
    this.events = [];
    this.sparkline = [];
    return this.step();
  }

  setAmmo(cfg: AmmoConfigInput) {
    this.ammo = cfg;
    return this.step();
  }

  setPotionLoadout(cfg: PotionLoadoutInput) {
    this.potionLoadout = { ...cfg };
    return this.step();
  }

  setSessionSettings(cfg: SessionSettingsInput) {
    this.className = cfg.class_name;
    this.partySize = cfg.party_size;
    this.autoDetectParty = cfg.auto_detect_party;
    this.noResetOnMapChange = cfg.no_reset_on_map_change;
    this.idlePauseMs = cfg.idle_pause_ms;
    this.hudOpacity = cfg.hud_opacity;
    if (cfg.classic_theme !== undefined) this.classicTheme = cfg.classic_theme;
    if (cfg.dock_to_game !== undefined) this.dockToGame = cfg.dock_to_game;
    if (cfg.auto_hide_on_blur !== undefined) this.autoHideOnBlur = cfg.auto_hide_on_blur;
    if (cfg.auto_open_world_map !== undefined)
      this.autoOpenWorldMap = cfg.auto_open_world_map;
    if (cfg.buff_alert_enabled !== undefined) this.buffAlertEnabled = cfg.buff_alert_enabled;
    return this.step();
  }

  setCritRecovery(cfg: CritRecoveryInput) {
    this.critRecovery = cfg;
    return this.step();
  }

  setSkillBenefits(cfg: SkillBenefitsInput) {
    this.skillBenefits = cfg;
    return this.step();
  }

  getSettings(): PersistedSettings {
    return {
      ammo: { ...this.ammo },
      crit_recovery: { ...this.critRecovery },
      skill_benefits: { ...this.skillBenefits },
      potion_loadout: { ...this.potionLoadout },
      class_name: this.className,
      party_size: this.partySize,
      auto_detect_party: this.autoDetectParty,
      no_reset_on_map_change: this.noResetOnMapChange,
      idle_pause_ms: this.idlePauseMs,
      hud_opacity: this.hudOpacity,
      dev_mode: this.devMode,
      hud_mode: this.hudMode,
      custom_window_sizes: { ...this.customWindowSizes },
      classic_theme: this.classicTheme,
      dock_to_game: this.dockToGame,
      auto_hide_on_blur: this.autoHideOnBlur,
      auto_open_world_map: this.autoOpenWorldMap,
      active_character: this.activeCharacter,
      hotkeys_enabled: this.hotkeysEnabled,
      preferred_pricer_site: this.preferredPricerSite,
      pop_browser_bookmarks: this.popBrowserBookmarks.map((b) => ({ ...b })),
      buff_alert_enabled: this.buffAlertEnabled,
      completed_quest_ids: [...this.completedQuests],
      in_progress_quest_ids: [...this.inProgressQuests],
      telemetry_consent: { ...this.telemetryConsent },
    };
  }

  setDevMode(enabled: boolean): boolean {
    this.devMode = enabled;
    return this.devMode;
  }

  setHudMode(mode: HudMode) {
    this.hudMode = mode;
  }

  saveWindowSize(mode: HudMode, w: number, h: number) {
    this.customWindowSizes[mode] = [w, h];
  }

  setMap(name: string) {
    this.mapName = name;
    return this.step();
  }

  saveRunNow(): CompletedRun[] {
    const snap = this.step();
    this.history.unshift({
      id: this.history.length + 1,
      started_at_ms: Date.now() - Math.max(1, this.activeSecs) * 1000,
      ended_at_ms: Date.now(),
      active_secs: Math.max(1, this.activeSecs),
      map_name: this.mapName,
      level_start: this.level,
      level_end: this.level,
      class_name: this.className,
      party_size: this.partySize,
      exp_gained: this.expGained,
      exp_per_hr: snap.exp_per_hr,
      gross_mesos: this.grossMesos,
      potion_cost: this.hpPotCost + this.mpPotCost,
      ammo_cost: this.ammoCost,
      etc_value: 0,
      net_mesos_per_hr: snap.net_mesos_per_hr,
      notes: "Manual Save",
    });
    return [...this.history];
  }

  getHistory() {
    return [...this.history];
  }

  exportCsv() {
    const header = "id,map_name,level,active_secs,exp_per_hr,net_mesos_per_hr";
    const rows = this.history.map(
      (r) =>
        `${r.id ?? 0},"${r.map_name}",${r.level_end},${r.active_secs},${Math.round(r.exp_per_hr)},${Math.round(r.net_mesos_per_hr)}`
    );
    return [header, ...rows].join("\n");
  }

  searchMapBuddy(query: string): MapBuddyResponse {
    const q = query.trim().toLowerCase();
    const mobs = [
      {
        name: "Wraith",
        level: 48,
        hp: 2600,
        exp: 120,
        avoid: 22,
        undead: true,
        weak_elements: ["Holy"],
        drops: ["Wraith Cloth", "Ilbi Throwing-Stars", "Overall LUK 60%"],
        spawn_maps: ["Subway Line 1 <Area 3>", "Subway Line 2 <Area 2>", "Forgotten Hollow"],
        acc_for_100_hit: mockAccFor100(this.level, 48, 22),
        closest_route: [this.mapName, "Kerning City", "Subway Ticketing Booth", "Subway Line 1 <Area 3>"],
      },
      {
        name: "Lorang",
        level: 37,
        hp: 1650,
        exp: 95,
        avoid: 18,
        undead: false,
        weak_elements: ["Lightning"],
        drops: ["Lorang Claw", "Kumbi Throwing-Stars", "Claw ATT 60%"],
        spawn_maps: ["Lorang and Clang", "Florina Beach"],
        acc_for_100_hit: mockAccFor100(this.level, 37, 18),
        closest_route: [this.mapName, "Lith Harbor", "Florina Beach", "Lorang and Clang"],
      },
      {
        name: "Coolie Zombie",
        level: 55,
        hp: 4200,
        exp: 190,
        avoid: 22,
        undead: true,
        weak_elements: ["Holy", "Fire"],
        drops: ["Zombie's Lost Tooth", "Ilbi Throwing-Stars"],
        spawn_maps: ["Forest of Dead Trees I", "Forest of Dead Trees IV"],
        acc_for_100_hit: mockAccFor100(this.level, 55, 22),
        closest_route: [this.mapName, "Orbis", "El Nath", "Forest of Dead Trees IV"],
      },
    ].filter(
      (m) =>
        !q ||
        m.name.toLowerCase().includes(q) ||
        m.drops.some((d) => d.toLowerCase().includes(q)) ||
        m.spawn_maps.some((s) => s.toLowerCase().includes(q))
    );

    const maps = [
      {
        name: "Forgotten Hollow",
        region: "Victoria Island",
        monsters: ["Wraith", "Jr. Wraith"],
        npcs: [],
        portals: ["Kerning City", "Subway Line 1 <Area 3>"],
        terrain: "Platforms",
        route_from_current: [this.mapName],
      },
      {
        name: "Subway Line 1 <Area 3>",
        region: "Kerning Subway",
        monsters: ["Wraith"],
        npcs: [],
        portals: ["Subway Line 1 <Area 2>", "Subway Line 2 <Area 2>"],
        terrain: "Flat",
        route_from_current: [this.mapName, "Kerning City", "Subway Ticketing Booth", "Subway Line 1 <Area 3>"],
      },
    ].filter(
      (mp) =>
        !q ||
        mp.name.toLowerCase().includes(q) ||
        mp.region.toLowerCase().includes(q) ||
        mp.monsters.some((m) => m.toLowerCase().includes(q))
    );

    const quests = MOCK_QUESTS.map((qt) => {
      const done = this.completedQuests.includes(qt.id);
      return {
        ...qt,
        completed: done,
        in_progress: !done && this.inProgressQuests.includes(qt.id),
      };
    }).filter(
      (qt) =>
        !q ||
        qt.name.toLowerCase().includes(q) ||
        qt.npc.toLowerCase().includes(q) ||
        qt.region.toLowerCase().includes(q) ||
        qt.requirements.some((r) => r.item_name.toLowerCase().includes(q))
    );

    const safeSell = this.getSafeSell().filter(
      (it) =>
        !q ||
        it.item_name.toLowerCase().includes(q) ||
        it.dropped_by.toLowerCase().includes(q) ||
        it.usages.some((u) => u.quest_name.toLowerCase().includes(q))
    );

    return {
      monsters: mobs,
      maps,
      quests,
      safe_sell: safeSell,
      for_you: [
        {
          map_name: "Subway Line 1 <Area 3>",
          region: "Kerning Subway",
          primary_mob: "Wraith",
          mob_level: 48,
          mob_hp: 2600,
          mob_exp: 120,
          mob_avoid: 22,
          acc_needed: mockAccFor100(this.level, 48, 22),
          terrain: "Flat",
          reason: "Dense flat Wraith lanes · Ilbi & Overall LUK 60% drops",
          score: 118,
          route_from_current: [this.mapName, "Kerning City", "Subway Ticketing Booth", "Subway Line 1 <Area 3>"],
        },
        {
          map_name: "Forest of Dead Trees IV",
          region: "El Nath",
          primary_mob: "Coolie Zombie",
          mob_level: 55,
          mob_hp: 4200,
          mob_exp: 190,
          mob_avoid: 22,
          acc_needed: mockAccFor100(this.level, 55, 22),
          terrain: "Platforms",
          reason: "Top 50+ EXP & meso spot · Zombie Teeth for Charlie",
          score: 104,
          route_from_current: [this.mapName, "Orbis", "El Nath", "Forest of Dead Trees IV"],
        },
      ],
    };
  }

  getSafeSell(): SafeSellItem[] {
    return MOCK_ETCS.map((etc) => {
      const usages = MOCK_QUESTS.flatMap((q) =>
        q.requirements
          .filter((r) => r.item_name === etc.item_name)
          .map((r) => ({
            quest_id: q.id,
            quest_name: q.name,
            min_level: q.min_level,
            qty: r.qty,
            completed: this.completedQuests.includes(q.id),
          }))
      );
      const total_needed = usages.reduce((acc, u) => acc + u.qty, 0);
      const remaining_needed = usages
        .filter((u) => !u.completed)
        .reduce((acc, u) => acc + u.qty, 0);
      return {
        ...etc,
        total_needed,
        remaining_needed,
        safe_to_sell: remaining_needed === 0,
        usages,
      };
    });
  }

  toggleQuest(questId: string): SafeSellItem[] {
    const idx = this.completedQuests.indexOf(questId);
    if (idx >= 0) {
      this.completedQuests.splice(idx, 1);
    } else {
      this.completedQuests.push(questId);
      this.inProgressQuests = this.inProgressQuests.filter((id) => id !== questId);
    }
    return this.getSafeSell();
  }

  toggleQuestInProgress(questId: string): string[] {
    const idx = this.inProgressQuests.indexOf(questId);
    if (idx >= 0) {
      this.inProgressQuests.splice(idx, 1);
    } else if (!this.completedQuests.includes(questId)) {
      this.inProgressQuests.push(questId);
    }
    return [...this.inProgressQuests];
  }

  clearSyncedQuests(): SafeSellItem[] {
    this.completedQuests = [];
    this.inProgressQuests = [];
    return this.getSafeSell();
  }

  scanQuestWindow(mode: QuestScanMode): QuestScanReport {
    if (mode === "completed") {
      const ids = ["maya_medicine", "icarus_balloon", "icarus_pill"];
      let added = 0;
      for (const id of ids) {
        if (!this.completedQuests.includes(id)) {
          this.completedQuests.push(id);
          added += 1;
        }
        this.inProgressQuests = this.inProgressQuests.filter((x) => x !== id);
      }
      this.lastQuestScanReport = {
        mode,
        detected_tab: "Completed",
        matched_ids: ids,
        matched_names: [
          "Maya and the Weird Medicine",
          "Icarus and the Balloon",
          "Icarus and the Flying Pill",
        ],
        newly_added_count: added,
        total_completed: this.completedQuests.length,
        total_in_progress: this.inProgressQuests.length,
        message: `✓ Marked ${ids.length} quest(s) Completed (+${added} new) · ${this.completedQuests.length} Completed synced to Safe Sell!`,
      };
    } else {
      const ids = ["wetbottom_sauna", "jane_alchemist"];
      let added = 0;
      for (const id of ids) {
        if (!this.completedQuests.includes(id) && !this.inProgressQuests.includes(id)) {
          this.inProgressQuests.push(id);
          added += 1;
        }
      }
      this.lastQuestScanReport = {
        mode,
        detected_tab: "In Progress",
        matched_ids: ids,
        matched_names: ["Mr. Wetbottom's Secret Book", "Jane and the Wild Boar"],
        newly_added_count: added,
        total_completed: this.completedQuests.length,
        total_in_progress: this.inProgressQuests.length,
        message: `✓ Matched ${ids.length} active/available quest(s) (+${added} new) · ${this.inProgressQuests.length} In Progress tracked.`,
      };
    }
    return this.lastQuestScanReport;
  }

  getLastQuestScan(): QuestScanReport | null {
    return this.lastQuestScanReport;
  }

  listKeybindProfiles(): KeybindProfile[] {
    return this.keybindProfiles.map((p) => ({ ...p, bindings: { ...p.bindings } }));
  }

  saveKeybindProfile(
    profileName: string,
    className: string,
    isActive: boolean,
    bindings: KeybindMap
  ): KeybindProfile[] {
    const name = profileName.trim() || "Default Classic";
    if (isActive) {
      this.keybindProfiles = this.keybindProfiles.map((p) => ({ ...p, is_active: false }));
    }
    const existingIdx = this.keybindProfiles.findIndex((p) => p.profile_name === name);
    if (existingIdx >= 0) {
      this.keybindProfiles[existingIdx] = {
        ...this.keybindProfiles[existingIdx],
        class_name: className,
        is_active: isActive,
        bindings: { ...bindings },
        updated_at_ms: Date.now(),
      };
    } else {
      const nextId =
        this.keybindProfiles.reduce((mx, p) => Math.max(mx, p.id ?? 0), 0) + 1;
      this.keybindProfiles.push({
        id: nextId,
        profile_name: name,
        class_name: className,
        is_active: isActive,
        bindings: { ...bindings },
        updated_at_ms: Date.now(),
      });
    }
    return this.listKeybindProfiles();
  }

  activateKeybindProfile(id: number): KeybindProfile[] {
    this.keybindProfiles = this.keybindProfiles.map((p) => ({
      ...p,
      is_active: p.id === id,
    }));
    return this.listKeybindProfiles();
  }

  deleteKeybindProfile(id: number): KeybindProfile[] {
    this.keybindProfiles = this.keybindProfiles.filter((p) => p.id !== id);
    if (this.keybindProfiles.length === 0) {
      this.keybindProfiles.push({
        id: 1,
        profile_name: "Default Classic",
        class_name: this.className,
        is_active: true,
        bindings: { ...DEFAULT_KEYBINDS },
        updated_at_ms: Date.now(),
      });
    } else if (!this.keybindProfiles.some((p) => p.is_active)) {
      this.keybindProfiles[0].is_active = true;
    }
    return this.listKeybindProfiles();
  }

  updateTelemetryConsent(next: Omit<TelemetryConsent, "anonymous_client_id">): TelemetryConsent {
    this.telemetryConsent = {
      ...this.telemetryConsent,
      ...next,
    };
    return { ...this.telemetryConsent };
  }

  rotateAnonId(): TelemetryConsent {
    this.telemetryConsent.anonymous_client_id = `anon-sim-${Math.floor(
      Math.random() * 0xffffff
    )
      .toString(16)
      .padStart(6, "0")}`;
    return { ...this.telemetryConsent };
  }

  previewTelemetry(): Record<string, unknown> | null {
    const c = this.telemetryConsent;
    const cats: string[] = [];
    if (c.opt_in_exp_rates) cats.push("exp_rates");
    if (c.opt_in_economy) cats.push("economy");
    if (c.opt_in_drops_etcs) cats.push("drops_etcs");
    if (c.opt_in_build_keybinds) cats.push("build_keybinds");
    if (c.opt_in_parser_diagnostics) cats.push("parser_diagnostics");
    if (cats.length === 0) return null;

    const snap = this.step();
    const activeBinds =
      this.keybindProfiles.find((p) => p.is_active)?.bindings ?? DEFAULT_KEYBINDS;
    const out: Record<string, unknown> = {
      schema_version: 1,
      anonymous_client_id: c.anonymous_client_id,
      categories: cats,
    };
    if (c.opt_in_exp_rates) {
      out.exp_rates = {
        map_name: snap.map_name,
        class_name: snap.class_name,
        level_start: snap.level,
        level_end: snap.level,
        party_size: snap.party_size,
        active_secs: snap.active_secs,
        exp_gained: snap.exp_gained,
        exp_per_hr: Math.round(snap.exp_per_hr),
      };
    }
    if (c.opt_in_economy) {
      out.economy = {
        gross_mesos_per_hr: Math.round(snap.gross_mesos_per_hr),
        hp_potion_cost_per_hr: Math.round(snap.hp_potion_cost_per_hr ?? 0),
        mp_potion_cost_per_hr: Math.round(snap.mp_potion_cost_per_hr ?? 0),
        mesos_per_hp: Number((snap.mesos_per_hp ?? 0).toFixed(2)),
        mesos_per_mp: Number((snap.mesos_per_mp ?? 0).toFixed(2)),
        ammo_cost_per_hr: Math.round(snap.ammo_cost_per_hr),
        net_mesos_per_hr: Math.round(snap.net_mesos_per_hr),
      };
    }
    if (c.opt_in_drops_etcs) {
      out.drops_etcs = {
        map_name: snap.map_name,
        etc_value_mesos: snap.etc_value,
        completed_quest_count: this.completedQuests.length,
      };
    }
    if (c.opt_in_build_keybinds) {
      out.build_keybinds = {
        class_name: snap.class_name,
        hp_potion_name: this.potionLoadout.hp_potion_name,
        mp_potion_name: this.potionLoadout.mp_potion_name,
        keybind_layout: activeBinds,
      };
    }
    if (c.opt_in_parser_diagnostics) {
      out.parser_diagnostics = {
        scale_factor: snap.inspector.scale_factor,
        capture_method: snap.diagnostics?.capture_method ?? "Mock",
        hud_parser_source: snap.diagnostics?.hud_parser_source ?? "GlyphBank",
        confidence: snap.inspector.confidence,
      };
    }
    return out;
  }

  listTelemetryOutbox(): QueuedTelemetryRecord[] {
    return [...this.telemetryOutbox];
  }

  clearTelemetryOutbox(): void {
    this.telemetryOutbox = [];
  }

  setClickThrough(enabled: boolean): boolean {
    this.clickThrough = enabled;
    return this.clickThrough;
  }

  setHotkeysEnabled(enabled: boolean): boolean {
    this.hotkeysEnabled = enabled;
    return this.hotkeysEnabled;
  }

  toggleWebOverlay(targetUrl?: string): boolean {
    if (targetUrl && targetUrl.trim()) {
      this.lastWebOverlayUrl = targetUrl.trim();
      this.webOverlayOpen = true;
      return true;
    }
    this.webOverlayOpen = !this.webOverlayOpen;
    return this.webOverlayOpen;
  }

  getLastWebOverlayUrl(): string {
    return this.lastWebOverlayUrl;
  }

  private saveCurrentCharSlot() {
    const activeKb =
      this.keybindProfiles.find((p) => p.is_active)?.profile_name ?? "Default Classic";
    const key = this.activeCharacter.toLowerCase();
    this.charSlots[key] = {
      name: this.activeCharacter,
      class_name: this.className,
      last_level: this.level,
      ammo: { ...this.ammo },
      crit_recovery: { ...this.critRecovery },
      skill_benefits: { ...this.skillBenefits },
      potion_loadout: { ...this.potionLoadout },
      completed_quest_ids: [...this.completedQuests],
      in_progress_quest_ids: [...this.inProgressQuests],
      keybind_profile_name: activeKb,
      updated_at_ms: Date.now(),
    };
  }

  listCharacters(): CharacterSummary[] {
    this.saveCurrentCharSlot();
    return Object.values(this.charSlots)
      .map((s) => ({
        name: s.name,
        class_name: s.class_name,
        last_level: s.last_level,
        completed_quests_count: s.completed_quest_ids.length,
        in_progress_quests_count: s.in_progress_quest_ids.length,
        keybind_profile_name: s.keybind_profile_name,
        updated_at_ms: s.updated_at_ms,
      }))
      .sort((a, b) => b.updated_at_ms - a.updated_at_ms);
  }

  switchCharacter(rawName: string): PersistedSettings {
    const cleaned = rawName.trim().replace(/[^a-zA-Z0-9_-]/g, "").slice(0, 16) || "Default";
    if (cleaned.toLowerCase() === this.activeCharacter.toLowerCase()) {
      return this.getSettings();
    }
    this.saveCurrentCharSlot();
    const targetKey = cleaned.toLowerCase();
    const existing = this.charSlots[targetKey];
    if (existing) {
      this.activeCharacter = existing.name;
      this.className = existing.class_name;
      this.ammo = { ...existing.ammo };
      this.critRecovery = { ...existing.crit_recovery };
      this.skillBenefits = { ...existing.skill_benefits };
      this.potionLoadout = { ...existing.potion_loadout };
      this.completedQuests = [...existing.completed_quest_ids];
      this.inProgressQuests = [...existing.in_progress_quest_ids];
    } else {
      this.activeCharacter = cleaned;
      this.className = "Assassin";
      this.completedQuests = [];
      this.inProgressQuests = [];
    }
    this.saveCurrentCharSlot();
    return this.getSettings();
  }

  deleteCharacter(rawName: string): CharacterSummary[] {
    const key = rawName.trim().toLowerCase();
    if (key !== this.activeCharacter.toLowerCase()) {
      delete this.charSlots[key];
    }
    return this.listCharacters();
  }

  listMarketWatches(): MarketWatchItem[] {
    return this.marketWatches.map((w) => ({ ...w }));
  }

  upsertMarketWatch(input: MarketWatchInput): MarketWatchItem[] {
    const name = input.item_name.trim();
    if (!name) return this.listMarketWatches();
    const id = input.id && input.id.trim() ? input.id.trim() : `mw-${Date.now()}`;
    const seen = input.last_seen_mesos ?? null;
    const triggered =
      seen !== null
        ? input.watch_kind === "sell_above"
          ? seen >= input.target_mesos
          : seen <= input.target_mesos
        : false;
    const item: MarketWatchItem = {
      id,
      item_name: name,
      watch_kind: input.watch_kind,
      target_mesos: Math.max(0, Math.round(input.target_mesos)),
      market_url: input.market_url.trim(),
      last_seen_mesos: seen,
      triggered,
      notes: input.notes.trim(),
      updated_at_ms: Date.now(),
    };
    const idx = this.marketWatches.findIndex((w) => w.id === id);
    if (idx >= 0) {
      this.marketWatches[idx] = item;
    } else {
      this.marketWatches.unshift(item);
    }
    return this.listMarketWatches();
  }

  deleteMarketWatch(id: string): MarketWatchItem[] {
    this.marketWatches = this.marketWatches.filter((w) => w.id !== id);
    return this.listMarketWatches();
  }

  ackMarketWatchAlert(id: string): MarketWatchItem[] {
    this.marketWatches = this.marketWatches.map((w) =>
      w.id === id ? { ...w, triggered: false } : w
    );
    return this.listMarketWatches();
  }

  checkMarketText(rawText: string): MarketScanReport {
    const lower = rawText.toLowerCase();
    const matched: string[] = [];
    const triggered: string[] = [];
    const parsePrice = (tok: string): number | null => {
      const c = tok.replace(/[^0-9a-zA-Z.,]/g, "").toLowerCase();
      if (!c) return null;
      if (c.endsWith("m")) {
        const v = Number(c.slice(0, -1).replace(/,/g, ""));
        return Number.isFinite(v) && v > 0 ? Math.round(v * 1_000_000) : null;
      }
      if (c.endsWith("k")) {
        const v = Number(c.slice(0, -1).replace(/,/g, ""));
        return Number.isFinite(v) && v > 0 ? Math.round(v * 1_000) : null;
      }
      if (/^[0-9,]+$/.test(c)) {
        const v = Number(c.replace(/,/g, ""));
        return Number.isFinite(v) && v >= 100 ? v : null;
      }
      return null;
    };
    for (const w of this.marketWatches) {
      const needle = w.item_name.toLowerCase();
      const pos = lower.indexOf(needle);
      if (pos < 0) continue;
      const snippet = rawText.slice(pos, pos + needle.length + 96);
      let price: number | null = null;
      for (const tok of snippet.split(/\s+/)) {
        const p = parsePrice(tok);
        if (p !== null) {
          price = p;
          break;
        }
      }
      if (price !== null) {
        w.last_seen_mesos = price;
        w.updated_at_ms = Date.now();
        matched.push(`${w.item_name} (${price.toLocaleString()} mesos)`);
        const hit =
          w.watch_kind === "sell_above" ? price >= w.target_mesos : price <= w.target_mesos;
        w.triggered = hit;
        if (hit) {
          triggered.push(`${w.item_name} @ ${price.toLocaleString()} mesos`);
        }
      }
    }
    this.lastMarketScanReport = {
      checked_count: this.marketWatches.length,
      matched_items: matched,
      triggered_alerts: triggered,
      message:
        triggered.length > 0
          ? `Alert triggered: ${triggered.join(", ")}`
          : matched.length > 0
            ? `Updated ${matched.length} watched price(s); none hit target yet.`
            : "No watched item names with prices found in current view.",
    };
    return this.lastMarketScanReport;
  }

  scanMarketScreen(): MarketScanReport {
    return this.checkMarketText("FM Ch1 Shop: Ilbi Throwing-Stars 8.2m | Work Gloves 450k");
  }

  getLastMarketScan(): MarketScanReport | null {
    return this.lastMarketScanReport;
  }

  private pushDiag(code: string, detail: string) {
    const spec = MOCK_ERROR_CATALOG.find((s) => s.code === code) ?? {
      code,
      severity: "Info" as const,
      subsystem: "Capture" as const,
      title: "Diagnostic Event",
      remediation: "Inspect diagnostic log.",
    };
    const top = this.diagLogs[0];
    if (top && top.code === code && top.detail === detail) {
      top.occurrences += 1;
      top.timestamp_ms = Date.now();
      return;
    }
    this.diagLogs.unshift({
      seq: (top?.seq ?? 0) + 1,
      timestamp_ms: Date.now(),
      code: spec.code,
      severity: spec.severity,
      subsystem: spec.subsystem,
      title: spec.title,
      detail,
      remediation: spec.remediation,
      occurrences: 1,
    });
  }

  priceItemText(rawText: string, openBrowser: boolean): ParsedItemTooltip | null {
    const trimmed = rawText.trim();
    if (!trimmed) {
      this.pushDiag("MCM-PRC-301", "Empty item input");
      this.lastPricerStatus = "[MCM-PRC-301] Hover cursor over an item in MapleStory first.";
      return null;
    }
    const lines = trimmed
      .split(/\r?\n|\|/)
      .map((s) => s.trim())
      .filter(Boolean);
    const titleLine = lines[0] ?? trimmed;
    const plusMatch = titleLine.match(/\(\+(\d+)\)\s*$/);
    const scrolledPlus = plusMatch ? Number(plusMatch[1]) : null;
    let baseName = titleLine.replace(/\(\+\d+\)\s*$/, "").trim();
    const norm = baseName.toLowerCase().replace(/1/g, "l").replace(/0/g, "o");
    let category = "Equip";
    let confidence = 0.96;
    if (norm.includes("gloves for att 60")) {
      baseName = "Scroll for Gloves for ATT 60%";
      category = "Scroll";
    } else if (norm.includes("work gloves")) {
      baseName = "Work Gloves";
      category = "Equip";
    } else if (norm.includes("ilbi")) {
      baseName = "Ilbi Throwing-Stars";
      category = "Throwing Star";
    } else if (norm.includes("tablecloth")) {
      baseName = "Tablecloth";
      category = "Quest / ETC";
    } else {
      confidence = 0.68;
      category = "Use / Unlisted";
      this.pushDiag("MCM-PRC-302", `Raw item title '${baseName}'`);
    }
    const enc = encodeURIComponent(baseName);
    const safeMatch = this.getSafeSell().find(
      (e) => e.item_name.toLowerCase() === baseName.toLowerCase()
    );
    const stats: string[] = [];
    if (scrolledPlus !== null) stats.push(`Scrolled +${scrolledPlus}`);
    const waMatch = trimmed.match(/weapon\s+att(?:ack)?\s*:?\s*\+?(\d+)/i);
    if (waMatch) stats.push(`Weapon ATT: ${waMatch[1]}`);
    const slotMatch = trimmed.match(/upgrades\s+available\s*:?\s*(\d+)/i);
    if (slotMatch) stats.push(`Slots Left: ${slotMatch[1]}`);

    const parsed: ParsedItemTooltip = {
      canonical_name: baseName,
      raw_title: titleLine,
      category,
      match_confidence: confidence,
      scrolled_plus: scrolledPlus,
      upgrades_available: slotMatch ? Number(slotMatch[1]) : null,
      req_level: null,
      weapon_attack: waMatch ? Number(waMatch[1]) : null,
      magic_attack: null,
      stat_summary: stats,
      npc_price: safeMatch?.npc_price ?? null,
      quest_safe_to_sell: safeMatch?.safe_to_sell ?? null,
      quest_remaining_qty: safeMatch?.remaining_needed ?? 0,
      diagnostic_code: confidence < 0.72 ? "MCM-PRC-302" : null,
      links: {
        mesowatch_url: `https://maplestory.watch/market?q=${enc}`,
        meso_dot_watch_url: `https://meso.watch/?search=${enc}`,
        cozy_url: `https://cozy.markets/?q=${enc}`,
        meowdb_url: `https://meowdb.com/msclassic/market?q=${enc}`,
      },
    };
    this.lastPricedItem = parsed;
    this.lastPricerStatus = `✓ ${parsed.canonical_name} (${Math.round(confidence * 100)}% match) · Tooltip Box Locked`;
    if (openBrowser) {
      const url =
        this.preferredPricerSite === "meso_dot_watch"
          ? parsed.links.meso_dot_watch_url
          : this.preferredPricerSite === "cozy"
            ? parsed.links.cozy_url
            : this.preferredPricerSite === "meowdb"
              ? parsed.links.meowdb_url
              : parsed.links.mesowatch_url;
      this.toggleWebOverlay(url);
    }
    return parsed;
  }

  scanHoveredItem(openBrowser: boolean): string {
    this.priceItemText(
      "Scroll for Gloves for ATT 60%\nSuccess Rate: 60%\nWeapon Attack +2",
      openBrowser
    );
    return this.lastPricerStatus;
  }

  getLastPricedItem(): PricerPollState {
    return {
      item: this.lastPricedItem ? { ...this.lastPricedItem } : null,
      status: this.lastPricerStatus,
    };
  }

  setPreferredPricerSite(site: PricerSiteId): PricerSiteId {
    this.preferredPricerSite = site;
    return this.preferredPricerSite;
  }

  savePopBrowserBookmarks(bookmarks: PopBrowserBookmark[]): PopBrowserBookmark[] {
    if (bookmarks.length > 0) {
      this.popBrowserBookmarks = bookmarks.map((b) => ({ ...b }));
    }
    return this.popBrowserBookmarks.map((b) => ({ ...b }));
  }

  listDiagnosticLogs(): DiagnosticLogEntry[] {
    return this.diagLogs.map((d) => ({ ...d }));
  }

  clearDiagnosticLogs(): void {
    this.diagLogs = [];
  }

  private pushEvent(ev: VitalsEvent) {
    this.events.push(ev);
    if (this.events.length > 24) this.events.shift();
  }
}

const sim = new BrowserSimulator();

export const overlayApi = {
  async getSnapshot(): Promise<SessionSnapshot> {
    return isTauriRuntime() ? tauriInvoke("get_snapshot") : sim.step();
  },
  async getSettings(): Promise<PersistedSettings> {
    return isTauriRuntime() ? tauriInvoke("get_settings") : sim.getSettings();
  },
  async setDevMode(enabled: boolean): Promise<boolean> {
    return isTauriRuntime()
      ? tauriInvoke("set_dev_mode", { enabled })
      : sim.setDevMode(enabled);
  },
  async togglePause(): Promise<SessionSnapshot> {
    return isTauriRuntime() ? tauriInvoke("toggle_pause") : sim.togglePause();
  },
  async resetSession(): Promise<SessionSnapshot> {
    return isTauriRuntime() ? tauriInvoke("reset_session") : sim.reset();
  },
  async saveRunToDb(): Promise<CompletedRun[]> {
    return isTauriRuntime() ? tauriInvoke("save_run_to_db_cmd") : sim.saveRunNow();
  },
  async updateAmmo(cfg: AmmoConfigInput): Promise<SessionSnapshot> {
    return isTauriRuntime()
      ? tauriInvoke("update_ammo_profile", {
          enabled: cfg.enabled,
          skillName: cfg.skill_name,
          mpPerCast: Math.max(1, Math.round(cfg.mp_per_cast)),
          mesosPerCast: cfg.mesos_per_cast,
          refundRate: cfg.refund_rate,
        })
      : sim.setAmmo(cfg);
  },
  async updateCriticalRecovery(cfg: CritRecoveryInput): Promise<SessionSnapshot> {
    return isTauriRuntime()
      ? tauriInvoke("update_critical_recovery", {
          enabled: cfg.enabled,
          critChance: cfg.crit_chance,
          hitsPerCast: cfg.hits_per_cast,
          procChance: cfg.proc_chance,
          avgHealHp: cfg.avg_heal_hp,
          useExpectedOffsetCredit: cfg.use_expected_offset_credit,
        })
      : sim.setCritRecovery(cfg);
  },
  async updateSkillBenefits(cfg: SkillBenefitsInput): Promise<SessionSnapshot> {
    return isTauriRuntime()
      ? tauriInvoke("update_skill_benefits", {
          args: {
            critDamageMult: cfg.crit_damage_mult,
            drainHpPerCast: cfg.drain_hp_per_cast,
            mpEaterEnabled: cfg.mp_eater_enabled,
            mpEaterMaxRestore: Math.max(0, Math.round(cfg.mp_eater_max_restore)),
            clericHealEnabled: cfg.cleric_heal_enabled,
            magicGuardEnabled: cfg.magic_guard_enabled,
            improvedHpRecoveryBonusPct: cfg.improved_hp_recovery_bonus_pct,
            improvedMpRecoveryBonusPct: cfg.improved_mp_recovery_bonus_pct,
            improvedMpRecoveryBonus: Math.max(0, Math.round(cfg.improved_mp_recovery_bonus)),
            soulArrowEnabled: cfg.soul_arrow_enabled,
            nimbleRecoveryEnabled: cfg.nimble_recovery_enabled,
            basicAttacksPerMin: cfg.basic_attacks_per_min ?? 0,
          },
        })
      : sim.setSkillBenefits(cfg);
  },
  async updatePotionLoadout(cfg: PotionLoadoutInput): Promise<SessionSnapshot> {
    return isTauriRuntime()
      ? tauriInvoke("update_potion_loadout", {
          args: {
            hpPotionName: cfg.hp_potion_name,
            hpRestore: Math.max(1, Math.round(cfg.hp_restore)),
            hpPriceMesos: Math.max(0, Math.round(cfg.hp_price_mesos)),
            mpPotionName: cfg.mp_potion_name,
            mpRestore: Math.max(1, Math.round(cfg.mp_restore)),
            mpIsPercent: cfg.mp_is_percent,
            mpRestorePct: cfg.mp_restore_pct,
            mpPriceMesos: Math.max(0, Math.round(cfg.mp_price_mesos)),
          },
        })
      : sim.setPotionLoadout(cfg);
  },
  async updateSessionSettings(cfg: SessionSettingsInput): Promise<SessionSnapshot> {
    return isTauriRuntime()
      ? tauriInvoke("update_session_settings", {
          args: {
            className: cfg.class_name,
            partySize: Math.max(1, Math.min(6, Math.round(cfg.party_size))),
            autoDetectParty: cfg.auto_detect_party,
            noResetOnMapChange: cfg.no_reset_on_map_change,
            idlePauseMs: Math.max(0, Math.round(cfg.idle_pause_ms)),
            hudOpacity: Math.max(45, Math.min(100, Math.round(cfg.hud_opacity))),
            classicTheme: cfg.classic_theme,
            dockToGame: cfg.dock_to_game,
            autoHideOnBlur: cfg.auto_hide_on_blur,
            autoOpenWorldMap: cfg.auto_open_world_map,
            buffAlertEnabled: cfg.buff_alert_enabled,
          },
        })
      : sim.setSessionSettings(cfg);
  },
  async saveCalibrationSnapshot(): Promise<string> {
    return isTauriRuntime()
      ? tauriInvoke("save_calibration_snapshot")
      : "Calibration snapshot is available in native MapleClassicMeter.exe";
  },
  async snapshotInventoryMesos(): Promise<string> {
    return isTauriRuntime()
      ? tauriInvoke("snapshot_inventory_mesos")
      : "Inventory Meso scan runs in native MapleClassicMeter.exe";
  },
  async setHudWindowMode(mode: HudMode): Promise<void> {
    sim.setHudMode(mode);
    if (isTauriRuntime()) {
      await tauriInvoke("set_hud_window_mode", { mode });
    }
  },
  async saveWindowSize(mode: HudMode, width: number, height: number): Promise<void> {
    sim.saveWindowSize(mode, width, height);
    if (isTauriRuntime()) {
      await tauriInvoke("save_window_size", { mode, width, height });
    }
  },
  async syncWindowDocking(): Promise<void> {
    if (isTauriRuntime()) {
      await tauriInvoke("sync_window_docking");
    }
  },
  async searchMapBuddy(query: string): Promise<MapBuddyResponse> {
    return isTauriRuntime()
      ? tauriInvoke("search_map_buddy_cmd", { query })
      : sim.searchMapBuddy(query);
  },
  async getSafeSellItems(): Promise<SafeSellItem[]> {
    return isTauriRuntime() ? tauriInvoke("get_safe_sell_items") : sim.getSafeSell();
  },
  async toggleQuestCompleted(questId: string): Promise<SafeSellItem[]> {
    return isTauriRuntime()
      ? tauriInvoke("toggle_quest_completed", { questId })
      : sim.toggleQuest(questId);
  },
  async toggleQuestInProgress(questId: string): Promise<string[]> {
    return isTauriRuntime()
      ? tauriInvoke("toggle_quest_in_progress_cmd", { questId })
      : sim.toggleQuestInProgress(questId);
  },
  async clearSyncedQuests(): Promise<SafeSellItem[]> {
    return isTauriRuntime()
      ? tauriInvoke("clear_synced_quests_cmd")
      : sim.clearSyncedQuests();
  },
  async scanQuestWindow(mode: QuestScanMode = "auto"): Promise<string> {
    if (isTauriRuntime()) {
      return tauriInvoke("scan_quest_window_cmd", { mode });
    }
    return sim.scanQuestWindow(mode).message;
  },
  async getLastQuestScan(): Promise<QuestScanReport | null> {
    return isTauriRuntime()
      ? tauriInvoke("get_last_quest_scan_cmd")
      : sim.getLastQuestScan();
  },
  async calcHitRate(
    playerLv: number,
    playerAcc: number,
    mobLv: number,
    mobAvoid: number
  ): Promise<HitCalcResult> {
    return isTauriRuntime()
      ? tauriInvoke("calc_hit_rate_cmd", { playerLv, playerAcc, mobLv, mobAvoid })
      : {
          acc_for_100: mockAccFor100(playerLv, mobLv, mobAvoid),
          hit_rate_pct: mockHitRate(playerLv, playerAcc, mobLv, mobAvoid),
        };
  },
  async setMapName(mapName: string): Promise<SessionSnapshot> {
    return isTauriRuntime() ? tauriInvoke("set_map_name", { mapName }) : sim.setMap(mapName);
  },
  async listHistory(): Promise<CompletedRun[]> {
    return isTauriRuntime() ? tauriInvoke("list_history") : sim.getHistory();
  },
  async exportCsv(): Promise<string> {
    return isTauriRuntime() ? tauriInvoke("export_csv") : sim.exportCsv();
  },
  async listKeybindProfiles(): Promise<KeybindProfile[]> {
    return isTauriRuntime()
      ? tauriInvoke("list_keybind_profiles_cmd")
      : sim.listKeybindProfiles();
  },
  async saveKeybindProfile(
    profileName: string,
    className: string,
    isActive: boolean,
    bindings: KeybindMap
  ): Promise<KeybindProfile[]> {
    return isTauriRuntime()
      ? tauriInvoke("save_keybind_profile_cmd", {
          args: { profileName, className, isActive, bindings },
        })
      : sim.saveKeybindProfile(profileName, className, isActive, bindings);
  },
  async activateKeybindProfile(id: number): Promise<KeybindProfile[]> {
    return isTauriRuntime()
      ? tauriInvoke("activate_keybind_profile_cmd", { id })
      : sim.activateKeybindProfile(id);
  },
  async deleteKeybindProfile(id: number): Promise<KeybindProfile[]> {
    return isTauriRuntime()
      ? tauriInvoke("delete_keybind_profile_cmd", { id })
      : sim.deleteKeybindProfile(id);
  },
  async scanKeyConfig(): Promise<string> {
    return isTauriRuntime()
      ? tauriInvoke("scan_key_config_cmd")
      : "Open Key Config (\\) in native MapleClassicMeter.exe to OCR keybinds, or click any slot below to bind.";
  },
  async getLastKeyScan(): Promise<KeybindScanReport | null> {
    return isTauriRuntime() ? tauriInvoke("get_last_key_scan_cmd") : null;
  },
  async updateTelemetryConsent(
    consent: Omit<TelemetryConsent, "anonymous_client_id">
  ): Promise<TelemetryConsent> {
    return isTauriRuntime()
      ? tauriInvoke("update_telemetry_consent_cmd", {
          args: {
            optInExpRates: consent.opt_in_exp_rates,
            optInEconomy: consent.opt_in_economy,
            optInDropsEtcs: consent.opt_in_drops_etcs,
            optInBuildKeybinds: consent.opt_in_build_keybinds,
            optInParserDiagnostics: consent.opt_in_parser_diagnostics,
            ingestEndpoint: consent.ingest_endpoint,
          },
        })
      : sim.updateTelemetryConsent(consent);
  },
  async rotateAnonymousId(): Promise<TelemetryConsent> {
    return isTauriRuntime() ? tauriInvoke("rotate_anonymous_id_cmd") : sim.rotateAnonId();
  },
  async previewTelemetryPayload(): Promise<Record<string, unknown> | null> {
    return isTauriRuntime()
      ? tauriInvoke("preview_telemetry_payload_cmd")
      : sim.previewTelemetry();
  },
  async listTelemetryOutbox(): Promise<QueuedTelemetryRecord[]> {
    return isTauriRuntime()
      ? tauriInvoke("list_telemetry_outbox_cmd")
      : sim.listTelemetryOutbox();
  },
  async clearTelemetryOutbox(): Promise<void> {
    if (isTauriRuntime()) {
      await tauriInvoke("clear_telemetry_outbox_cmd");
    } else {
      sim.clearTelemetryOutbox();
    }
  },
  async setClickThrough(enabled: boolean): Promise<boolean> {
    return isTauriRuntime()
      ? tauriInvoke("set_click_through", { enabled })
      : sim.setClickThrough(enabled);
  },
  async setHotkeysEnabled(enabled: boolean): Promise<boolean> {
    return isTauriRuntime()
      ? tauriInvoke("set_hotkeys_enabled_cmd", { enabled })
      : sim.setHotkeysEnabled(enabled);
  },
  async toggleWebOverlay(targetUrl?: string): Promise<boolean> {
    return isTauriRuntime()
      ? tauriInvoke("toggle_web_overlay_cmd", { targetUrl: targetUrl ?? null })
      : sim.toggleWebOverlay(targetUrl);
  },
  async listCharacters(): Promise<CharacterSummary[]> {
    return isTauriRuntime() ? tauriInvoke("list_characters_cmd") : sim.listCharacters();
  },
  async switchCharacter(name: string): Promise<PersistedSettings> {
    return isTauriRuntime()
      ? tauriInvoke("switch_character_cmd", { name })
      : sim.switchCharacter(name);
  },
  async deleteCharacter(name: string): Promise<CharacterSummary[]> {
    return isTauriRuntime()
      ? tauriInvoke("delete_character_cmd", { name })
      : sim.deleteCharacter(name);
  },
  async listMarketWatches(): Promise<MarketWatchItem[]> {
    return isTauriRuntime() ? tauriInvoke("list_market_watches_cmd") : sim.listMarketWatches();
  },
  async upsertMarketWatch(input: MarketWatchInput): Promise<MarketWatchItem[]> {
    return isTauriRuntime()
      ? tauriInvoke("upsert_market_watch_cmd", {
          args: {
            id: input.id ?? null,
            itemName: input.item_name,
            watchKind: input.watch_kind,
            targetMesos: Math.max(0, Math.round(input.target_mesos)),
            marketUrl: input.market_url,
            lastSeenMesos: input.last_seen_mesos ?? null,
            notes: input.notes,
          },
        })
      : sim.upsertMarketWatch(input);
  },
  async deleteMarketWatch(id: string): Promise<MarketWatchItem[]> {
    return isTauriRuntime()
      ? tauriInvoke("delete_market_watch_cmd", { id })
      : sim.deleteMarketWatch(id);
  },
  async ackMarketWatchAlert(id: string): Promise<MarketWatchItem[]> {
    return isTauriRuntime()
      ? tauriInvoke("ack_market_watch_alert_cmd", { id })
      : sim.ackMarketWatchAlert(id);
  },
  async scanMarketScreen(): Promise<string> {
    if (isTauriRuntime()) {
      return tauriInvoke("scan_market_screen_cmd");
    }
    return sim.scanMarketScreen().message;
  },
  async getLastMarketScan(): Promise<MarketScanReport | null> {
    return isTauriRuntime()
      ? tauriInvoke("get_last_market_scan_cmd")
      : sim.getLastMarketScan();
  },
  async checkMarketText(rawText: string): Promise<MarketScanReport> {
    return isTauriRuntime()
      ? tauriInvoke("check_market_text_cmd", { rawText })
      : sim.checkMarketText(rawText);
  },
  async scanHoveredItem(openBrowser = true): Promise<string> {
    return isTauriRuntime()
      ? tauriInvoke("scan_hovered_item_cmd", { openBrowser })
      : sim.scanHoveredItem(openBrowser);
  },
  async getLastPricedItem(): Promise<PricerPollState> {
    return isTauriRuntime()
      ? tauriInvoke("get_last_priced_item_cmd")
      : sim.getLastPricedItem();
  },
  async priceItemByName(
    itemText: string,
    openBrowser = true
  ): Promise<ParsedItemTooltip | null> {
    return isTauriRuntime()
      ? tauriInvoke("price_item_by_name_cmd", { itemText, openBrowser })
      : sim.priceItemText(itemText, openBrowser);
  },
  async setPreferredPricerSite(site: PricerSiteId): Promise<PricerSiteId> {
    return isTauriRuntime()
      ? tauriInvoke("set_preferred_pricer_site_cmd", { site })
      : sim.setPreferredPricerSite(site);
  },
  async savePopBrowserBookmarks(
    bookmarks: PopBrowserBookmark[]
  ): Promise<PopBrowserBookmark[]> {
    return isTauriRuntime()
      ? tauriInvoke("save_pop_browser_bookmarks_cmd", { bookmarks })
      : sim.savePopBrowserBookmarks(bookmarks);
  },
  async listDiagnosticLogs(): Promise<DiagnosticLogEntry[]> {
    return isTauriRuntime()
      ? tauriInvoke("list_diagnostic_logs_cmd")
      : sim.listDiagnosticLogs();
  },
  async clearDiagnosticLogs(): Promise<void> {
    if (isTauriRuntime()) {
      await tauriInvoke("clear_diagnostic_logs_cmd");
    } else {
      sim.clearDiagnosticLogs();
    }
  },
  async getErrorCatalog(): Promise<ErrorCodeSpec[]> {
    return isTauriRuntime() ? tauriInvoke("get_error_catalog_cmd") : MOCK_ERROR_CATALOG;
  },
  async getLogFilePath(): Promise<string> {
    return isTauriRuntime()
      ? tauriInvoke("get_log_file_path_cmd")
      : "%APPDATA%\\MapleClassicMeter\\mcm.log";
  },
};
