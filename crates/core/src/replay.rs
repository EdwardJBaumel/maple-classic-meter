use serde::{Deserialize, Serialize};

use crate::economics::AmmoProfile;
use crate::exp_table::exp_to_next;
use crate::frame::LumaImage;
use crate::glyph::GlyphBank;
use crate::session::{SessionConfig, SessionEngine};
use crate::status_row::{ReadQuality, StatusRowParser};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RenderProfile {
    Sharp1x,
    Sharp2x,
    Filtered2x,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplayCase {
    pub name: String,
    pub profile: RenderProfile,
    pub raw_line: String,
    pub expect_valid: bool,
    pub expected_level: Option<u8>,
    pub expected_hp: Option<u32>,
    pub expected_mp: Option<u32>,
    pub expected_exp: Option<u64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReplayReport {
    pub total_cases: usize,
    pub passed_cases: usize,
    pub accuracy_pct: f64,
    pub p50_us: u64,
    pub p95_us: u64,
    pub p99_us: u64,
    pub mean_us: f64,
    pub failures: Vec<String>,
    pub end_to_end_exp_gained: u64,
    pub end_to_end_potion_cost: u64,
    pub end_to_end_ammo_cost: u64,
    pub end_to_end_skill_heals: u32,
}

/// Renders a Classic status-row fixture under the chosen scale/filter profile.
pub fn render_status_fixture(bank: &GlyphBank, text: &str, profile: RenderProfile) -> LumaImage {
    let base = bank.render_line(text, 14, 244, 6, 4, 1);
    match profile {
        RenderProfile::Sharp1x => base,
        RenderProfile::Sharp2x => base.scale_nearest(2),
        RenderProfile::Filtered2x => base.scale_nearest(2).apply_bilinear_filter_blur(),
    }
}

/// Builds the default deterministic replay test suite covering:
/// - 1x sharp, 2x sharp, and 2x bilinear-filtered ("Default Ratio (Filter Applied)")
/// - Level-up transitions (Lv 49 -> Lv 50)
/// - High-level percentage-only bars (Lv 58+)
/// - Corrupted/occluded OCR frames that MUST be rejected via EXP-table cross-validation
pub fn default_replay_suite() -> Vec<ReplayCase> {
    let mut cases = Vec::new();
    let profiles = [
        ("1x_sharp", RenderProfile::Sharp1x),
        ("2x_sharp", RenderProfile::Sharp2x),
        ("2x_filtered", RenderProfile::Filtered2x),
    ];

    for (tag, profile) in profiles {
        let lv49_cap = exp_to_next(49).unwrap();
        let samples = [
            (49u8, 2200u32, 2500u32, 720u32, 800u32, 120_000u64),
            (49, 2450, 2500, 688, 800, 120_214),
            (49, 2380, 2500, 656, 800, 120_454),
            (49, 2100, 2500, 774, 800, 120_780),
            (49, 2500, 2500, 610, 800, 655_100),
        ];
        for (idx, (lv, hp, hp_m, mp, mp_m, exp)) in samples.into_iter().enumerate() {
            let pct = (exp as f64 / lv49_cap as f64) * 100.0;
            let raw = format!(
                "{lv} [{hp}/{hp_m}] [{mp}/{mp_m}] {} [{pct:.2}%]",
                format_commas(exp)
            );
            cases.push(ReplayCase {
                name: format!("{tag}_lv49_frame_{idx}"),
                profile,
                raw_line: raw,
                expect_valid: true,
                expected_level: Some(lv),
                expected_hp: Some(hp),
                expected_mp: Some(mp),
                expected_exp: Some(exp),
            });
        }

        // Level 50 frame
        let lv50_cap = exp_to_next(50).unwrap();
        let exp50 = 15_420u64;
        let pct50 = (exp50 as f64 / lv50_cap as f64) * 100.0;
        cases.push(ReplayCase {
            name: format!("{tag}_lv50_post_levelup"),
            profile,
            raw_line: format!(
                "50 [2520/2520] [812/812] {} [{pct50:.2}%]",
                format_commas(exp50)
            ),
            expect_valid: true,
            expected_level: Some(50),
            expected_hp: Some(2520),
            expected_mp: Some(812),
            expected_exp: Some(exp50),
        });

        // High-level percentage-only bar (Lv 58, cap 1,087,536, 40.00% = 435,014)
        cases.push(ReplayCase {
            name: format!("{tag}_lv58_pct_only"),
            profile,
            raw_line: "58 [3120/3200] [940/1000] [40.00%]".to_string(),
            expect_valid: true,
            expected_level: Some(58),
            expected_hp: Some(3120),
            expected_mp: Some(940),
            expected_exp: Some(435_014),
        });

        // Mismatched EXP% frame (must be rejected cleanly!)
        cases.push(ReplayCase {
            name: format!("{tag}_reject_occluded_pct"),
            profile,
            raw_line: "49 [2200/2500] [680/800] 245,120 [7.41%]".to_string(),
            expect_valid: false,
            expected_level: None,
            expected_hp: None,
            expected_mp: None,
            expected_exp: None,
        });
    }

    cases
}

/// Runs the full deterministic replay & economics verification suite.
pub fn run_replay_suite() -> ReplayReport {
    let parser = StatusRowParser::default();
    let cases = default_replay_suite();
    let mut latencies_us = Vec::with_capacity(cases.len());
    let mut failures = Vec::new();
    let mut passed = 0usize;

    for (i, case) in cases.iter().enumerate() {
        let img = render_status_fixture(parser.glyph_bank(), &case.raw_line, case.profile);
        let reading = parser.parse(&img, (i as u64) * 1_000, None);
        latencies_us.push(reading.parse_us);

        let is_valid = reading.quality == ReadQuality::Valid;
        let ok = if case.expect_valid {
            is_valid
                && reading.level == case.expected_level
                && reading.hp == case.expected_hp
                && reading.mp == case.expected_mp
                && reading.exp == case.expected_exp
        } else {
            reading.quality == ReadQuality::Rejected
        };

        if ok {
            passed += 1;
        } else {
            failures.push(format!(
                "{}: expected valid={} ({:?}/{:?}/{:?}/{:?}), got {:?} raw='{}'",
                case.name,
                case.expect_valid,
                case.expected_level,
                case.expected_hp,
                case.expected_mp,
                case.expected_exp,
                reading.quality,
                reading.raw_text,
            ));
        }
    }

    // End-to-end Forgotten Hollow Night Walker economics sequence (2x filtered)
    let mut cfg = SessionConfig::default();
    cfg.economics.ammo = AmmoProfile::lucky_seven_kumbi();
    cfg.avg_mob_exp = Some(107.0);
    let mut session = SessionEngine::new(cfg);
    session.set_map_name("Forgotten Hollow");
    session.observe_mesos(1_592_500, false);

    let seq = [
        (0u64, "49 [2000/2500] [700/800] 245,000 [37.39%]"),
        // 2 Lucky Sevens (-32 MP = 600 mesos stars), killed Echopus (+107 EXP)
        (2_000, "49 [1880/2500] [668/800] 245,107 [37.41%]"),
        // Orange Potion (+250 HP inside 10% band -> 150 mesos, NOT free Critical Recovery)
        (4_000, "49 [2130/2500] [636/800] 245,240 [37.43%]"),
        // Genuine Critical Recovery (+185 HP = 7.4% -> 0 mesos) + Lemon (+150 MP = 150 mesos)
        (6_000, "49 [2315/2500] [786/800] 245,338 [37.44%]"),
    ];
    for (ts, line) in seq {
        let img = render_status_fixture(parser.glyph_bank(), line, RenderProfile::Filtered2x);
        let r = parser.parse(&img, ts, None);
        session.ingest(&r);
    }
    let snap = session.snapshot();

    latencies_us.sort_unstable();
    let p50_us = percentile(&latencies_us, 0.50);
    let p95_us = percentile(&latencies_us, 0.95);
    let p99_us = percentile(&latencies_us, 0.99);
    let mean_us = if latencies_us.is_empty() {
        0.0
    } else {
        latencies_us.iter().sum::<u64>() as f64 / latencies_us.len() as f64
    };

    ReplayReport {
        total_cases: cases.len(),
        passed_cases: passed,
        accuracy_pct: (passed as f64 / cases.len().max(1) as f64) * 100.0,
        p50_us,
        p95_us,
        p99_us,
        mean_us,
        failures,
        end_to_end_exp_gained: snap.exp_gained,
        end_to_end_potion_cost: snap.potion_cost,
        end_to_end_ammo_cost: snap.ammo_cost,
        end_to_end_skill_heals: snap.economics.skill_heals_detected,
    }
}

fn percentile(sorted: &[u64], p: f64) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
    sorted[idx.min(sorted.len() - 1)]
}

pub fn format_commas(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, &b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(b as char);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_deterministic_replay_suite_passes_100_percent() {
        let report = run_replay_suite();
        assert!(
            report.failures.is_empty(),
            "replay failures: {:?}",
            report.failures
        );
        assert_eq!(report.passed_cases, report.total_cases);
        assert_eq!(report.end_to_end_exp_gained, 338);
        assert_eq!(report.end_to_end_potion_cost, 300); // Orange Potion (150) + Lemon (150)
        assert_eq!(report.end_to_end_ammo_cost, 1_200); // 4 Lucky Seven casts (64 MP) * 300 mesos
        assert_eq!(report.end_to_end_skill_heals, 1);
    }
}
