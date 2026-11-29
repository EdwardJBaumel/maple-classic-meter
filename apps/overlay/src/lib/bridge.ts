import type {
  AmmoConfigInput,
  CompletedRun,
  CritRecoveryInput,
  HudMode,
  PersistedSettings,
  SessionSettingsInput,
  SessionSnapshot,
  SkillBenefitsInput,
  VitalsEvent,
} from "../types";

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
  private casts = 0;
  private ammoCost = 0;
  private mapName = "Forgotten Hollow";
  private className = "Night Walker";
  private partySize = 1;
  private autoDetectParty = true;
  private noResetOnMapChange = false;
  private idlePauseMs = 15_000;
  private hudOpacity = 100;
  private devMode = false;
  private critRecovery: CritRecoveryInput = {
    enabled: true,
    crit_chance: 0.15,
    hits_per_cast: 2,
    proc_chance: 1.0,
    avg_heal_hp: 185,
    use_expected_offset_credit: false,
  };
  private skillBenefits: SkillBenefitsInput = {
    crit_damage_mult: 1.42,
    drain_hp_per_cast: 0,
    mp_eater_enabled: false,
    mp_eater_max_restore: 260,
    cleric_heal_enabled: false,
    magic_guard_enabled: false,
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
      class_name: "Night Walker",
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
      class_name: "Night Walker",
      party_size: 1,
      exp_gained: 64_100,
      exp_per_hr: 256_400,
      gross_mesos: 33_500,
      potion_cost: 8_400,
      ammo_cost: 19_200,
      etc_value: 2_600,
      net_mesos_per_hr: 34_000,
      notes: "v2.1.0 P.DEF test",
    },
  ];
  private ammo: AmmoConfigInput = {
    enabled: true,
    skill_name: "Lucky Seven",
    mp_per_cast: 16,
    mesos_per_cast: 300,
    refund_rate: 0.0,
  };

  step(): SessionSnapshot {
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
          const cost = Math.round(c * this.ammo.mesos_per_cast * (1 - this.ammo.refund_rate));
          this.casts += c;
          this.ammoCost += cost;
          this.pushEvent({ AmmoCast: { casts: c, mp_spent: mpSpend, cost_mesos: cost } });
        }
        this.grossMesos += 145 + (this.tick % 4) * 40;
      }
      if (this.tick % 7 === 0) {
        this.hp = Math.max(400, this.hp - 145);
      }
      if (this.tick % 19 === 0 && this.hp + 200 <= this.hpMax) {
        this.hp += 185;
        this.skillHeals += 1;
        this.pushEvent({ SkillHeal: { delta: 185, pct_of_max: 7.4 } });
      } else if (this.hp <= 1950) {
        this.hp = Math.min(this.hpMax, this.hp + 250);
        this.hpPots += 1;
        this.hpPotCost += 150;
        this.pushEvent({
          HpPotion: { delta: 250, matched_name: "Orange Potion", cost_mesos: 150 },
        });
      }
      if (this.mp <= 450) {
        this.mp = Math.min(this.mpMax, this.mp + 150);
        this.mpPots += 1;
        this.mpPotCost += 150;
        this.pushEvent({ MpPotion: { delta: 150, matched_name: "Lemon", cost_mesos: 150 } });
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
      rolling_5m_exp_per_hr: expPerHr * (0.98 + ((this.tick % 5) * 0.01)),
      time_to_level_secs: ttl,
      estimated_kills_per_hr: expPerHr / 107,
      gross_mesos: this.grossMesos,
      gross_mesos_per_hr: this.grossMesos / hrs,
      potion_cost: potTotal,
      potion_cost_per_hr: potTotal / hrs,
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
        class_name: "Night Walker",
        party_size: 1,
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

  setSessionSettings(cfg: SessionSettingsInput) {
    this.className = cfg.class_name;
    this.partySize = cfg.party_size;
    this.autoDetectParty = cfg.auto_detect_party;
    this.noResetOnMapChange = cfg.no_reset_on_map_change;
    this.idlePauseMs = cfg.idle_pause_ms;
    this.hudOpacity = cfg.hud_opacity;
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
      class_name: this.className,
      party_size: this.partySize,
      auto_detect_party: this.autoDetectParty,
      no_reset_on_map_change: this.noResetOnMapChange,
      idle_pause_ms: this.idlePauseMs,
      hud_opacity: this.hudOpacity,
      dev_mode: this.devMode,
    };
  }

  setDevMode(enabled: boolean): boolean {
    this.devMode = enabled;
    return this.devMode;
  }

  setMap(name: string) {
    this.mapName = name;
    return this.step();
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
  async updateAmmo(cfg: AmmoConfigInput): Promise<SessionSnapshot> {
    return isTauriRuntime()
      ? tauriInvoke("update_ammo_profile", {
          enabled: cfg.enabled,
          skillName: cfg.skill_name,
          mpPerCast: cfg.mp_per_cast,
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
          critDamageMult: cfg.crit_damage_mult,
          drainHpPerCast: cfg.drain_hp_per_cast,
          mpEaterEnabled: cfg.mp_eater_enabled,
          mpEaterMaxRestore: cfg.mp_eater_max_restore,
          clericHealEnabled: cfg.cleric_heal_enabled,
          magicGuardEnabled: cfg.magic_guard_enabled,
        })
      : sim.setSkillBenefits(cfg);
  },
  async updateSessionSettings(cfg: SessionSettingsInput): Promise<SessionSnapshot> {
    return isTauriRuntime()
      ? tauriInvoke("update_session_settings", {
          className: cfg.class_name,
          partySize: cfg.party_size,
          autoDetectParty: cfg.auto_detect_party,
          noResetOnMapChange: cfg.no_reset_on_map_change,
          idlePauseMs: cfg.idle_pause_ms,
          hudOpacity: cfg.hud_opacity,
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
    if (isTauriRuntime()) {
      await tauriInvoke("set_hud_window_mode", { mode });
    }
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
};
