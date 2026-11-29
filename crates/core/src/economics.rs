use serde::{Deserialize, Serialize};

/// Known MapleStory Classic World HP consumable restore amounts (HP) with default NPC prices.
pub const CLASSIC_HP_POTIONS: &[PotionSpec] = &[
    PotionSpec::new("Red Potion", 40, 50),
    PotionSpec::new("Apple", 60, 60),
    PotionSpec::new("Meat", 100, 100),
    PotionSpec::new("Orange Potion (Old/Small)", 120, 120),
    PotionSpec::new("Orange Potion", 250, 150),
    PotionSpec::new("Lemon / Salad", 160, 160),
    PotionSpec::new("White Potion", 300, 320),
    PotionSpec::new("Hot Dog", 360, 360),
    PotionSpec::new("Unagi / Fried Chicken", 500, 550),
    PotionSpec::new("Unagi Special / Barbarian", 1000, 1100),
    PotionSpec::new("Cheese / Melt Cheese", 2500, 2800),
];

/// Known MapleStory Classic World MP consumable restore amounts (MP) with default NPC prices.
pub const CLASSIC_MP_POTIONS: &[PotionSpec] = &[
    PotionSpec::new("Blue Potion (Small)", 30, 60),
    PotionSpec::new("Orange / Egg MP", 50, 100),
    PotionSpec::new("Lemon", 150, 150),
    PotionSpec::new("Blue Potion", 200, 200),
    PotionSpec::new("Mana Elixir", 300, 620),
    PotionSpec::new("Pure Water / Ginger Ale", 1000, 1650),
];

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

/// Class-aware MapleStory Classic skill benefits that impact grinding economics
/// (Critical Throw damage/proc synergy, Drain life-steal, Mage MP Eater & Magic Guard, Cleric Heal).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillBenefitsProfile {
    /// Critical Throw / Critical Shot damage multiplier (e.g. 1.42 at Lv 16, 2.0 at max).
    pub crit_damage_mult: f64,
    /// Expected free HP healed per attack cast from Drain / life-steal skills.
    pub drain_hp_per_cast: f64,
    /// Mage MP Eater: treat non-potion MP jumps up to `mp_eater_max_restore` as free skill restores.
    pub mp_eater_enabled: bool,
    pub mp_eater_max_restore: u32,
    /// Cleric / Priest Heal: classify Heal HP restores as free SkillHeal instead of HP potions.
    pub cleric_heal_enabled: bool,
    /// Mage Magic Guard: skip ammo-cast attribution when HP and MP drop simultaneously from hits.
    pub magic_guard_enabled: bool,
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

        // --- HP delta classification ---
        let mut hp_dropped = false;
        if let (Some(curr), Some(prev), Some(max_hp)) = (hp, self.prev_hp, hp_max) {
            if curr < prev {
                hp_dropped = true;
            } else if curr > prev && max_hp > 0 {
                let delta = curr - prev;
                let topped_off = curr >= max_hp.saturating_sub(2);
                if let Some(ev) = self.classify_hp_heal(delta, max_hp, topped_off) {
                    match &ev {
                        VitalsEvent::HpPotion { cost_mesos, .. } => {
                            self.totals.hp_potions_used += 1;
                            self.totals.hp_potion_cost += *cost_mesos;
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
                if let Some(ev) = self.classify_mp_restore(delta, topped_off) {
                    if let VitalsEvent::MpPotion { cost_mesos, .. } = &ev {
                        self.totals.mp_potions_used += 1;
                        self.totals.mp_potion_cost += *cost_mesos;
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
                    let cost_mesos =
                        (casts as f64 * self.config.ammo.mesos_per_cast * effective_mult).round()
                            as u64;
                    self.totals.estimated_casts += casts;
                    self.totals.ammo_cost += cost_mesos;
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
                        self.totals.expected_crit_recovery_hp += free_hp_this_tick;
                        self.totals.expected_crit_recovery_mesos_saved =
                            (self.totals.expected_crit_recovery_hp
                                * self.config.fallback_meso_per_hp.max(0.0))
                            .round() as u64;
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
        if delta <= self.config.passive_regen_max_hp {
            return Some(VitalsEvent::PassiveRegen {
                hp_delta: delta,
                mp_delta: 0,
            });
        }

        // Rule 1 (from 0.9.19): Known Classic drink sizes ALWAYS checked before skill-heal band.
        // Example: Orange Potion (+250 HP) on 2,500 HP pool is 10%, which overlaps Critical Recovery (4-15%).
        // Potion sizes win.
        if let Some(spec) =
            match_known_potion(delta, CLASSIC_HP_POTIONS, self.config.potion_match_slack)
        {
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
        let cost = (delta as f64 * self.config.fallback_meso_per_hp).round() as u64;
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

    fn classify_mp_restore(&self, delta: u32, topped_off: bool) -> Option<VitalsEvent> {
        if delta <= self.config.passive_regen_max_mp {
            return Some(VitalsEvent::PassiveRegen {
                hp_delta: 0,
                mp_delta: delta,
            });
        }
        if let Some(spec) =
            match_known_potion(delta, CLASSIC_MP_POTIONS, self.config.potion_match_slack)
        {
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
        let cost = (delta as f64 * self.config.fallback_meso_per_mp).round() as u64;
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
}
