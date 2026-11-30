use serde::{Deserialize, Serialize};

/// Known MapleStory Classic World HP consumables from MeowDB (`meowdb.com/msclassic`).
pub const CLASSIC_HP_POTIONS: &[PotionSpec] = &[
    PotionSpec::new("Apple", 40, 20),
    PotionSpec::new("Egg", 60, 30),
    PotionSpec::new("Red Potion", 100, 50),
    PotionSpec::new("Meat", 160, 80),
    PotionSpec::new("Orange Potion", 250, 150),
    PotionSpec::new("White Potion", 500, 350),
    PotionSpec::new("Unagi", 1000, 1000),
    PotionSpec::new("Melting Cheese", 2000, 2000),
    PotionSpec::new("Reindeer Milk", 2500, 2500),
];

/// Known MapleStory Classic World MP consumables from MeowDB (`meowdb.com/msclassic`).
pub const CLASSIC_MP_POTIONS: &[PotionSpec] = &[
    PotionSpec::new("Lemon", 150, 150),
    PotionSpec::new("Blue Potion", 200, 220),
    PotionSpec::new("Pure Water", 800, 1120),
    PotionSpec::new("Sunrise Dew", 2000, 3000),
];

/// Player-selected primary HP & MP potion loadout (defaults to Classic World Meat + Lemon).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PotionLoadout {
    pub hp_potion_name: String,
    pub hp_restore: u32,
    pub hp_price_mesos: u64,
    pub mp_potion_name: String,
    pub mp_restore: u32,
    #[serde(default)]
    pub mp_is_percent: bool,
    #[serde(default = "default_mana_elixir_pct")]
    pub mp_restore_pct: f64,
    pub mp_price_mesos: u64,
}

fn default_mana_elixir_pct() -> f64 {
    50.0
}

impl Default for PotionLoadout {
    fn default() -> Self {
        Self {
            hp_potion_name: "Meat".to_string(),
            hp_restore: 160,
            hp_price_mesos: 80,
            mp_potion_name: "Lemon".to_string(),
            mp_restore: 150,
            mp_is_percent: false,
            mp_restore_pct: 50.0,
            mp_price_mesos: 150,
        }
    }
}

impl PotionLoadout {
    pub fn effective_hp_restore(&self, item_bonus_pct: f64) -> u32 {
        let mult = 1.0 + item_bonus_pct.max(0.0) / 100.0;
        ((self.hp_restore.max(1) as f64) * mult).round().max(1.0) as u32
    }

    pub fn effective_mp_restore(&self, max_mp: u32, item_mp_bonus_pct: f64) -> u32 {
        if self.mp_is_percent && max_mp > 0 {
            ((max_mp as f64) * (self.mp_restore_pct.clamp(1.0, 100.0) / 100.0))
                .round()
                .max(1.0) as u32
        } else {
            let mult = 1.0 + item_mp_bonus_pct.max(0.0) / 100.0;
            ((self.mp_restore.max(1) as f64) * mult).round().max(1.0) as u32
        }
    }

    pub fn mesos_per_hp(&self, item_bonus_pct: f64) -> f64 {
        self.hp_price_mesos as f64 / self.effective_hp_restore(item_bonus_pct) as f64
    }

    pub fn mesos_per_mp(&self, max_mp: u32, item_mp_bonus_pct: f64) -> f64 {
        self.mp_price_mesos as f64 / self.effective_mp_restore(max_mp, item_mp_bonus_pct) as f64
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PotionSpec {
    pub name: &'static str,
    pub restore: u32,
    pub npc_price: u64,
}

impl PotionSpec {
    pub const fn new(name: &'static str, restore: u32, npc_price: u64) -> Self {
        Self {
            name,
            restore,
            npc_price,
        }
    }
}

/// Configuration for skill-cast ammo/star burn inferred from MP drops (zero extra OCR).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AmmoProfile {
    pub enabled: bool,
    pub skill_name: String,
    pub mp_per_cast: u32,
    pub mesos_per_cast: f64,
    /// Optional refund probability (e.g. Claw Mastery star refund).
    pub refund_rate: f64,
    /// Maximum casts counted from a single frame tick (filters abnormal MP drops).
    pub max_casts_per_tick: u32,
}

impl AmmoProfile {
    /// Preset matching a Lv 49 Night Walker using Lucky Seven Lv 20 (16 MP, 300 mesos/cast).
    pub fn lucky_seven_kumbi() -> Self {
        Self {
            enabled: true,
            skill_name: "Lucky Seven".to_string(),
            mp_per_cast: 16,
            mesos_per_cast: 300.0,
            refund_rate: 0.0,
            max_casts_per_tick: 8,
        }
    }

