use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::frame::{hamming_distance, LumaImage, Rect};
use crate::glyph::GlyphBank;

/// Extracts the player's current Meso balance from full-window OS OCR text when the
/// Classic Inventory (`I`) window is open (looks for digits immediately following `"MESO"`).
pub fn extract_mesos_from_ocr_text(raw_ocr: &str) -> Option<u64> {
    let lower = raw_ocr.to_ascii_lowercase();
    let pos = lower.find("meso")?;
    let tail = &raw_ocr[pos + 4..];
    for tok in tail.split_whitespace().take(4) {
        let cleaned: String = tok.chars().filter(|c| c.is_ascii_digit()).collect();
        if !cleaned.is_empty() {
            if let Ok(val) = cleaned.parse::<u64>() {
                if val <= 2_147_483_647 {
                    return Some(val);
                }
            }
        }
    }
    None
}

/// Maximum plausible single-snapshot meso jump attributed to grinding loot.
/// Larger single jumps are excluded as NPC sales, storage withdrawals, or player trades.
const DEFAULT_MAX_LOOT_JUMP: i64 = 50_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MesoSnapshotEvent {
    Baseline { mesos: u64 },
    Looted { delta: u64, total_looted: u64 },
    ExcludedTransfer { signed_delta: i64, reason: String },
}

/// Snapshot-only Inventory Meso tracker.
/// Never requires keeping the inventory open continuously; ignores negative spend
/// and abnormal positive trade/NPC/storage spikes.
#[derive(Debug, Clone)]
pub struct MesoTracker {
    last_mesos: Option<u64>,
    last_hash: Option<u64>,
    total_looted: u64,
    excluded_transfers: u32,
    max_loot_jump: i64,
}

impl Default for MesoTracker {
    fn default() -> Self {
        Self::new(DEFAULT_MAX_LOOT_JUMP)
    }
}

impl MesoTracker {
    pub fn new(max_loot_jump: i64) -> Self {
        Self {
            last_mesos: None,
            last_hash: None,
            total_looted: 0,
            excluded_transfers: 0,
            max_loot_jump,
        }
    }

    pub fn total_looted(&self) -> u64 {
        self.total_looted
    }

    pub fn last_mesos(&self) -> Option<u64> {
        self.last_mesos
    }

    pub fn excluded_transfers(&self) -> u32 {
        self.excluded_transfers
    }

    pub fn reset(&mut self) {
        self.last_mesos = None;
        self.last_hash = None;
        self.total_looted = 0;
        self.excluded_transfers = 0;
    }

    /// Parse mesos directly from a cropped static Inventory meso box ROI (hash-gated).
    pub fn observe_roi(
        &mut self,
        roi: &LumaImage,
        bank: &GlyphBank,
        in_town_or_trade: bool,
    ) -> Option<MesoSnapshotEvent> {
        let h = roi.dhash_64();
        if let Some(prev_h) = self.last_hash {
            if hamming_distance(h, prev_h) == 0 {
                return None;
            }
        }
        let read = bank.read_line(roi);
        let digits: String = read.text.chars().filter(|c| c.is_ascii_digit()).collect();
        let mesos = digits.parse::<u64>().ok()?;
        self.last_hash = Some(h);
        Some(self.observe_value(mesos, in_town_or_trade))
    }

    /// Apply a parsed meso count snapshot.
    pub fn observe_value(&mut self, mesos: u64, in_town_or_trade: bool) -> MesoSnapshotEvent {
        let Some(prev) = self.last_mesos else {
            self.last_mesos = Some(mesos);
            return MesoSnapshotEvent::Baseline { mesos };
        };
        let signed_delta = mesos as i64 - prev as i64;
        self.last_mesos = Some(mesos);

        if in_town_or_trade {
            self.excluded_transfers += 1;
            return MesoSnapshotEvent::ExcludedTransfer {
                signed_delta,
                reason: "Town/NPC/Trade window active".to_string(),
            };
        }
        if signed_delta <= 0 {
            if signed_delta < 0 {
                self.excluded_transfers += 1;
            }
            return MesoSnapshotEvent::ExcludedTransfer {
                signed_delta,
                reason: "Mesos spent or unchanged".to_string(),
            };
        }
        if signed_delta > self.max_loot_jump {
            self.excluded_transfers += 1;
            return MesoSnapshotEvent::ExcludedTransfer {
                signed_delta,
                reason: format!(
                    "Jump {signed_delta} exceeds max loot spike ({})",
                    self.max_loot_jump
                ),
            };
        }
        let gain = signed_delta as u64;
        self.total_looted += gain;
        MesoSnapshotEvent::Looted {
            delta: gain,
            total_looted: self.total_looted,
        }
    }
}

