use serde::{Deserialize, Serialize};

use crate::frame::{hamming_distance, LumaImage};

/// Curated MapleStory Classic World map catalog for fuzzy matching WinRT OCR output.
pub const CLASSIC_MAPS: &[&str] = &[
    "Forgotten Hollow",
    "Forgotten Hollow I",
    "Forgotten Hollow II",
    "Forgotten Hollow III",
    "Lith Harbor",
    "Henesys",
    "Henesys Hunting Ground I",
    "Henesys Hunting Ground II",
    "Henesys Hunting Ground III",
    "Henesys Park",
    "Henesys Market",
    "Ellinia",
    "The Tree That Grew I",
    "The Tree That Grew II",
    "The Tree That Grew III",
    "North Forest: Green Tree Trunk",
    "South Forest: Tree Dungeon I",
    "Forest of Evil I",
    "Forest of Evil II",
    "Perion",
    "West Rocky Mountain I",
    "West Rocky Mountain II",
    "West Rocky Mountain III",
    "West Rocky Mountain IV",
    "East Rocky Mountain I",
    "East Rocky Mountain II",
    "East Rocky Mountain III",
    "East Rocky Mountain IV",
    "Excavation Site I",
    "Excavation Site II",
    "Excavation Site III",
    "Wild Boar Land",
    "Land of Wild Boar",
    "Land of Wild Boar II",
    "Burnt Land I",
    "Burnt Land II",
    "Burnt Land III",
    "Burnt Land IV",
    "Kerning City",
    "Kerning City Subway",
    "Line 1 Area 1",
    "Line 1 Area 2",
    "Line 1 Area 3",
    "Line 1 Area 4",
    "Line 2 Area 1",
    "Line 2 Area 2",
    "Line 2 Area 3",
    "The Swamp of Despair I",
    "The Swamp of Despair II",
    "The Swamp of Despair III",
    "Dangerous Croco I",
    "Dangerous Croco II",
    "Construction Site North of Kerning City",
    "Sleepywood",
    "Ant Tunnel I",
    "Ant Tunnel II",
    "Ant Tunnel III",
    "Ant Tunnel IV",
    "Ant Tunnel Park",
    "Sleepy Dungeon I",
    "Sleepy Dungeon II",
    "Sleepy Dungeon III",
    "Sleepy Dungeon IV",
    "Sleepy Dungeon V",
    "Another Entrance",
    "The Tunnel That Lost Light I",
    "The Tunnel That Lost Light II",
    "Drake's Meal Table",
    "Drake's Hunting Ground",
    "Cold Cradle",
    "Ice Valley I",
    "Ice Valley II",
    "Sanctuary Entrance I",
    "Sanctuary Entrance II",
    "Sanctuary Entrance III",
    "Sanctuary Entrance IV",
    "Florina Beach",
    "Lorang Lorang Lorang",
    "Lorang and Clang",
    "Clang and Lorang",
    "Hot Sand",
    "Golem's Temple I",
    "Golem's Temple II",
    "Golem's Temple III",
    "Golem's Temple IV",
    "Golem's Temple Entrance",
    "Monkey Swamp I",
    "Monkey Swamp II",
    "Monkey Swamp III",
    "Dark Cave",
    "Pig Beach",
    "Nautilus Harbor",
    "Orbis",
    "Orbis Park",
    "Cloud Park I",
    "Cloud Park II",
    "Cloud Park III",
    "Cloud Park IV",
    "Cloud Park V",
    "Cloud Park VI",
    "Garden of Red I",
    "Garden of Yellow I",
    "Garden of Blue I",
    "Stairway to the Sky I",
    "Stairway to the Sky II",
    "Orbis Tower <1F>",
    "Orbis Tower <8F>",
    "Orbis Tower <16F>",
    "El Nath",
    "El Nath Market",
    "Sharp Cliff I",
    "Sharp Cliff II",
    "Dead Mine I",
    "Dead Mine II",
    "Dead Mine III",
    "Dead Mine IV",
    "Forest of Dead Trees I",
    "Forest of Dead Trees II",
    "Forest of Dead Trees III",
    "Forest of Dead Trees IV",
    "Ludibrium",
    "Eos Tower 100th Floor",
    "Terrace Hall",
    "Cloud Terrace<1>",
    "Cloud Terrace<2>",
    "Sky Terrace<1>",
    "Sky Terrace<2>",
    "Toy Factory <Apparatus Room>",
    "Toy Factory <Process 1> Zone 4",
    "Path of Time <1>",
    "Path of Time <2>",
    "Path of Time <3>",
    "Path of Time <4>",
    "Forgotten Path of Time <1>",
    "Forgotten Path of Time <2>",
    "Forgotten Path of Time <3>",
    "Forgotten Path of Time <4>",
    "Warped Path of Time <1>",
    "Warped Path of Time <2>",
    "Warped Path of Time <3>",
    "Warped Path of Time <4>",
    "Omega Sector",
    "Korean Folk Town",
    "Aquarium",
    "Leafre",
    "Mu Lung",
    "Herb Town",
    "Free Market Entrance",
    "Free Market",
];