    pub fn disabled() -> Self {
        Self {
            enabled: false,
            skill_name: "None".to_string(),
            mp_per_cast: 16,
            mesos_per_cast: 0.0,
            refund_rate: 0.0,
            max_casts_per_tick: 8,
        }
    }
}

/// Stat-based expected-value model for Critical Recovery (or similar proc-based free heals).
/// Uses casts inferred from MP drops × hits/cast × crit chance × proc chance × avg heal HP
/// so overlapping mob hits/potions never erase free skill healing over time.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CriticalRecoveryProfile {
    pub enabled: bool,
    pub crit_chance: f64,
    pub hits_per_cast: f64,
    pub proc_chance: f64,
    pub avg_heal_hp: f64,
    /// When true, credits expected Critical Recovery mesos saved against estimated HP potion cost.
    pub use_expected_offset_credit: bool,
}

impl CriticalRecoveryProfile {
    pub fn night_walker_lv49() -> Self {
        Self {
            enabled: true,
            crit_chance: 0.15,
            hits_per_cast: 2.0,
            proc_chance: 1.0,
            avg_heal_hp: 185.0,
            use_expected_offset_credit: false,
        }
    }

    /// Default Classic Thief Critical Recovery profile (20% crit chance, 2 hits/cast).
    pub fn classic_thief_default() -> Self {
        Self {
            enabled: true,
            crit_chance: 0.20,
            hits_per_cast: 2.0,
            proc_chance: 1.0,
            avg_heal_hp: 185.0,
            use_expected_offset_credit: false,
        }
    }

    pub fn disabled() -> Self {
        Self {
            enabled: false,
            crit_chance: 0.0,
            hits_per_cast: 1.0,
            proc_chance: 0.0,
            avg_heal_hp: 0.0,
            use_expected_offset_credit: false,
        }
    }
}

/// Class-aware MapleStory Classic 1st & 2nd job skill benefits (`meowdb.com/msclassic`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillBenefitsProfile {
    /// Critical Throw / Critical Shot damage multiplier (`1.0` when neutral).
    pub crit_damage_mult: f64,
    /// Bandit 2nd-job Drain life-steal HP per cast (`0` by default).
    pub drain_hp_per_cast: f64,
    /// Magician 2nd-job MP Eater (`0` = Off; ignores free MP drain restores up to max).
    pub mp_eater_enabled: bool,
    pub mp_eater_max_restore: u32,
    /// Cleric 2nd-job Heal: classify Heal HP jumps as free SkillHeal instead of HP potions.
    pub cleric_heal_enabled: bool,
    /// Magician 1st-job Magic Guard: skip ammo-cast attribution when HP and MP drop together.
    pub magic_guard_enabled: bool,
    /// Warrior 1st-job Improved HP Recovery item bonus % (`0%`, or `20%` Lv1 .. `50%` Lv15).
    #[serde(default)]
    pub improved_hp_recovery_bonus_pct: f64,
    /// Magician 1st-job Improved MP Recovery item bonus % (`0%`, or `10%` Lv1 .. `25%` Lv15).
    #[serde(default)]
    pub improved_mp_recovery_bonus_pct: f64,
    /// Extra passive MP regen allowance (`0` .. `60` MP/tick).
    #[serde(default)]
    pub improved_mp_recovery_bonus: u32,
    /// Bowman 2nd-job Soul Arrow (`true` = 0 physical arrow cost per cast).
    #[serde(default)]
    pub soul_arrow_enabled: bool,
    /// Bandit 2nd-job Nimble / Agile Recovery (`true` = 10% HP & 10% MP free proc on evade, 30s CD).
    #[serde(default)]
    pub nimble_recovery_enabled: bool,
    /// Optional Assassin basic-attack throws per minute (`1 star` & `0 MP` per swing, reduced by Claw Mastery).
    #[serde(default)]
    pub basic_attacks_per_min: f64,
}

impl Default for SkillBenefitsProfile {
    fn default() -> Self {
        Self {
            crit_damage_mult: 1.0,
            drain_hp_per_cast: 0.0,
            mp_eater_enabled: false,
            mp_eater_max_restore: 0,
            cleric_heal_enabled: false,
            magic_guard_enabled: false,
            improved_hp_recovery_bonus_pct: 0.0,
            improved_mp_recovery_bonus_pct: 0.0,
            improved_mp_recovery_bonus: 0,
            soul_arrow_enabled: false,
            nimble_recovery_enabled: false,
            basic_attacks_per_min: 0.0,
        }
    }
}

