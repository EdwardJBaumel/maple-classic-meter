use serde::{Deserialize, Serialize};

/// Structured MapleStory Classic keybind map for a character or layout profile.
/// Stored in SQLite `keybind_profiles` and updated either via the read-only in-game
/// Key Config (`Key Setting` / `QuickSlot`) OCR reader or manual click-to-bind input.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeybindMap {
    // UI Windows
    pub inventory: String,
    pub world_map: String,
    pub equip: String,
    pub stats: String,
    pub skills: String,
    pub key_config: String,
    // Combat & Consumables
    pub primary_attack: String,
    pub jump: String,
    pub pickup: String,
    pub hp_potion: String,
    pub mp_potion: String,
    pub mana_elixir: String,
    // Class Buffs (RuneLite Infobox Timers)
    pub haste: String,
    pub booster: String,
    pub soul_arrow: String,
    pub magic_guard: String,
    pub meditation: String,
    pub bless: String,
    pub rage: String,
}

impl Default for KeybindMap {
    fn default() -> Self {
        Self {
            inventory: "I".to_string(),
            world_map: "W".to_string(),
            equip: "E".to_string(),
            stats: "S".to_string(),
            skills: "K".to_string(),
            key_config: "\\".to_string(),
            primary_attack: "Ctrl".to_string(),
            jump: "Alt".to_string(),
            pickup: "Z".to_string(),
            hp_potion: "End".to_string(),
            mp_potion: "PgDn".to_string(),
            mana_elixir: "Del".to_string(),
            haste: "Shift".to_string(),
            booster: "Ins".to_string(),
            soul_arrow: "Home".to_string(),
            magic_guard: "Home".to_string(),
            meditation: "PgUp".to_string(),
            bless: "PgUp".to_string(),
            rage: "Home".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeybindProfile {
    pub id: Option<i64>,
    pub profile_name: String,
    pub class_name: String,
    pub is_active: bool,
    pub bindings: KeybindMap,
    pub updated_at_ms: u64,
}

impl Default for KeybindProfile {
    fn default() -> Self {
        Self {
            id: None,
            profile_name: "Default Classic".to_string(),
            class_name: "Assassin".to_string(),
            is_active: true,
            bindings: KeybindMap::default(),
            updated_at_ms: 0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeybindChange {
    pub action: String,
    pub key_label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeybindScanReport {
    pub detected_window: bool,
    pub changes: Vec<KeybindChange>,
    pub merged: KeybindMap,
    pub message: String,
}

fn normalize_keycap(token: &str) -> Option<&'static str> {
    let up = token
        .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '\\' && c != '`')
        .to_ascii_uppercase();
    match up.as_str() {
        "ESC" => Some("Esc"),
        "F1" => Some("F1"),
        "F2" => Some("F2"),
        "F3" => Some("F3"),
        "F4" => Some("F4"),
        "F5" => Some("F5"),
        "F6" => Some("F6"),
        "F7" => Some("F7"),
        "F8" => Some("F8"),
        "F9" => Some("F9"),
        "F10" => Some("F10"),
        "F11" => Some("F11"),
        "F12" => Some("F12"),
        "`" | "TILDE" | "GRAVE" => Some("`"),
        "\\" | "BACKSLASH" => Some("\\"),
        "0" => Some("0"),
        "1" => Some("1"),
        "2" => Some("2"),
        "3" => Some("3"),
        "4" => Some("4"),
        "5" => Some("5"),
        "6" => Some("6"),
        "7" => Some("7"),
        "8" => Some("8"),
        "9" => Some("9"),
        "A" => Some("A"),
        "B" => Some("B"),
        "C" => Some("C"),
        "D" => Some("D"),
        "E" => Some("E"),
        "F" => Some("F"),
        "G" => Some("G"),
        "H" => Some("H"),
        "I" => Some("I"),
        "J" => Some("J"),
        "K" => Some("K"),
        "L" => Some("L"),
        "M" => Some("M"),
        "N" => Some("N"),
        "O" => Some("O"),
        "P" => Some("P"),
        "Q" => Some("Q"),
        "R" => Some("R"),
        "S" => Some("S"),
        "T" => Some("T"),
        "U" => Some("U"),
        "V" => Some("V"),
        "W" => Some("W"),
        "X" => Some("X"),
        "Y" => Some("Y"),
        "Z" => Some("Z"),
        "SHIFT" | "SHFT" => Some("Shift"),
        "CTRL" | "CONTROL" => Some("Ctrl"),
        "ALT" => Some("Alt"),
        "SPACE" | "SPC" => Some("Space"),
        "INS" | "INSERT" => Some("Ins"),
        "HM" | "HOME" => Some("Home"),
        "PUP" | "PGUP" | "PAGEUP" => Some("PgUp"),
        "DEL" | "DELETE" => Some("Del"),
        "END" => Some("End"),
        "PDN" | "PGDN" | "PAGEDOWN" => Some("PgDn"),
        _ => None,
    }
}

fn assign_action(map: &mut KeybindMap, action: &str, key: &str) -> Option<KeybindChange> {
    let slot = match action {
        "inventory" => &mut map.inventory,
        "world_map" => &mut map.world_map,
        "equip" => &mut map.equip,
        "stats" => &mut map.stats,
        "skills" => &mut map.skills,
        "key_config" => &mut map.key_config,
        "primary_attack" => &mut map.primary_attack,
        "jump" => &mut map.jump,
        "pickup" => &mut map.pickup,
        "hp_potion" => &mut map.hp_potion,
        "mp_potion" => &mut map.mp_potion,
        "mana_elixir" => &mut map.mana_elixir,
        "haste" => &mut map.haste,
        "booster" => &mut map.booster,
        "soul_arrow" => &mut map.soul_arrow,
        "magic_guard" => &mut map.magic_guard,
        "meditation" => &mut map.meditation,
        "bless" => &mut map.bless,
        "rage" => &mut map.rage,
        _ => return None,
    };
    if slot != key {
        *slot = key.to_string();
    }
    Some(KeybindChange {
        action: action.to_string(),
        key_label: key.to_string(),
    })
}

fn match_action_keyword(word: &str) -> Option<&'static str> {
    match word {
        "ITEM" | "ITEMS" | "INVENTORY" | "INV" => Some("inventory"),
        "WMAP" | "WORLDMAP" | "MAP" => Some("world_map"),
        "EQUIP" | "EQUIPMENT" | "EQP" => Some("equip"),
        "STAT" | "STATS" | "ABILITY" => Some("stats"),
        "SKILL" | "SKILLS" => Some("skills"),
        "KEYCONFIG" | "SHORTCUT" => Some("key_config"),
        "ATTACK" | "ATK" => Some("primary_attack"),
        "JUMP" | "JMP" => Some("jump"),
        "PICKUP" | "LOOT" | "PICK" => Some("pickup"),
        "HPPOT" | "MEAT" | "HPPOTION" => Some("hp_potion"),
        "MPPOT" | "LEMON" | "MPPOTION" => Some("mp_potion"),
        "ELIXIR" | "MANAELIXIR" => Some("mana_elixir"),
        "HASTE" => Some("haste"),
        "BOOSTER" => Some("booster"),
        "SOULARROW" => Some("soul_arrow"),
        "MAGICGUARD" | "GUARD" => Some("magic_guard"),
        "MEDITATION" => Some("meditation"),
        "BLESS" => Some("bless"),
        "RAGE" => Some("rage"),
        _ => None,
    }
}

/// Parses read-only OCR output captured while the player has MapleStory's `KEY CONFIG`
/// (`Key Setting`) window or `QuickSlot` HUD open on screen.
pub fn parse_key_settings_ocr(raw_text: &str, existing: &KeybindMap) -> KeybindScanReport {
    let upper = raw_text.to_ascii_uppercase();
    let detected_window = upper.contains("KEY CONFIG")
        || upper.contains("KEY SETTING")
        || upper.contains("QUICK SLOT")
        || upper.contains("DEFAULT")
        || upper.contains("DELETE ALL");

    let mut merged = existing.clone();
    let mut changes = Vec::new();

    for line in raw_text.lines() {
        let tokens: Vec<&str> = line
            .split(|c: char| c.is_whitespace() || c == ':' || c == '=' || c == '[' || c == ']')
            .filter(|t| !t.is_empty())
            .collect();
        for pair in tokens.windows(2) {
            let w0 = pair[0].to_ascii_uppercase();
            let w1 = pair[1].to_ascii_uppercase();
            if let (Some(act), Some(key)) = (match_action_keyword(&w0), normalize_keycap(&w1)) {
                if let Some(ch) = assign_action(&mut merged, act, key) {
                    if !changes
                        .iter()
                        .any(|c: &KeybindChange| c.action == ch.action)
                    {
                        changes.push(ch);
                    }
                }
            } else if let (Some(key), Some(act)) =
                (normalize_keycap(&w0), match_action_keyword(&w1))
            {
                if let Some(ch) = assign_action(&mut merged, act, key) {
                    if !changes
                        .iter()
                        .any(|c: &KeybindChange| c.action == ch.action)
                    {
                        changes.push(ch);
                    }
                }
            }
        }
    }

    let message = if !changes.is_empty() {
        format!(
            "Detected {} keybind(s) from Key Config screen.",
            changes.len()
        )
    } else if detected_window {
        "Key Config window detected (icon-only slots can be clicked below to bind).".to_string()
    } else {
        "Open Key Config (\\) in MapleStory and click Scan, or bind keys directly below."
            .to_string()
    };

    KeybindScanReport {
        detected_window,
        changes,
        merged,
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_rebound_keys_from_key_config_ocr() {
        let base = KeybindMap::default();
        let ocr = "KEY CONFIG\nITEM [B] WMAP [M]\nSHIFT HASTE INS BOOSTER\nDEL ELIXIR PGUP HPPOT";
        let report = parse_key_settings_ocr(ocr, &base);
        assert!(report.detected_window);
        assert_eq!(report.merged.inventory, "B");
        assert_eq!(report.merged.world_map, "M");
        assert_eq!(report.merged.haste, "Shift");
        assert_eq!(report.merged.booster, "Ins");
        assert_eq!(report.merged.mana_elixir, "Del");
        assert_eq!(report.merged.hp_potion, "PgUp");
    }
}
