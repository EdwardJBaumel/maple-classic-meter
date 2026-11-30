use serde::{Deserialize, Serialize};

use crate::economics::{AmmoProfile, CriticalRecoveryProfile};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SkillRank {
    pub name: String,
    pub level: u8,
}

/// Snapshot of a character's stats and key skill ranks captured on demand from
/// the Character Stat (`S`) and Skill (`K`) windows (zero CPU while grinding).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CharacterProfile {
    pub name: String,
    pub class_name: String,
    pub level: u8,
    pub str_stat: u16,
    pub dex_stat: u16,
    pub int_stat: u16,
    pub luk_stat: u16,
    pub max_hp: u32,
    pub max_mp: u32,
    pub crit_chance_pct: f64,
    pub crit_damage_pct: f64,
    pub weapon_attack: u16,
    pub skills: Vec<SkillRank>,
}

impl Default for CharacterProfile {
    fn default() -> Self {
        Self {
            name: "Character".to_string(),
            class_name: "Night Walker".to_string(),
            level: 49,
            str_stat: 4,
            dex_stat: 25,
            int_stat: 4,
            luk_stat: 255,
            max_hp: 2_500,
            max_mp: 800,
            crit_chance_pct: 15.0,
            crit_damage_pct: 142.0,
            weapon_attack: 56,
            skills: vec![
                SkillRank {
                    name: "Lucky Seven".to_string(),
                    level: 20,
                },
                SkillRank {
                    name: "Claw Mastery".to_string(),
                    level: 20,
                },
                SkillRank {
                    name: "Critical Throw".to_string(),
                    level: 16,
                },
                SkillRank {
                    name: "Critical Recovery".to_string(),
                    level: 10,
                },
            ],
        }
    }
}

impl CharacterProfile {
    pub fn skill_level(&self, needle: &str) -> u8 {
        let lower = needle.to_ascii_lowercase();
        self.skills
            .iter()
            .find(|s| s.name.to_ascii_lowercase().contains(&lower))
            .map(|s| s.level)
            .unwrap_or(0)
    }

    /// Derives realistic `AmmoProfile` and stat-based `CriticalRecoveryProfile` directly from
    /// the character's snapshotted stats and skill ranks.
    pub fn derive_economics(&self, meso_per_star: f64) -> (AmmoProfile, CriticalRecoveryProfile) {
        let l7 = self.skill_level("lucky seven");
        let mastery = self.skill_level("claw mastery");
        let crit_rec = self.skill_level("critical recovery");

        let ammo = if l7 > 0 {
            let mp_per_cast = if l7 >= 11 { 16 } else { 10 };
            // MeowDB Classic World Claw Mastery: Lv 1 = 5% .. Max Lv 20 = 25% star retrieve chance
            let refund_rate = if mastery > 0 {
                (0.04 + (mastery.min(20) as f64 / 20.0) * 0.21).clamp(0.05, 0.25)
            } else {
                0.0
            };
            AmmoProfile {
                enabled: true,
                skill_name: format!("Lucky Seven Lv.{l7}"),
                mp_per_cast,
                mesos_per_cast: (2.0 * meso_per_star).max(0.0),
                refund_rate,
                max_casts_per_tick: 8,
            }
        } else {
            AmmoProfile::disabled()
        };

        let crit_chance = (self.crit_chance_pct / 100.0).clamp(0.0, 1.0);
        // Scale average heal from max HP (~7.5% midpoint of Critical Recovery band) if rank > 0
        let avg_heal_hp = if crit_rec > 0 {
            let pct = (0.04 + (crit_rec as f64 / 20.0) * 0.08).clamp(0.04, 0.15);
            (self.max_hp as f64 * pct).round()
        } else {
            0.0
        };

        let crit_profile = CriticalRecoveryProfile {
            enabled: crit_rec > 0 && crit_chance > 0.0,
            crit_chance,
            hits_per_cast: if l7 > 0 { 2.0 } else { 1.0 },
            proc_chance: if crit_rec > 0 { 1.0 } else { 0.0 },
            avg_heal_hp,
            use_expected_offset_credit: false,
        };

        (ammo, crit_profile)
    }
}

/// Parses recognized text lines from a Character Stat (`S`) window snapshot.
/// Handles formats like `"STR 4"`, `"LUK: 255"`, `"Lv. 49"`, `"HP 2500/2500"`, `"Crit 15%"`.
pub fn parse_stat_sheet_lines(lines: &[&str]) -> CharacterProfile {
    let mut profile = CharacterProfile {
        name: "Unknown".to_string(),
        class_name: "Unknown".to_string(),
        level: 1,
        str_stat: 4,
        dex_stat: 4,
        int_stat: 4,
        luk_stat: 4,
        max_hp: 100,
        max_mp: 100,
        crit_chance_pct: 0.0,
        crit_damage_pct: 100.0,
        weapon_attack: 0,
        skills: Vec::new(),
    };

    for &raw in lines {
        let line = raw.trim();
        let lower = line.to_ascii_lowercase();

        if let Some(val) = extract_labeled_u16(&lower, &["str"]) {
            profile.str_stat = val;
        } else if let Some(val) = extract_labeled_u16(&lower, &["dex"]) {
            profile.dex_stat = val;
        } else if let Some(val) = extract_labeled_u16(&lower, &["int"]) {
            profile.int_stat = val;
        } else if let Some(val) = extract_labeled_u16(&lower, &["luk"]) {
            profile.luk_stat = val;
        } else if let Some(val) = extract_labeled_u16(&lower, &["lv.", "lv", "level"]) {
            if (1..=100).contains(&val) {
                profile.level = val as u8;
            }
        } else if lower.contains("crit") && lower.contains("dmg") {
            if let Some(v) = extract_first_f64(&lower) {
                profile.crit_damage_pct = v;
            }
        } else if lower.contains("crit") {
            if let Some(v) = extract_first_f64(&lower) {
                profile.crit_chance_pct = v;
            }
        } else if lower.starts_with("hp") {
            if let Some((_, max_v)) = extract_pair_u32(&lower) {
                profile.max_hp = max_v;
            }
        } else if lower.starts_with("mp") {
            if let Some((_, max_v)) = extract_pair_u32(&lower) {
                profile.max_mp = max_v;
            }
        } else if lower.starts_with("job") || lower.starts_with("class") {
            if let Some(rest) = line.split_once(':').map(|(_, r)| r.trim()) {
                if !rest.is_empty() {
                    profile.class_name = rest.to_string();
                }
            }
        } else if lower.starts_with("name") {
            if let Some(rest) = line.split_once(':').map(|(_, r)| r.trim()) {
                if !rest.is_empty() {
                    profile.name = rest.to_string();
                }
            }
        }
    }
    profile
}