/// Tunable economics rules for potion cost and skill-heal disambiguation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EconomicsConfig {
    /// Allowed +/- HP/MP slack when matching known Classic potion sizes (absorbs passive regen overlap).
    pub potion_match_slack: u32,
    /// Passive natural regen threshold per tick (below this, heals are ignored as natural regen).
    pub passive_regen_max_hp: u32,
    pub passive_regen_max_mp: u32,
    /// Skill heal band (e.g. Critical Recovery 4%..=15% of max HP). Only applies if NOT a known potion size.
    pub skill_heal_min_pct: f64,
    pub skill_heal_max_pct: f64,
    /// Fallback cost per HP/MP restored when a heal is not a known potion or skill heal.
    pub fallback_meso_per_hp: f64,
    pub fallback_meso_per_mp: f64,
    /// Use NPC prices for known potion sizes instead of flat per-HP/MP fallback.
    pub use_known_potion_prices: bool,
    pub ammo: AmmoProfile,
    pub crit_recovery: CriticalRecoveryProfile,
    #[serde(default)]
    pub skill_benefits: SkillBenefitsProfile,
    /// Optional explicit player potion loadout (Meat + Lemon by default in UI/Tauri).
    #[serde(default)]
    pub potion_loadout: Option<PotionLoadout>,
}

impl EconomicsConfig {
    /// Effective average DPS multiplier from Critical Throw / Critical Shot (`1.0` if disabled).
    pub fn effective_crit_dps_multiplier(&self) -> f64 {
        if !self.crit_recovery.enabled && self.crit_recovery.crit_chance <= 0.0 {
            return 1.0;
        }
        let c = self.crit_recovery.crit_chance.clamp(0.0, 1.0);
        let m = self.skill_benefits.crit_damage_mult.max(1.0);
        1.0 + c * (m - 1.0)
    }
}

