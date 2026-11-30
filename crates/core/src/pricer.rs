use serde::{Deserialize, Serialize};

use crate::frame::{LumaImage, Rect};
use crate::gamedb::compute_safe_sell_list;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceCheckLinks {
    pub mesowatch_url: String,
    pub meso_dot_watch_url: String,
    pub cozy_url: String,
    pub meowdb_url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParsedItemTooltip {
    pub canonical_name: String,
    pub raw_title: String,
    pub category: String,
    pub match_confidence: f32,
    pub scrolled_plus: Option<u8>,
    pub upgrades_available: Option<u8>,
    pub req_level: Option<u8>,
    pub weapon_attack: Option<u16>,
    pub magic_attack: Option<u16>,
    pub stat_summary: Vec<String>,
    pub npc_price: Option<u64>,
    pub quest_safe_to_sell: Option<bool>,
    pub quest_remaining_qty: u32,
    pub diagnostic_code: Option<String>,
    pub links: PriceCheckLinks,
}

const CLASSIC_TRADEABLE_ITEMS: &[(&str, &str)] = &[
    // Throwing Stars
    ("Subi Throwing-Stars", "Throwing Star"),
    ("Wolbi Throwing-Stars", "Throwing Star"),
    ("Mokbi Throwing-Stars", "Throwing Star"),
    ("Kumbi Throwing-Stars", "Throwing Star"),
    ("Tobi Throwing-Stars", "Throwing Star"),
    ("Steely Throwing-Knives", "Throwing Star"),
    ("Ilbi Throwing-Stars", "Throwing Star"),
    // Scrolls (60% & 10% High-Volume FM Staples)
    ("Scroll for Gloves for ATT 60%", "Scroll"),
    ("Scroll for Gloves for ATT 10%", "Scroll"),
    ("Scroll for Gloves for DEX 60%", "Scroll"),
    ("Scroll for Gloves for DEX 10%", "Scroll"),
    ("Scroll for Claw for ATT 60%", "Scroll"),
    ("Scroll for Claw for ATT 10%", "Scroll"),
    ("Scroll for Dagger for ATT 60%", "Scroll"),
    ("Scroll for Dagger for ATT 10%", "Scroll"),
    ("Scroll for Overall Armor for DEX 60%", "Scroll"),
    ("Scroll for Overall Armor for DEX 10%", "Scroll"),
    ("Scroll for Overall Armor for INT 60%", "Scroll"),
    ("Scroll for Overall Armor for INT 10%", "Scroll"),
    ("Scroll for Overall Armor for LUK 60%", "Scroll"),
    ("Scroll for Overall Armor for LUK 10%", "Scroll"),
    ("Scroll for Overall Armor for STR 60%", "Scroll"),
    ("Scroll for Overall Armor for STR 10%", "Scroll"),
    ("Scroll for Helmet for DEX 60%", "Scroll"),
    ("Scroll for Helmet for INT 60%", "Scroll"),
    ("Scroll for Helmet for ACC 60%", "Scroll"),
    ("Scroll for Cape for INT 60%", "Scroll"),
    ("Scroll for Cape for LUK 60%", "Scroll"),
    ("Scroll for Cape for DEX 60%", "Scroll"),
    ("Scroll for Cape for STR 60%", "Scroll"),
    ("Scroll for Shoes for Jump 60%", "Scroll"),
    ("Scroll for Shoes for Jump 10%", "Scroll"),
    ("Scroll for Shoes for Speed 60%", "Scroll"),
    ("Scroll for Shoes for DEX 60%", "Scroll"),
    ("Scroll for Ear Accessory for INT 60%", "Scroll"),
    ("Scroll for Ear Accessory for INT 10%", "Scroll"),
    ("Scroll for Ear Accessory for DEX 60%", "Scroll"),
    ("Scroll for One-Handed Sword for ATT 60%", "Scroll"),
    ("Scroll for Two-Handed Sword for ATT 60%", "Scroll"),
    ("Scroll for Spear for ATT 60%", "Scroll"),
    ("Scroll for Spear for ATT 10%", "Scroll"),
    ("Scroll for Pole Arm for ATT 60%", "Scroll"),
    ("Scroll for Bow for ATT 60%", "Scroll"),
    ("Scroll for Bow for ATT 10%", "Scroll"),
    ("Scroll for Crossbow for ATT 60%", "Scroll"),
    ("Scroll for Wand for Magic Att. 60%", "Scroll"),
    ("Scroll for Wand for Magic Att. 10%", "Scroll"),
    ("Scroll for Staff for Magic Att. 60%", "Scroll"),
    ("Scroll for Staff for Magic Att. 10%", "Scroll"),
    // Iconic Classic Equips
    ("Work Gloves", "Equip"),
    ("Brown Work Gloves", "Equip"),
    ("Yellow Work Gloves", "Equip"),
    ("Red Marker", "Equip"),
    ("Pan Lid", "Equip"),
    ("Maple Shield", "Equip"),
    ("Esther Shield", "Equip"),
    ("Mystic Shield", "Equip"),
    ("Sauna Robe", "Equip"),
    ("Blue Sauna Robe", "Equip"),
    ("Red Sauna Robe", "Equip"),
    ("Bathrobe for Men", "Equip"),
    ("Bathrobe for Women", "Equip"),
    ("Brown Bamboo Hat", "Equip"),
    ("Green Bamboo Hat", "Equip"),
    ("Blue Bamboo Hat", "Equip"),
    ("Icarus Cape (1)", "Equip"),
    ("Icarus Cape (2)", "Equip"),
    ("Icarus Cape (3)", "Equip"),
    ("Old Raggedy Cape", "Equip"),
    ("Pink Adventurer Cape", "Equip"),
    ("Yellow Snowshoes", "Equip"),
    ("Violet Snowshoes", "Equip"),
    ("Snowshoes", "Equip"),
    ("Single Earring", "Equip"),
    ("Emerald Earrings", "Equip"),
    ("Red Whip", "Equip"),
    ("Korean Fan", "Equip"),
    ("Kandayo", "Equip"),
    ("Scarab", "Equip"),
    ("Skanda", "Equip"),
    ("Meba", "Equip"),
    ("Slain", "Equip"),
    ("Dark Slain", "Equip"),
    ("Evil Wings", "Equip"),
    ("Yellow Umbrella", "Equip"),
    ("Sky Ski", "Equip"),
    ("Highland Claymore", "Equip"),
    // Ores, Plates, Screws & Crafting Materials
    ("Screw", "Material / ETC"),
    ("Processed Wood", "Material / ETC"),
    ("Steel Ore", "Material / ETC"),
    ("Steel Plate", "Material / ETC"),
    ("Mithril Ore", "Material / ETC"),
    ("Mithril Plate", "Material / ETC"),
    ("Bronze Ore", "Material / ETC"),
    ("Silver Ore", "Material / ETC"),
    ("Orihalcon Ore", "Material / ETC"),
    ("Gold Ore", "Material / ETC"),
    ("Garnet Ore", "Material / ETC"),
    ("Diamond Ore", "Material / ETC"),
    ("Black Crystal Ore", "Material / ETC"),
    ("Dark Crystal Ore", "Material / ETC"),
    ("Power Crystal Ore", "Material / ETC"),
    ("DEX Crystal Ore", "Material / ETC"),
    ("INT Crystal Ore", "Material / ETC"),
    ("LUK Crystal Ore", "Material / ETC"),
    ("Moon Rock", "Material / ETC"),
    ("Star Rock", "Material / ETC"),
    ("Ancient Scroll", "Material / ETC"),
    ("Flaming Feather", "Material / ETC"),
    ("Piece of Ice", "Material / ETC"),
];

pub fn build_price_check_links(item_name: &str) -> PriceCheckLinks {
    let encoded = url_encode_item(item_name.trim());
    PriceCheckLinks {
        mesowatch_url: format!("https://maplestory.watch/market?q={encoded}"),
        meso_dot_watch_url: format!("https://meso.watch/?search={encoded}"),
        cozy_url: format!("https://cozy.markets/?q={encoded}"),
        meowdb_url: format!("https://meowdb.com/msclassic/market?q={encoded}"),
    }
}

fn url_encode_item(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.' {
            out.push(b as char);
        } else if b == b' ' {
            out.push_str("%20");
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

/// Locates a MapleStory Classic hover item tooltip box inside a full-client grayscale frame:
/// Classic tooltips render a crisp 1px bright white inner border (`luma >= 200`) framing a
/// dark-navy translucent interior (`mean interior luma <= 78` with bright text).
pub fn detect_item_tooltip_roi(frame: &LumaImage) -> Option<Rect> {
    let w = frame.width;
    let h = frame.height;
    if w < 140 || h < 80 {
        return None;
    }

    let mut best: Option<(u32, Rect)> = None;
    let max_y = h.saturating_sub(64);
    let mut y = 2u32;
    while y < max_y {
        let mut probe_x = 8u32;
        while probe_x < w.saturating_sub(16) {
            if frame.get(probe_x, y) < 200 {
                probe_x += 16;
                continue;
            }
            let mut x = probe_x;
            while x > 0 && frame.get(x - 1, y) >= 195 {
                x -= 1;
            }
            let mut run_end = probe_x;
            while run_end < w && frame.get(run_end, y) >= 195 {
                run_end += 1;
            }
            let box_w = run_end.saturating_sub(x);
            if (120..=560).contains(&box_w) {
                let mut bottom_y = y + 1;
                let max_b = (y + 440).min(h - 1);
                let mut found_bottom: Option<u32> = None;
                while bottom_y <= max_b {
                    let left_ok = frame.get(x, bottom_y) >= 185
                        || frame.get(x.saturating_add(1), bottom_y) >= 185;
                    let right_x = run_end.saturating_sub(1);
                    let right_ok = frame.get(right_x, bottom_y) >= 185
                        || frame.get(right_x.saturating_sub(1), bottom_y) >= 185;
                    if !left_ok && !right_ok && bottom_y > y + 56 {
                        break;
                    }
                    if bottom_y >= y + 56 {
                        let mid1 = frame.get(x + box_w / 3, bottom_y) >= 195;
                        let mid2 = frame.get(x + (box_w * 2) / 3, bottom_y) >= 195;
                        if mid1 && mid2 {
                            found_bottom = Some(bottom_y);
                        }
                    }
                    bottom_y += 1;
                }
                if let Some(by) = found_bottom {
                    let box_h = by - y + 1;
                    let mut sum = 0u64;
                    let mut samples = 0u64;
                    let mut bright_text = 0u64;
                    let sy_end = (by.saturating_sub(3)).max(y + 4);
                    let sx_end = (run_end.saturating_sub(4)).max(x + 4);
                    let mut sy = y + 4;
                    while sy < sy_end {
                        let mut sx = x + 4;
                        while sx < sx_end {
                            let px = frame.get(sx, sy);
                            sum += u64::from(px);
                            samples += 1;
                            if px >= 185 {
                                bright_text += 1;
                            }
                            sx += 2;
                        }
                        sy += 1;
                    }
                    if let Some(mean) = sum.checked_div(samples) {
                        if mean <= 78 && bright_text >= 8 {
                            let area = box_w * box_h;
                            let replace = best.map(|(b_area, _)| area > b_area).unwrap_or(true);
                            if replace {
                                best = Some((area, Rect::new(x, y, box_w, box_h)));
                            }
                        }
                    }
                }
            }
            probe_x = run_end.saturating_add(8);
        }
        y += 1;
    }
    best.map(|(_, r)| r)
}

fn normalize_for_item_match(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for c in raw.chars() {
        let lower = c.to_ascii_lowercase();
        let mapped = match lower {
            '0' if out.ends_with("scr") => 'o',
            '1' if out.ends_with("scro") || out.ends_with("scrol") || out.ends_with("g") => 'l',
            '-' | '\'' | '.' | ':' => ' ',
            _ => lower,
        };
        if mapped.is_ascii_alphanumeric() || mapped == '%' || mapped == ' ' {
            out.push(mapped);
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn token_similarity(a: &str, b: &str) -> f32 {
    let na = normalize_for_item_match(a);
    let nb = normalize_for_item_match(b);
    if na.is_empty() || nb.is_empty() {
        return 0.0;
    }
    if na == nb {
        return 1.0;
    }
    if na.contains(&nb) || nb.contains(&na) {
        let min_l = na.len().min(nb.len()) as f32;
        let max_l = na.len().max(nb.len()) as f32;
        if min_l >= 6.0 {
            return (0.80 + 0.18 * (min_l / max_l)).min(0.97);
        }
    }
    let ta: Vec<&str> = na.split_whitespace().collect();
    let tb: Vec<&str> = nb.split_whitespace().collect();
    let mut hits = 0usize;
    for wt in &tb {
        if ta.iter().any(|wa| wa == wt || edit_dist_le_1(wa, wt)) {
            hits += 1;
        }
    }
    hits as f32 / (ta.len().max(tb.len()) as f32)
}

fn edit_dist_le_1(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let ca: Vec<char> = a.chars().collect();
    let cb: Vec<char> = b.chars().collect();
    if ca.len().abs_diff(cb.len()) > 1 || ca.len().min(cb.len()) < 4 {
        return false;
    }
    let mut i = 0;
    let mut j = 0;
    let mut diffs = 0;
    while i < ca.len() && j < cb.len() {
        if ca[i] == cb[j] {
            i += 1;
            j += 1;
        } else {
            diffs += 1;
            if diffs > 1 {
                return false;
            }
            if ca.len() > cb.len() {
                i += 1;
            } else if cb.len() > ca.len() {
                j += 1;
            } else {
                i += 1;
                j += 1;
            }
        }
    }
    if i < ca.len() || j < cb.len() {
        diffs += 1;
    }
    diffs <= 1
}

fn strip_scrolled_suffix(line: &str) -> (String, Option<u8>) {
    let trimmed = line.trim();
    if let Some(open) = trimmed.rfind("(+") {
        let rest = &trimmed[open + 2..];
        if let Some(close) = rest.find(')') {
            if let Ok(n) = rest[..close].trim().parse::<u8>() {
                return (trimmed[..open].trim().to_string(), Some(n));
            }
        }
    }
    (trimmed.to_string(), None)
}

fn extract_stat_after_label(lower_text: &str, labels: &[&str]) -> Option<u16> {
    let is_delim = |c: char| c.is_whitespace() || c == ':' || c == '+';
    for lbl in labels {
        if let Some(pos) = lower_text.find(lbl) {
            let tail = &lower_text[pos + lbl.len()..];
            for tok in tail.split(is_delim).take(4) {
                let digits: String = tok.chars().filter(|c| c.is_ascii_digit()).collect();
                if !digits.is_empty() {
                    if let Ok(v) = digits.parse::<u16>() {
                        return Some(v);
                    }
                }
            }
        }
    }
    None
}

fn is_noise_tooltip_line(line: &str) -> bool {
    let l = line.trim().to_ascii_lowercase();
    if l.len() < 3 {
        return true;
    }
    let prefixes = [
        "req ",
        "beginner",
        "warrior",
        "magician",
        "bowman",
        "thief",
        "category",
        "weapon attack",
        "magic attack",
        "weapon def",
        "magic def",
        "number of upgrades",
        "upgrades available",
        "attack speed",
        "untradeable",
        "one-of-a-kind",
        "equip",
        "item",
        "meso",
    ];
    prefixes.iter().any(|p| l.starts_with(p))
}

/// Parses OS OCR text from a hovered Classic item tooltip (or manual item query) into a
/// canonicalized `ParsedItemTooltip` with rolled stats, Safe-Sell status, and MesoWatch links.
pub fn parse_item_tooltip_ocr(
    raw_ocr: &str,
    completed_quest_ids: &[String],
) -> Option<ParsedItemTooltip> {
    let lines: Vec<&str> = raw_ocr
        .lines()
        .flat_map(|l| l.split('|'))
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .collect();
    if lines.is_empty() {
        return None;
    }

    let safe_sell_catalog = compute_safe_sell_list(completed_quest_ids);
    let mut best_match: Option<(String, String, f32, Option<u8>, String)> = None;

    for candidate_line in lines.iter().take(10) {
        if is_noise_tooltip_line(candidate_line) {
            continue;
        }
        let (clean_title, plus_n) = strip_scrolled_suffix(candidate_line);
        if clean_title
            .chars()
            .filter(|c| c.is_ascii_alphabetic())
            .count()
            < 3
        {
            continue;
        }

        for &(item_name, item_cat) in CLASSIC_TRADEABLE_ITEMS {
            let sim = token_similarity(&clean_title, item_name);
            let better = best_match.as_ref().map(|b| sim > b.2).unwrap_or(true);
            if sim >= 0.65 && better {
                best_match = Some((
                    item_name.to_string(),
                    item_cat.to_string(),
                    sim,
                    plus_n,
                    candidate_line.to_string(),
                ));
            }
        }
        for etc in &safe_sell_catalog {
            let sim = token_similarity(&clean_title, &etc.item_name);
            let better = best_match.as_ref().map(|b| sim > b.2).unwrap_or(true);
            if sim >= 0.65 && better {
                best_match = Some((
                    etc.item_name.clone(),
                    "Quest / ETC".to_string(),
                    sim,
                    plus_n,
                    candidate_line.to_string(),
                ));
            }
        }
    }

    let (canonical_name, category, match_confidence, scrolled_plus, raw_title, diag_code) =
        if let Some((cname, cat, conf, plus_n, rtitle)) = best_match {
            let code = if conf < 0.72 {
                Some("MCM-PRC-302".to_string())
            } else {
                None
            };
            (cname, cat, conf, plus_n, rtitle, code)
        } else {
            let fallback_line = lines.iter().find(|l| {
                !is_noise_tooltip_line(l)
                    && l.chars().filter(|c| c.is_ascii_alphabetic()).count() >= 3
            })?;
            let (clean_fb, plus_n) = strip_scrolled_suffix(fallback_line);
            (
                clean_fb,
                "Use / Unlisted".to_string(),
                0.55,
                plus_n,
                (*fallback_line).to_string(),
                Some("MCM-PRC-302".to_string()),
            )
        };

    let lower_all = raw_ocr.to_ascii_lowercase();
    let req_level = extract_stat_after_label(&lower_all, &["req lev", "req lv"])
        .and_then(|v| u8::try_from(v).ok());
    let weapon_attack = extract_stat_after_label(&lower_all, &["weapon attack", "weapon att"]);
    let magic_attack = extract_stat_after_label(&lower_all, &["magic attack", "magic att"]);
    let upgrades_available = extract_stat_after_label(
        &lower_all,
        &["number of upgrades available", "upgrades available"],
    )
    .and_then(|v| u8::try_from(v).ok());

    let mut stat_summary = Vec::new();
    if let Some(p) = scrolled_plus {
        stat_summary.push(format!("Scrolled +{p}"));
    }
    if let Some(wa) = weapon_attack {
        stat_summary.push(format!("Weapon ATT: {wa}"));
    }
    if let Some(ma) = magic_attack {
        stat_summary.push(format!("Magic ATT: {ma}"));
    }
    for (stat_lbl, prefix) in [
        ("str :", "STR"),
        ("str:", "STR"),
        ("dex :", "DEX"),
        ("dex:", "DEX"),
        ("int :", "INT"),
        ("int:", "INT"),
        ("luk :", "LUK"),
        ("luk:", "LUK"),
        ("accuracy :", "ACC"),
        ("avoidability :", "Avoid"),
    ] {
        if stat_summary.iter().any(|s| s.starts_with(prefix)) {
            continue;
        }
        if let Some(val) = extract_stat_after_label(&lower_all, &[stat_lbl]) {
            if val > 0 && val <= 999 {
                stat_summary.push(format!("{prefix}: +{val}"));
            }
        }
    }
    if let Some(slots) = upgrades_available {
        stat_summary.push(format!("Slots Left: {slots}"));
    }

    let safe_entry = safe_sell_catalog
        .iter()
        .find(|e| e.item_name.eq_ignore_ascii_case(&canonical_name));
    let npc_price = safe_entry.map(|e| u64::from(e.npc_price));
    let quest_safe_to_sell = safe_entry.map(|e| e.safe_to_sell);
    let quest_remaining_qty = safe_entry.map(|e| e.remaining_needed).unwrap_or(0);
    let links = build_price_check_links(&canonical_name);

    Some(ParsedItemTooltip {
        canonical_name,
        raw_title,
        category,
        match_confidence,
        scrolled_plus,
        upgrades_available,
        req_level,
        weapon_attack,
        magic_attack,
        stat_summary,
        npc_price,
        quest_safe_to_sell,
        quest_remaining_qty,
        diagnostic_code: diag_code,
        links,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_scrolled_equip_and_noisy_scroll_tooltip_to_exact_mesowatch_links() {
        let wg_ocr = concat!(
            "Work Gloves (+3)\n",
            "REQ LEV : 10\n",
            "WEAPON ATTACK : 6\n",
            "NUMBER OF UPGRADES AVAILABLE : 2"
        );
        let wg = parse_item_tooltip_ocr(wg_ocr, &[]).expect("parsed work gloves");
        assert_eq!(wg.canonical_name, "Work Gloves");
        assert_eq!(wg.scrolled_plus, Some(3));
        assert_eq!(wg.weapon_attack, Some(6));
        assert_eq!(wg.upgrades_available, Some(2));
        assert!(wg.links.mesowatch_url.contains("Work%20Gloves"));

        let noisy_scroll = "Scro11 for G1oves for ATT 60%\nSuccess Rate: 60%\nWeapon Attack +2";
        let sc = parse_item_tooltip_ocr(noisy_scroll, &[]).expect("parsed scroll");
        assert_eq!(sc.canonical_name, "Scroll for Gloves for ATT 60%");
        assert_eq!(sc.category, "Scroll");
        assert!(sc.match_confidence >= 0.72);
    }

    #[test]
    fn detects_classic_dark_tooltip_box_with_white_inner_border() {
        let mut frame = LumaImage::filled(800, 600, 140);
        // Paint dark tooltip at odd coords (221, 141) size 200x120 with 245 white inner border
        for y in 141..261 {
            for x in 221..421 {
                let border = x == 221 || x == 420 || y == 141 || y == 260;
                frame.set(x, y, if border { 245 } else { 22 });
            }
        }
        // Paint 1px-tall bright text strokes inside the tooltip
        for x in 245..355 {
            frame.set(x, 160, 235);
            frame.set(x, 185, 220);
        }
        let roi = detect_item_tooltip_roi(&frame).expect("tooltip ROI located");
        assert_eq!(roi.x, 221);
        assert_eq!(roi.y, 141);
        assert_eq!(roi.w, 200);
        assert_eq!(roi.h, 120);
    }
}