/// Parses recognized text lines from a Skill (`K`) window snapshot.
/// Handles formats like `"Lucky Seven 20"`, `"Critical Throw Lv.16"`, `"Critical Recovery: 10 / 20"`.
pub fn parse_skill_sheet_lines(lines: &[&str]) -> Vec<SkillRank> {
    const KNOWN_SKILLS: &[&str] = &[
        "Lucky Seven",
        "Claw Mastery",
        "Critical Throw",
        "Critical Recovery",
        "Haste",
        "Claw Booster",
        "Drain",
        "Keen Eyes",
        "Nimble Body",
        "Dark Sight",
        "Double Shot",
        "Arrow Blow",
        "Magic Claw",
        "Heal",
        "Power Strike",
        "Slash Blast",
    ];

    let mut out = Vec::new();
    for &raw in lines {
        let lower = raw.to_ascii_lowercase();
        for &skill in KNOWN_SKILLS {
            let s_low = skill.to_ascii_lowercase();
            if let Some(pos) = lower.find(&s_low) {
                let tail = &lower[(pos + s_low.len())..];
                if let Some(lv) = extract_first_u8(tail) {
                    if !out.iter().any(|r: &SkillRank| r.name == skill) {
                        out.push(SkillRank {
                            name: skill.to_string(),
                            level: lv,
                        });
                    }
                }
            }
        }
    }
    out
}

fn extract_labeled_u16(lower: &str, labels: &[&str]) -> Option<u16> {
    for &lbl in labels {
        if let Some(rest) = lower.strip_prefix(lbl) {
            let next = rest.chars().next();
            if matches!(next, Some(' ' | ':' | '\t' | '.')) || lbl.ends_with('.') {
                let num: String = rest
                    .trim_start_matches(|c: char| !c.is_ascii_digit())
                    .chars()
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                if let Ok(v) = num.parse::<u16>() {
                    return Some(v);
                }
            }
        }
    }
    None
}

fn extract_first_u8(s: &str) -> Option<u8> {
    let digits: String = s
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit())
        .collect();
    digits.parse::<u8>().ok()
}

fn extract_first_f64(s: &str) -> Option<f64> {
    let num: String = s
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(|c| c.is_ascii_digit() || *c == '.')
        .collect();
    num.parse::<f64>().ok()
}

fn extract_pair_u32(s: &str) -> Option<(u32, u32)> {
    let (l, r) = s.split_once('/')?;
    let a: String = l.chars().filter(|c| c.is_ascii_digit()).collect();
    let b: String = r.chars().filter(|c| c.is_ascii_digit()).collect();
    Some((a.parse().ok()?, b.parse().ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_stat_and_skill_sheets_and_derives_economics() {
        let stat_lines = [
            "Name: Edward",
            "Job: Night Walker",
            "Lv. 49",
            "HP 2500/2500",
            "MP 800/800",
            "STR: 4",
            "DEX: 25",
            "INT: 4",
            "LUK: 255",
            "Crit: 15%",
            "Crit Dmg: 142%",
        ];
        let skill_lines = [
            "Lucky Seven Lv.20",
            "Claw Mastery 20",
            "Critical Throw: 16 / 30",
            "Critical Recovery 10",
            "Haste 1",
        ];

        let mut profile = parse_stat_sheet_lines(&stat_lines);
        profile.skills = parse_skill_sheet_lines(&skill_lines);

        assert_eq!(profile.level, 49);
        assert_eq!(profile.str_stat, 4);
        assert_eq!(profile.luk_stat, 255);
        assert_eq!(profile.crit_chance_pct, 15.0);
        assert_eq!(profile.skill_level("Lucky Seven"), 20);
        assert_eq!(profile.skill_level("Critical Throw"), 16);
        assert_eq!(profile.skill_level("Critical Recovery"), 10);

        let (ammo, crit) = profile.derive_economics(150.0);
        assert!(ammo.enabled);
        assert_eq!(ammo.mp_per_cast, 16);
        assert_eq!(ammo.mesos_per_cast, 300.0);
        assert!(crit.enabled);
        assert!((crit.crit_chance - 0.15).abs() < 1e-6);
        assert_eq!(crit.hits_per_cast, 2.0);
        assert!(crit.avg_heal_hp >= 150.0);
    }
}