impl Default for EconomicsConfig {
    fn default() -> Self {
        Self {
            potion_match_slack: 3,
            passive_regen_max_hp: 25,
            passive_regen_max_mp: 18,
            skill_heal_min_pct: 4.0,
            skill_heal_max_pct: 15.0,
            fallback_meso_per_hp: 1.0,
            fallback_meso_per_mp: 2.0,
            use_known_potion_prices: true,
            ammo: AmmoProfile::disabled(),
            crit_recovery: CriticalRecoveryProfile::disabled(),
            skill_benefits: SkillBenefitsProfile::default(),
            potion_loadout: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VitalsEvent {
    HpPotion {
        delta: u32,
        matched_name: String,
        cost_mesos: u64,
    },
    MpPotion {
        delta: u32,
        matched_name: String,
        cost_mesos: u64,
    },
    SkillHeal {
        delta: u32,
        pct_of_max: f64,
    },
    PassiveRegen {
        hp_delta: u32,
        mp_delta: u32,
    },
    AmmoCast {
        casts: u32,
        mp_spent: u32,
        cost_mesos: u64,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EconomicsTotals {
    pub hp_potions_used: u32,
    pub mp_potions_used: u32,
    pub skill_heals_detected: u32,
    pub hp_potion_cost: u64,
    pub mp_potion_cost: u64,
    #[serde(default)]
    pub hp_restored_by_potions: u64,
    #[serde(default)]
    pub mp_restored_by_potions: u64,
    #[serde(default)]
    pub hits_taken: u32,
    #[serde(default)]
    pub total_hp_lost: u64,
    pub estimated_casts: u32,
    pub ammo_cost: u64,
    pub expected_crit_recovery_procs: f64,
    pub expected_crit_recovery_hp: f64,
    pub expected_crit_recovery_mesos_saved: u64,
    pub stat_offset_credit_applied: u64,
}

impl EconomicsTotals {
    pub fn total_potion_cost(&self) -> u64 {
        let raw = self.hp_potion_cost + self.mp_potion_cost;
        raw.saturating_sub(self.stat_offset_credit_applied)
    }

    pub fn total_consumable_cost(&self) -> u64 {
        self.total_potion_cost() + self.ammo_cost
    }
}

/// Stateful, physics-aware tracker for HP/MP consumables, skill heals, and MP-inferred ammo burn.
#[derive(Debug, Clone)]
pub struct EconomicsEngine {
    config: EconomicsConfig,
    prev_hp: Option<u32>,
    prev_mp: Option<u32>,
    mp_remainder: u32,
    ammo_cost_exact: f64,
    totals: EconomicsTotals,
    recent_events: Vec<VitalsEvent>,
}

impl EconomicsEngine {
    pub fn new(config: EconomicsConfig) -> Self {
        Self {
            config,
            prev_hp: None,
            prev_mp: None,
            mp_remainder: 0,
            ammo_cost_exact: 0.0,
            totals: EconomicsTotals::default(),
            recent_events: Vec::new(),
        }
    }

    pub fn config(&self) -> &EconomicsConfig {
        &self.config
    }

    pub fn set_config(&mut self, config: EconomicsConfig) {
        self.config = config;
    }

    pub fn totals(&self) -> &EconomicsTotals {
        &self.totals
    }

    pub fn recent_events(&self) -> &[VitalsEvent] {
        &self.recent_events
    }

    pub fn reset(&mut self) {
        self.prev_hp = None;
        self.prev_mp = None;
        self.mp_remainder = 0;
        self.ammo_cost_exact = 0.0;
        self.totals = EconomicsTotals::default();
        self.recent_events.clear();
    }

    /// Process a single HP/MP pool observation during active farming.
    /// Returns all classified events emitted on this tick.
    pub fn observe_vitals(
        &mut self,
        hp: Option<u32>,
        hp_max: Option<u32>,
        mp: Option<u32>,
        mp_max: Option<u32>,
        is_active_farming: bool,
    ) -> Vec<VitalsEvent> {
        let mut events = Vec::new();

        // Always update baseline pools even when paused so unpausing doesn't miscredit town heals.
        if !is_active_farming {
            if hp.is_some() {
                self.prev_hp = hp;
            }
            if mp.is_some() {
                self.prev_mp = mp;
            }
            return events;
        }

        // Check simultaneous %HP + %MP proc (Assassin Critical Recovery / Bandit Nimble Recovery:
        // restores up to 10% Max HP AND 10% Max MP simultaneously on a 30s lockout).
        let dual_recovery_proc = if self.config.crit_recovery.enabled
            || self.config.skill_benefits.nimble_recovery_enabled
        {
            match (hp, self.prev_hp, hp_max, mp, self.prev_mp, mp_max) {
                (Some(hc), Some(hp_p), Some(hm), Some(mc), Some(mp_p), Some(mm))
                    if hc > hp_p && mc > mp_p && hm > 0 && mm > 0 =>
                {
                    let hp_pct = ((hc - hp_p) as f64 / hm as f64) * 100.0;
                    let mp_pct = ((mc - mp_p) as f64 / mm as f64) * 100.0;
                    (2.0..=12.5).contains(&hp_pct)
                        && (2.0..=12.5).contains(&mp_pct)
                        && (hp_pct - mp_pct).abs() <= 3.5
                }
                _ => false,
            }
        } else {
            false
        };

        if dual_recovery_proc {
            let hp_delta = hp.unwrap_or(0).saturating_sub(self.prev_hp.unwrap_or(0));
            let hm = hp_max.unwrap_or(1).max(1);
            let pct = (hp_delta as f64 / hm as f64) * 100.0;
            self.totals.skill_heals_detected += 1;
            events.push(VitalsEvent::SkillHeal {
                delta: hp_delta,
                pct_of_max: pct,
            });
            self.prev_hp = hp;
            self.prev_mp = mp;
            for ev in &events {
                if self.recent_events.len() >= 64 {
                    self.recent_events.remove(0);
                }
                self.recent_events.push(ev.clone());
            }
            return events;
        }

        // --- HP delta classification & Hit / Damage-Taken counter ---
        let mut hp_dropped = false;
        if let (Some(curr), Some(prev), Some(max_hp)) = (hp, self.prev_hp, hp_max) {
            if curr < prev {
                hp_dropped = true;
                self.totals.hits_taken += 1;
                self.totals.total_hp_lost += (prev - curr) as u64;
            } else if curr > prev && max_hp > 0 {
                let delta = curr - prev;
                let topped_off = curr >= max_hp.saturating_sub(2);
                if let Some(ev) = self.classify_hp_heal(delta, max_hp, topped_off) {
                    match &ev {
                        VitalsEvent::HpPotion {
                            delta: d,
                            cost_mesos,
                            ..
                        } => {
                            self.totals.hp_potions_used += 1;
                            self.totals.hp_potion_cost += *cost_mesos;
                            self.totals.hp_restored_by_potions += *d as u64;
                        }
                        VitalsEvent::SkillHeal { .. } => {
                            self.totals.skill_heals_detected += 1;
                        }
                        _ => {}
                    }
                    events.push(ev);
                }
            }
        }

        // --- MP delta classification (potions + skill-cast ammo estimation) ---
        if let (Some(curr), Some(prev), Some(max_mp)) = (mp, self.prev_mp, mp_max) {
            if curr > prev && max_mp > 0 {
                let delta = curr - prev;
                let topped_off = curr >= max_mp.saturating_sub(2);
                if let Some(ev) = self.classify_mp_restore(delta, max_mp, topped_off) {
                    if let VitalsEvent::MpPotion {
                        delta: d,
                        cost_mesos,
                        ..
                    } = &ev
                    {
                        self.totals.mp_potions_used += 1;
                        self.totals.mp_potion_cost += *cost_mesos;
                        self.totals.mp_restored_by_potions += *d as u64;
                    }
                    events.push(ev);
                }
            } else if curr < prev
                && self.config.ammo.enabled
                && self.config.ammo.mp_per_cast > 0
                && !(self.config.skill_benefits.magic_guard_enabled && hp_dropped)
            {
                let mp_spent = prev - curr;
                let total_mp = self.mp_remainder + mp_spent;
                let casts = (total_mp / self.config.ammo.mp_per_cast)
                    .min(self.config.ammo.max_casts_per_tick);
                self.mp_remainder = total_mp % self.config.ammo.mp_per_cast;
                if casts > 0 {
                    let effective_mult =
                        (1.0 - self.config.ammo.refund_rate.clamp(0.0, 0.95)).max(0.05);
                    let unit_ammo_mesos = if self.config.skill_benefits.soul_arrow_enabled {
                        0.0
                    } else {
                        self.config.ammo.mesos_per_cast
                    };
                    let prev_rounded = self.totals.ammo_cost;
                    self.ammo_cost_exact += casts as f64 * unit_ammo_mesos * effective_mult;
                    self.totals.ammo_cost = self.ammo_cost_exact.round() as u64;
                    let cost_mesos = self.totals.ammo_cost.saturating_sub(prev_rounded);
                    self.totals.estimated_casts += casts;
                    let mut free_hp_this_tick = 0.0;
                    if self.config.crit_recovery.enabled
                        && self.config.crit_recovery.avg_heal_hp > 0.0
                    {
                        let procs = casts as f64
                            * self.config.crit_recovery.hits_per_cast.max(0.0)
                            * self.config.crit_recovery.crit_chance.clamp(0.0, 1.0)
                            * self.config.crit_recovery.proc_chance.clamp(0.0, 1.0);
                        self.totals.expected_crit_recovery_procs += procs;
                        free_hp_this_tick += procs * self.config.crit_recovery.avg_heal_hp;
                    }
                    if self.config.skill_benefits.drain_hp_per_cast > 0.0 {
                        free_hp_this_tick +=
                            casts as f64 * self.config.skill_benefits.drain_hp_per_cast;
                    }
                    if free_hp_this_tick > 0.0 {
                        let meso_per_hp = self
                            .config
                            .potion_loadout
                            .as_ref()
                            .map(|l| {
                                l.mesos_per_hp(
                                    self.config.skill_benefits.improved_hp_recovery_bonus_pct,
                                )
                            })
                            .unwrap_or_else(|| self.config.fallback_meso_per_hp.max(0.0));
                        self.totals.expected_crit_recovery_hp += free_hp_this_tick;
                        self.totals.expected_crit_recovery_mesos_saved =
                            (self.totals.expected_crit_recovery_hp * meso_per_hp).round() as u64;
                        if self.config.crit_recovery.use_expected_offset_credit {
                            self.totals.stat_offset_credit_applied = self
                                .totals
                                .expected_crit_recovery_mesos_saved
                                .min(self.totals.hp_potion_cost);
                        }
                    }
                    events.push(VitalsEvent::AmmoCast {
                        casts,
                        mp_spent,
                        cost_mesos,
                    });
                }
            }
        }

        // --- Optional Basic-Attack Throwing Star Usage (0 MP, 1 star = 0.5 * Lucky Seven) ---
        if self.prev_hp.is_some() && self.config.skill_benefits.basic_attacks_per_min > 0.0 {
            let swings = (self.config.skill_benefits.basic_attacks_per_min / 60.0).max(0.0);
            if self.config.ammo.enabled && !self.config.skill_benefits.soul_arrow_enabled {
                let effective_mult =
                    (1.0 - self.config.ammo.refund_rate.clamp(0.0, 0.95)).max(0.05);
                let one_star_mesos = 0.5 * self.config.ammo.mesos_per_cast.max(0.0);
                self.ammo_cost_exact += swings * one_star_mesos * effective_mult;
                self.totals.ammo_cost = self.ammo_cost_exact.round() as u64;
            }
            if self.config.crit_recovery.enabled && self.config.crit_recovery.avg_heal_hp > 0.0 {
                let procs = swings
                    * self.config.crit_recovery.crit_chance.clamp(0.0, 1.0)
                    * self.config.crit_recovery.proc_chance.clamp(0.0, 1.0);
                self.totals.expected_crit_recovery_procs += procs;
                let free_hp = procs * self.config.crit_recovery.avg_heal_hp;
                let meso_per_hp = self
                    .config
                    .potion_loadout
                    .as_ref()
                    .map(|l| {
                        l.mesos_per_hp(
                            self.config.skill_benefits.improved_hp_recovery_bonus_pct,
                        )
                    })
                    .unwrap_or_else(|| self.config.fallback_meso_per_hp.max(0.0));
                self.totals.expected_crit_recovery_hp += free_hp;
                self.totals.expected_crit_recovery_mesos_saved =
                    (self.totals.expected_crit_recovery_hp * meso_per_hp).round() as u64;
                if self.config.crit_recovery.use_expected_offset_credit {
                    self.totals.stat_offset_credit_applied = self
                        .totals
                        .expected_crit_recovery_mesos_saved
                        .min(self.totals.hp_potion_cost);
                }
            }
        }

        if hp.is_some() {
            self.prev_hp = hp;
        }
        if mp.is_some() {
            self.prev_mp = mp;
        }

        for ev in &events {
            if self.recent_events.len() >= 64 {
                self.recent_events.remove(0);
            }
            self.recent_events.push(ev.clone());
        }
        events
    }

    fn classify_hp_heal(&self, delta: u32, max_hp: u32, topped_off: bool) -> Option<VitalsEvent> {
        let item_bonus = self
            .config
            .skill_benefits
            .improved_hp_recovery_bonus_pct
            .max(0.0);
        let passive_hp_cap = self
            .config
            .passive_regen_max_hp
            .saturating_add((item_bonus * 0.2) as u32)
            .min(36);
        if delta <= passive_hp_cap {
            return Some(VitalsEvent::PassiveRegen {
                hp_delta: delta,
                mp_delta: 0,
            });
        }

        // Player-selected HP potion loadout (e.g. Meat 160 HP @ 80m, scaled by Warrior Improved HP Recovery)
        if let Some(ref loadout) = self.config.potion_loadout {
            let eff_restore = loadout.effective_hp_restore(item_bonus);
            if delta.abs_diff(eff_restore) <= self.config.potion_match_slack + 1 {
                return Some(VitalsEvent::HpPotion {
                    delta,
                    matched_name: loadout.hp_potion_name.clone(),
                    cost_mesos: loadout.hp_price_mesos,
                });
            }
        }

        // Rule 1: Known Classic drink sizes (scaled by Warrior Improved HP Recovery +% if active)
        let item_mult = 1.0 + item_bonus / 100.0;
        let scaled_match = CLASSIC_HP_POTIONS
            .iter()
            .filter(|spec| {
                let eff = ((spec.restore as f64) * item_mult).round() as u32;
                delta.abs_diff(eff) <= self.config.potion_match_slack
            })
            .min_by_key(|spec| {
                let eff = ((spec.restore as f64) * item_mult).round() as u32;
                delta.abs_diff(eff)
            });
        if let Some(spec) = scaled_match {
            let cost = if self.config.use_known_potion_prices {
                spec.npc_price
            } else {
                (delta as f64 * self.config.fallback_meso_per_hp).round() as u64
            };
            return Some(VitalsEvent::HpPotion {
                delta,
                matched_name: spec.name.to_string(),
                cost_mesos: cost,
            });
        }

        // Rule 2: Skill-heal percentage band (e.g. Critical Recovery 4-15% of max HP)
        // or Cleric/Priest Heal (when enabled and not matching an exact known HP potion).
        let pct = (delta as f64 / max_hp as f64) * 100.0;
        if self.config.skill_benefits.cleric_heal_enabled && (8.0..=95.0).contains(&pct) {
            return Some(VitalsEvent::SkillHeal {
                delta,
                pct_of_max: pct,
            });
        }
        if !topped_off
            && pct >= self.config.skill_heal_min_pct
            && pct <= self.config.skill_heal_max_pct
        {
            return Some(VitalsEvent::SkillHeal {
                delta,
                pct_of_max: pct,
            });
        }

        // Rule 3: Real drink that was either clipped by max HP or non-standard size -> fallback per-HP rate.
        let unit_rate = self
            .config
            .potion_loadout
            .as_ref()
            .map(|l| l.mesos_per_hp(item_bonus))
            .unwrap_or(self.config.fallback_meso_per_hp);
        let cost = (delta as f64 * unit_rate).round() as u64;
        Some(VitalsEvent::HpPotion {
            delta,
            matched_name: if topped_off {
                "HP Potion (capped)".to_string()
            } else {
                "HP Potion (estimated)".to_string()
            },
            cost_mesos: cost,
        })
    }

    fn classify_mp_restore(
        &self,
        delta: u32,
        max_mp: u32,
        topped_off: bool,
    ) -> Option<VitalsEvent> {
        let mp_item_bonus = self
            .config
            .skill_benefits
            .improved_mp_recovery_bonus_pct
            .max(0.0);
        let natural_one_pct = if mp_item_bonus > 0.0 {
            (max_mp / 100).max(4)
        } else {
            0
        };
        let passive_mp_cap = self
            .config
            .passive_regen_max_mp
            .saturating_add(self.config.skill_benefits.improved_mp_recovery_bonus)
            .saturating_add(natural_one_pct);
        if delta <= passive_mp_cap {
            return Some(VitalsEvent::PassiveRegen {
                hp_delta: 0,
                mp_delta: delta,
            });
        }
        if let Some(ref loadout) = self.config.potion_loadout {
            let eff_restore = loadout.effective_mp_restore(max_mp, mp_item_bonus);
            if delta.abs_diff(eff_restore) <= self.config.potion_match_slack + 1 {
                return Some(VitalsEvent::MpPotion {
                    delta,
                    matched_name: loadout.mp_potion_name.clone(),
                    cost_mesos: loadout.mp_price_mesos,
                });
            }
        }
        let mp_mult = 1.0 + mp_item_bonus / 100.0;
        let scaled_mp_match = CLASSIC_MP_POTIONS
            .iter()
            .filter(|spec| {
                let eff = ((spec.restore as f64) * mp_mult).round() as u32;
                delta.abs_diff(eff) <= self.config.potion_match_slack
            })
            .min_by_key(|spec| {
                let eff = ((spec.restore as f64) * mp_mult).round() as u32;
                delta.abs_diff(eff)
            });
        if let Some(spec) = scaled_mp_match {
            let cost = if self.config.use_known_potion_prices {
                spec.npc_price
            } else {
                (delta as f64 * self.config.fallback_meso_per_mp).round() as u64
            };
            return Some(VitalsEvent::MpPotion {
                delta,
                matched_name: spec.name.to_string(),
                cost_mesos: cost,
            });
        }
        if self.config.skill_benefits.mp_eater_enabled
            && self.config.skill_benefits.mp_eater_max_restore > 0
            && delta <= self.config.skill_benefits.mp_eater_max_restore
        {
            return Some(VitalsEvent::PassiveRegen {
                hp_delta: 0,
                mp_delta: delta,
            });
        }
        let unit_rate = self
            .config
            .potion_loadout
            .as_ref()
            .map(|l| l.mesos_per_mp(max_mp, mp_item_bonus))
            .unwrap_or(self.config.fallback_meso_per_mp);
        let cost = (delta as f64 * unit_rate).round() as u64;
        Some(VitalsEvent::MpPotion {
            delta,
            matched_name: if topped_off {
                "MP Potion (capped)".to_string()
            } else {
                "MP Potion (estimated)".to_string()
            },
            cost_mesos: cost,
        })
    }
}

pub fn match_known_potion(delta: u32, table: &[PotionSpec], slack: u32) -> Option<&PotionSpec> {
    table
        .iter()
        .filter(|spec| delta.abs_diff(spec.restore) <= slack)
        .min_by_key(|spec| delta.abs_diff(spec.restore))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orange_potion_beats_critical_recovery_band_while_true_skill_heal_stays_free() {
        let cfg = EconomicsConfig {
            ammo: AmmoProfile::lucky_seven_kumbi(),
            ..EconomicsConfig::default()
        };
        let mut eng = EconomicsEngine::new(cfg);

        // Baseline: Lv 49 Night Walker with 2,500 HP / 800 MP
        eng.observe_vitals(Some(1800), Some(2500), Some(600), Some(800), true);

        // +250 HP is 10% of 2,500 (inside 4-15% Critical Recovery band) -> MUST be Orange Potion (150 mesos)
        let ev1 = eng.observe_vitals(Some(2050), Some(2500), Some(600), Some(800), true);
        assert!(matches!(
            ev1.as_slice(),
            [VitalsEvent::HpPotion {
                matched_name,
                cost_mesos: 150,
                ..
            }] if matched_name == "Orange Potion"
        ));

        // +185 HP is 7.4% of 2,500 and NOT a known potion size -> MUST be free SkillHeal (Critical Recovery)
        let ev2 = eng.observe_vitals(Some(2235), Some(2500), Some(600), Some(800), true);
        assert!(matches!(
            ev2.as_slice(),
            [VitalsEvent::SkillHeal { delta: 185, .. }]
        ));

        // -32 MP = 2 Lucky Seven casts -> 600 mesos of stars
        let ev3 = eng.observe_vitals(Some(2235), Some(2500), Some(568), Some(800), true);
        assert!(matches!(
            ev3.as_slice(),
            [VitalsEvent::AmmoCast {
                casts: 2,
                cost_mesos: 600,
                ..
            }]
        ));

        // +150 MP = Lemon (150 mesos)
        let ev4 = eng.observe_vitals(Some(2235), Some(2500), Some(718), Some(800), true);
        assert!(matches!(
            ev4.as_slice(),
            [VitalsEvent::MpPotion {
                matched_name,
                cost_mesos: 150,
                ..
            }] if matched_name == "Lemon"
        ));

        assert_eq!(eng.totals().hp_potion_cost, 150);
        assert_eq!(eng.totals().mp_potion_cost, 150);
        assert_eq!(eng.totals().skill_heals_detected, 1);
        assert_eq!(eng.totals().estimated_casts, 2);
        assert_eq!(eng.totals().ammo_cost, 600);
        assert_eq!(eng.totals().total_consumable_cost(), 900);
    }

    #[test]
    fn meowdb_meat_warrior_improved_hp_soul_arrow_and_dual_crit_recovery_work() {
        let cfg = EconomicsConfig {
            ammo: AmmoProfile {
                enabled: true,
                skill_name: "Arrow Bomb".to_string(),
                mp_per_cast: 14,
                mesos_per_cast: 2.0,
                refund_rate: 0.0,
                max_casts_per_tick: 6,
            },
            crit_recovery: CriticalRecoveryProfile::classic_thief_default(),
            skill_benefits: SkillBenefitsProfile {
                improved_hp_recovery_bonus_pct: 50.0,
                improved_mp_recovery_bonus_pct: 25.0,
                soul_arrow_enabled: true,
                nimble_recovery_enabled: true,
                ..SkillBenefitsProfile::default()
            },
            potion_loadout: Some(PotionLoadout::default()),
            ..EconomicsConfig::default()
        };
        let mut eng = EconomicsEngine::new(cfg);
        eng.observe_vitals(Some(1500), Some(2500), Some(500), Some(800), true);

        // Take a 120 HP mob hit -> increments hits_taken and total_hp_lost
        eng.observe_vitals(Some(1380), Some(2500), Some(500), Some(800), true);
        assert_eq!(eng.totals().hits_taken, 1);
        assert_eq!(eng.totals().total_hp_lost, 120);

        // Meat (160 * 1.50 = +240 HP) still bills 80 mesos (0.33m/HP)
        let ev_meat = eng.observe_vitals(Some(1620), Some(2500), Some(500), Some(800), true);
        assert!(matches!(
            ev_meat.as_slice(),
            [VitalsEvent::HpPotion {
                matched_name,
                cost_mesos: 80,
                ..
            }] if matched_name == "Meat"
        ));

        // Soul Arrow: -28 MP = 2 casts, 0 mesos arrow cost
        let ev_arrow = eng.observe_vitals(Some(1620), Some(2500), Some(472), Some(800), true);
        assert!(matches!(
            ev_arrow.as_slice(),
            [VitalsEvent::AmmoCast {
                casts: 2,
                cost_mesos: 0,
                ..
            }]
        ));

        // Magician Improved MP Recovery (+25%): Lemon (150 * 1.25 = +188 MP) bills 150 mesos (0.80m/MP)
        let ev_lemon = eng.observe_vitals(Some(1620), Some(2500), Some(660), Some(800), true);
        assert!(matches!(
            ev_lemon.as_slice(),
            [VitalsEvent::MpPotion {
                matched_name,
                cost_mesos: 150,
                ..
            }] if matched_name == "Lemon"
        ));

        // Simultaneous +10% HP (+250) and +10% MP (+80) from Critical/Nimble Recovery -> 0 mesos!
        let ev_proc = eng.observe_vitals(Some(1870), Some(2500), Some(740), Some(800), true);
        assert!(matches!(
            ev_proc.as_slice(),
            [VitalsEvent::SkillHeal { delta: 250, .. }]
        ));
        assert_eq!(eng.totals().hp_potion_cost, 80);
        assert_eq!(eng.totals().mp_potion_cost, 150);
        assert_eq!(eng.totals().skill_heals_detected, 1);
    }

    #[test]
    fn assassin_claw_mastery_25pct_refund_and_basic_attack_stars_accumulate_cleanly() {
        let cfg = EconomicsConfig {
            ammo: AmmoProfile {
                enabled: true,
                skill_name: "Lucky Seven".to_string(),
                mp_per_cast: 16,
                mesos_per_cast: 1.8, // Ilbi: 0.9m/star * 2 stars = 1.8m/cast
                refund_rate: 0.25,   // Max Lv 20 Claw Mastery = 25% star refund -> 1.35m/cast
                max_casts_per_tick: 8,
            },
            crit_recovery: CriticalRecoveryProfile::classic_thief_default(),
            skill_benefits: SkillBenefitsProfile {
                // 1 basic throw/sec (1 star = 0.9m * 0.75 = 0.675m/sec)
                basic_attacks_per_min: 60.0,
                ..SkillBenefitsProfile::default()
            },
            potion_loadout: Some(PotionLoadout::default()),
            ..EconomicsConfig::default()
        };
        let mut eng = EconomicsEngine::new(cfg);
        eng.observe_vitals(Some(2000), Some(2500), Some(600), Some(800), true);

        // 4 ticks of pure basic attacks (0 MP spent!) + 1 Lucky Seven (-16 MP):
        // Basic: 4 * 0.675m = 2.70m; Lucky Seven: 1 * 1.35m = 1.35m -> Total = 4.05m -> 4 mesos!
        eng.observe_vitals(Some(2000), Some(2500), Some(600), Some(800), true);
        eng.observe_vitals(Some(2000), Some(2500), Some(600), Some(800), true);
        eng.observe_vitals(Some(2000), Some(2500), Some(600), Some(800), true);
        eng.observe_vitals(Some(2000), Some(2500), Some(584), Some(800), true);
        assert_eq!(eng.totals().ammo_cost, 4);
        assert!(eng.totals().expected_crit_recovery_procs > 1.0);
    }
}