/// Town and safe-zone map names where active grinding timers should automatically pause.
pub const TOWN_MAPS: &[&str] = &[
    "Lith Harbor",
    "Henesys",
    "Henesys Park",
    "Henesys Market",
    "Ellinia",
    "Perion",
    "Kerning City",
    "Kerning City Subway",
    "Sleepywood",
    "Florina Beach",
    "Nautilus Harbor",
    "Orbis",
    "Orbis Park",
    "El Nath",
    "El Nath Market",
    "Ludibrium",
    "Omega Sector",
    "Korean Folk Town",
    "Aquarium",
    "Leafre",
    "Mu Lung",
    "Herb Town",
    "Free Market Entrance",
    "Free Market",
];

/// Returns `true` when `map_name` is a town or Free Market safe zone.
pub fn is_town_map(map_name: &str) -> bool {
    let lower = map_name.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return false;
    }
    if lower.starts_with("free market") {
        return true;
    }
    TOWN_MAPS
        .iter()
        .any(|t| t.eq_ignore_ascii_case(map_name.trim()))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapMatch {
    pub name: String,
    pub score: f32,
    pub raw_ocr: String,
}

/// Normalizes common Roman numeral and punctuation OCR confusions (e.g. `Vil` -> `VII`, `lV` -> `IV`).
pub fn normalize_ocr_map_text(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .chars()
        .map(|c| match c {
            '|' => 'I',
            '_' => ' ',
            _ => c,
        })
        .collect();
    cleaned
        .split_whitespace()
        .map(|tok| match tok {
            "l" | "Il" | "ll" => "II",
            "lll" | "Ill" => "III",
            "lV" | "1V" => "IV",
            "Vl" => "VI",
            "Vll" | "Vil" => "VII",
            "Vlll" | "Vill" => "VIII",
            other => other,
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Fuzzy-matches a raw OCR map title against the Classic World map catalog.
pub fn match_classic_map(raw_ocr: &str) -> Option<MapMatch> {
    let norm = normalize_ocr_map_text(raw_ocr);
    if norm.len() < 3 {
        return None;
    }
    let norm_lower = norm.to_ascii_lowercase();
    let mut best: Option<(&str, f32)> = None;

    for &candidate in CLASSIC_MAPS {
        let cand_lower = candidate.to_ascii_lowercase();
        let dist = levenshtein(&norm_lower, &cand_lower);
        let max_len = norm_lower.len().max(cand_lower.len()).max(1);
        let score = 1.0 - (dist as f32 / max_len as f32);
        if best.map(|(_, s)| score > s).unwrap_or(true) {
            best = Some((candidate, score));
        }
    }

    let (name, score) = best?;
    if score >= 0.68 {
        Some(MapMatch {
            name: name.to_string(),
            score,
            raw_ocr: raw_ocr.to_string(),
        })
    } else {
        None
    }
}

/// Resolves raw minimap OCR text either to a curated Classic map match or, if unlisted,
/// to a sanitized raw map label (requiring at least 4 alphabetic characters).
pub fn resolve_map_title(raw_ocr: &str) -> Option<MapMatch> {
    if let Some(m) = match_classic_map(raw_ocr) {
        return Some(m);
    }
    let norm = normalize_ocr_map_text(raw_ocr);
    let cleaned: String = norm
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, ' ' | '\'' | '-' | ':' | '<' | '>'))
        .collect();
    let trimmed = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let alpha_count = trimmed.chars().filter(|c| c.is_ascii_alphabetic()).count();
    if alpha_count >= 4 && trimmed.len() <= 48 {
        Some(MapMatch {
            name: trimmed,
            score: 0.5,
            raw_ocr: raw_ocr.to_string(),
        })
    } else {
        None
    }
}

/// Perceptual-hash change gate for the minimap title bar so OS OCR (`Windows.Media.Ocr`)
/// only executes when the player actually changes maps (skips >99% of frames).
#[derive(Debug, Clone)]
pub struct MapChangeGate {
    last_hash: Option<u64>,
    hamming_threshold: u32,
    skipped_frames: u64,
    triggered_ocr_calls: u64,
}

impl Default for MapChangeGate {
    fn default() -> Self {
        Self::new(6)
    }
}

impl MapChangeGate {
    pub fn new(hamming_threshold: u32) -> Self {
        Self {
            last_hash: None,
            hamming_threshold,
            skipped_frames: 0,
            triggered_ocr_calls: 0,
        }
    }

    /// Returns `true` if the minimap title pixels changed enough to warrant running OCR.
    pub fn should_run_ocr(&mut self, minimap_title_roi: &LumaImage) -> bool {
        let h = minimap_title_roi.dhash_64();
        let changed = match self.last_hash {
            None => true,
            Some(prev) => hamming_distance(prev, h) >= self.hamming_threshold,
        };
        if changed {
            self.last_hash = Some(h);
            self.triggered_ocr_calls += 1;
            true
        } else {
            self.skipped_frames += 1;
            false
        }
    }

    pub fn stats(&self) -> (u64, u64) {
        (self.triggered_ocr_calls, self.skipped_frames)
    }
}

pub fn levenshtein(a: &str, b: &str) -> usize {
    let a_bytes = a.as_bytes();
    let b_bytes = b.as_bytes();
    let m = a_bytes.len();
    let n = b_bytes.len();
    let mut prev: Vec<usize> = (0..=n).collect();
    let mut curr = vec![0usize; n + 1];

    for i in 1..=m {
        curr[0] = i;
        for j in 1..=n {
            let cost = if a_bytes[i - 1] == b_bytes[j - 1] {
                0
            } else {
                1
            };
            curr[j] = (prev[j] + 1).min(curr[j - 1] + 1).min(prev[j - 1] + cost);
        }
        std::mem::swap(&mut prev, &mut curr);
    }
    prev[n]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fuzzy_matcher_corrects_roman_numeral_and_ocr_noise() {
        let m1 = match_classic_map("Ant Tunnel lll").unwrap();
        assert_eq!(m1.name, "Ant Tunnel III");
        let m2 = match_classic_map("Forgoten Holow").unwrap();
        assert_eq!(m2.name, "Forgotten Hollow");
        let m3 = match_classic_map("Golem's Temple lV").unwrap();
        assert_eq!(m3.name, "Golem's Temple IV");
    }

    #[test]
    fn change_gate_skips_identical_minimap_frames() {
        let mut gate = MapChangeGate::default();
        let mut roi = LumaImage::filled(120, 18, 20);
        for x in 10..60 {
            roi.set(x, 8, 240);
        }
        assert!(gate.should_run_ocr(&roi));
        for _ in 0..50 {
            assert!(!gate.should_run_ocr(&roi));
        }
        assert_eq!(gate.stats(), (1, 50));
    }

    #[test]
    fn town_detection_and_raw_fallback_work_cleanly() {
        assert!(is_town_map("Henesys"));
        assert!(is_town_map("Free Market 4"));
        assert!(!is_town_map("Forgotten Hollow"));
        let unlisted = resolve_map_title("Hidden Street: Secret Garden").unwrap();
        assert_eq!(unlisted.name, "Hidden Street: Secret Garden");
        assert!(resolve_map_title("12").is_none());
    }
}