/// Phase 4 foundation: Snapshot-Only ETC Tab Grid Diff (ZERO live map/chat OCR!).
/// Matches 32x32 ETC icons via 64-bit dHash against a local NPC sell-price catalog
/// and reads stack counts with the same deterministic digit glyph bank.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EtcItemEntry {
    pub item_id: u32,
    pub name: String,
    pub npc_sell_price: u64,
    pub icon_dhash: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EtcSnapshot {
    pub counts_by_item_id: HashMap<u32, u32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EtcDiffReport {
    pub gained_items: Vec<(String, u32, u64)>,
    pub total_npc_value: u64,
}

#[derive(Debug, Clone, Default)]
pub struct EtcCatalog {
    items: Vec<EtcItemEntry>,
    max_hamming: u32,
}

impl EtcCatalog {
    pub fn new(items: Vec<EtcItemEntry>, max_hamming: u32) -> Self {
        Self { items, max_hamming }
    }

    pub fn match_icon(&self, dhash: u64) -> Option<&EtcItemEntry> {
        self.items
            .iter()
            .map(|item| (item, hamming_distance(item.icon_dhash, dhash)))
            .filter(|&(_, dist)| dist <= self.max_hamming)
            .min_by_key(|&(_, dist)| dist)
            .map(|(item, _)| item)
    }

    /// Snapshot a fixed 4-column ETC inventory grid (only called when user opens ETC tab).
    pub fn snapshot_grid(
        &self,
        grid_img: &LumaImage,
        cols: u32,
        rows: u32,
        slot_w: u32,
        slot_h: u32,
        bank: &GlyphBank,
    ) -> EtcSnapshot {
        let mut counts = HashMap::new();
        for r in 0..rows {
            for c in 0..cols {
                let x = c * slot_w;
                let y = r * slot_h;
                if x + slot_w > grid_img.width || y + slot_h > grid_img.height {
                    continue;
                }
                let Ok(slot) = grid_img.crop(Rect::new(x, y, slot_w, slot_h)) else {
                    continue;
                };
                let icon_h = slot.dhash_64();
                let Some(item) = self.match_icon(icon_h) else {
                    continue;
                };
                // Stack count sits in bottom portion of slot
                let count_y = (slot_h * 55) / 100;
                let count_h = slot_h.saturating_sub(count_y);
                let qty = slot
                    .crop(Rect::new(0, count_y, slot_w, count_h))
                    .ok()
                    .and_then(|sub| {
                        let digits: String = bank
                            .read_line(&sub)
                            .text
                            .chars()
                            .filter(|ch| ch.is_ascii_digit())
                            .collect();
                        digits.parse::<u32>().ok()
                    })
                    .unwrap_or(1)
                    .max(1);
                *counts.entry(item.item_id).or_insert(0) += qty;
            }
        }
        EtcSnapshot {
            counts_by_item_id: counts,
        }
    }

    /// Diff start vs end ETC snapshots to compute net gained ETC NPC sell value.
    pub fn diff_value(&self, start: &EtcSnapshot, end: &EtcSnapshot) -> EtcDiffReport {
        let mut gained_items = Vec::new();
        let mut total_npc_value = 0u64;
        for (&item_id, &end_qty) in &end.counts_by_item_id {
            let start_qty = *start.counts_by_item_id.get(&item_id).unwrap_or(&0);
            if end_qty > start_qty {
                let delta = end_qty - start_qty;
                if let Some(entry) = self.items.iter().find(|i| i.item_id == item_id) {
                    let val = delta as u64 * entry.npc_sell_price;
                    total_npc_value += val;
                    gained_items.push((entry.name.clone(), delta, val));
                }
            }
        }
        gained_items.sort_by_key(|a| std::cmp::Reverse(a.2));
        EtcDiffReport {
            gained_items,
            total_npc_value,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarketWatchItem {
    pub id: String,
    pub item_name: String,
    /// `"buy_below"` (alert when price <= target) or `"sell_above"` (alert when price >= target).
    pub watch_kind: String,
    pub target_mesos: u64,
    #[serde(default)]
    pub market_url: String,
    #[serde(default)]
    pub last_seen_mesos: Option<u64>,
    #[serde(default)]
    pub triggered: bool,
    #[serde(default)]
    pub notes: String,
    pub updated_at_ms: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MarketScanReport {
    pub checked_count: usize,
    pub matched_items: Vec<String>,
    pub triggered_alerts: Vec<String>,
    pub message: String,
}

fn parse_meso_shorthand_token(raw_tok: &str) -> Option<u64> {
    let cleaned = raw_tok
        .trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != ',')
        .to_ascii_lowercase();
    if cleaned.is_empty() {
        return None;
    }
    if let Some(m_str) = cleaned.strip_suffix('m') {
        let v = m_str.replace(',', "").parse::<f64>().ok()?;
        if v > 0.0 && v <= 2_147.0 {
            return Some((v * 1_000_000.0).round() as u64);
        }
        return None;
    }
    if let Some(k_str) = cleaned.strip_suffix('k') {
        let v = k_str.replace(',', "").parse::<f64>().ok()?;
        if v > 0.0 && v <= 2_147_000.0 {
            return Some((v * 1_000.0).round() as u64);
        }
        return None;
    }
    if cleaned.chars().any(|c| !c.is_ascii_digit() && c != ',') {
        return None;
    }
    let digits: String = cleaned.chars().filter(|c| c.is_ascii_digit()).collect();
    let val = digits.parse::<u64>().ok()?;
    if (100..=2_147_483_647).contains(&val) {
        Some(val)
    } else {
        None
    }
}

/// Evaluates visible Free Market / Discord / Browser market listing OCR text against persistent
/// `MarketWatchItem` targets, updating `last_seen_mesos` and `triggered` when an item + meso price
/// appear near each other.
pub fn evaluate_market_watch_ocr(
    raw_ocr: &str,
    watches: &mut [MarketWatchItem],
    now_ms: u64,
) -> MarketScanReport {
    let lower_full = raw_ocr.to_ascii_lowercase();
    let mut matched_items = Vec::new();
    let mut triggered_alerts = Vec::new();

    for watch in watches.iter_mut() {
        let needle = watch.item_name.trim().to_ascii_lowercase();
        if needle.len() < 3 {
            continue;
        }
        let Some(pos) = lower_full.find(&needle) else {
            continue;
        };
        let window_end = (pos + needle.len() + 96).min(lower_full.len());
        let mut safe_end = window_end;
        while !raw_ocr.is_char_boundary(safe_end) && safe_end > pos {
            safe_end -= 1;
        }
        let mut safe_start = pos;
        while !raw_ocr.is_char_boundary(safe_start) && safe_start > 0 {
            safe_start -= 1;
        }
        let snippet = &raw_ocr[safe_start..safe_end];
        let mut found_price: Option<u64> = None;
        for tok in snippet.split_whitespace() {
            if let Some(price) = parse_meso_shorthand_token(tok) {
                found_price = Some(price);
                break;
            }
        }
        if let Some(price) = found_price {
            watch.last_seen_mesos = Some(price);
            watch.updated_at_ms = now_ms;
            matched_items.push(format!("{} ({} mesos)", watch.item_name, price));
            let hit = if watch.watch_kind == "sell_above" {
                price >= watch.target_mesos
            } else {
                price <= watch.target_mesos
            };
            watch.triggered = hit;
            if hit {
                triggered_alerts.push(format!("{} @ {} mesos", watch.item_name, price));
            }
        }
    }

    let message = if !triggered_alerts.is_empty() {
        format!("Alert triggered: {}", triggered_alerts.join(", "))
    } else if !matched_items.is_empty() {
        let n = matched_items.len();
        format!("Updated {n} watched price(s); none hit target yet.")
    } else {
        "No watched item names with prices found in current view.".to_string()
    };

    MarketScanReport {
        checked_count: watches.len(),
        matched_items,
        triggered_alerts,
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meso_tracker_counts_loot_and_filters_npc_or_trade_spikes() {
        let mut tracker = MesoTracker::default();
        assert_eq!(
            tracker.observe_value(1_500_000, false),
            MesoSnapshotEvent::Baseline { mesos: 1_500_000 }
        );
        // Normal farming pickup (+4,250 mesos)
        assert_eq!(
            tracker.observe_value(1_504_250, false),
            MesoSnapshotEvent::Looted {
                delta: 4_250,
                total_looted: 4_250
            }
        );
        // Sold Steel Pow for 390,000 mesos -> filtered out as transfer spike
        assert!(matches!(
            tracker.observe_value(1_894_250, false),
            MesoSnapshotEvent::ExcludedTransfer {
                signed_delta: 390_000,
                ..
            }
        ));
        // Bought potions (-30,000 mesos) -> filtered out
        assert!(matches!(
            tracker.observe_value(1_864_250, false),
            MesoSnapshotEvent::ExcludedTransfer {
                signed_delta: -30_000,
                ..
            }
        ));
        assert_eq!(tracker.total_looted(), 4_250);
    }

    #[test]
    fn etc_snapshot_diff_computes_npc_value_without_live_ocr() {
        let catalog = EtcCatalog::new(
            vec![EtcItemEntry {
                item_id: 4000901,
                name: "Echopus Tentacle".to_string(),
                npc_sell_price: 42,
                icon_dhash: 0x1234_5678_9abc_def0,
            }],
            6,
        );
        let mut start = EtcSnapshot::default();
        start.counts_by_item_id.insert(4000901, 15);
        let mut end = EtcSnapshot::default();
        end.counts_by_item_id.insert(4000901, 115);

        let diff = catalog.diff_value(&start, &end);
        assert_eq!(diff.total_npc_value, 4_200);
        assert_eq!(diff.gained_items.len(), 1);
    }

    #[test]
    fn market_watch_ocr_triggers_buy_below_and_sell_above_alerts() {
        let mut watches = vec![
            MarketWatchItem {
                id: "w1".to_string(),
                item_name: "Ilbi Throwing-Stars".to_string(),
                watch_kind: "buy_below".to_string(),
                target_mesos: 8_500_000,
                market_url: String::new(),
                last_seen_mesos: None,
                triggered: false,
                notes: "FM1".to_string(),
                updated_at_ms: 0,
            },
            MarketWatchItem {
                id: "w2".to_string(),
                item_name: "Pan Lid".to_string(),
                watch_kind: "sell_above".to_string(),
                target_mesos: 400_000,
                market_url: String::new(),
                last_seen_mesos: None,
                triggered: false,
                notes: String::new(),
                updated_at_ms: 0,
            },
        ];

        let ocr = "FM Ch1 Shop: Ilbi Throwing-Stars 8.2m | Pan Lid 350k";
        let rep = evaluate_market_watch_ocr(ocr, &mut watches, 9_000);
        assert_eq!(rep.matched_items.len(), 2);
        assert_eq!(rep.triggered_alerts.len(), 1);
        assert_eq!(watches[0].last_seen_mesos, Some(8_200_000));
        assert!(watches[0].triggered);
        assert_eq!(watches[1].last_seen_mesos, Some(350_000));
        assert!(!watches[1].triggered);
    }
}
