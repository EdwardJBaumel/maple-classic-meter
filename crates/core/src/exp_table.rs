use serde::{Deserialize, Serialize};

/// Exact MapleStory Classic World EXP table for Levels 1..=99 (cap Lv 100).
/// Verified against NiaMeowDB Classic World EXP Table (Nov 2026):
/// - Lv 1..=5:   (floor(lv^2 / 2) + 15) * lv
/// - Lv 6..=50:  q = floor(lv^2 / 3); (q + 19) * q
/// - Lv 51..=89: trunc(prev * 1.0548)
/// - Lv 90..=99: trunc(prev * 2.1)
pub const MAX_LEVEL: u8 = 100;

pub const EXP_TO_NEXT: [u64; 99] = [
    // Lv 1..=10
    15,
    34,
    57,
    92,
    135,
    372,
    560,
    840,
    1_242,
    1_716,
    // Lv 11..=20
    2_360,
    3_216,
    4_200,
    5_460,
    7_050,
    8_840,
    11_040,
    13_716,
    16_680,
    20_216,
    // Lv 21..=30
    24_402,
    28_980,
    34_320,
    40_512,
    47_216,
    54_900,
    63_666,
    73_080,
    83_720,
    95_700,
    // Lv 31..=40
    108_480,
    122_760,
    138_666,
    155_540,
    174_216,
    194_832,
    216_600,
    240_500,
    266_682,
    294_216,
    // Lv 41..=50
    324_240,
    356_916,
    391_160,
    428_280,
    468_450,
    510_420,
    555_680,
    604_416,
    655_200,
    709_716,
    // Lv 51..=60
    748_608,
    789_631,
    832_902,
    878_545,
    926_689,
    977_471,
    1_031_036,
    1_087_536,
    1_147_132,
    1_209_994,
    // Lv 61..=70
    1_276_301,
    1_346_242,
    1_420_016,
    1_497_832,
    1_579_913,
    1_666_492,
    1_757_815,
    1_854_143,
    1_955_750,
    2_062_925,
    // Lv 71..=80
    2_175_973,
    2_295_216,
    2_420_993,
    2_553_663,
    2_693_603,
    2_841_212,
    2_996_910,
    3_161_140,
    3_334_370,
    3_517_093,
    // Lv 81..=90
    3_709_829,
    3_913_127,
    4_127_566,
    4_353_756,
    4_592_341,
    4_844_001,
    5_109_452,
    5_389_449,
    5_684_790,
    11_938_059,
    // Lv 91..=99
    25_069_923,
    52_646_838,
    110_558_359,
    232_172_553,
    487_562_361,
    1_023_880_958,
    2_150_150_011,
    4_515_315_023,
    9_482_161_548,
];

/// Returns EXP required to level up from `level` to `level + 1`.
#[inline]
pub fn exp_to_next(level: u8) -> Option<u64> {
    if (1..MAX_LEVEL).contains(&level) {
        Some(EXP_TO_NEXT[(level - 1) as usize])
    } else {
        None
    }
}

/// Cumulative EXP required from Lv 1 (0 EXP) to reach `target_level`.
pub fn cumulative_exp(target_level: u8) -> Option<u64> {
    if !(1..=MAX_LEVEL).contains(&target_level) {
        return None;
    }
    Some(EXP_TO_NEXT[..(target_level - 1) as usize].iter().sum())
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ExpValidation {
    /// Both EXP and percentage agree with the level's EXP cap within tolerance.
    Valid { expected_pct: f64, error_pct: f64 },
    /// Only percentage was visible (e.g. Lv 57+ percentage-only bar); EXP computed from level.
    PercentageOnly { computed_exp: u64 },
    /// EXP exceeds level cap or disagrees with displayed percentage (OCR misread).
    Mismatch { expected_pct: f64, error_pct: f64 },
    /// Invalid level outside 1..=99.
    InvalidLevel,
}

/// Cross-validates a raw `(exp, exp_pct)` reading against the Classic EXP table.
/// MapleStory truncates or rounds displayed EXP% to 2 decimal places (`0.01%`),
/// so an error under `0.06%` safely accepts rounding while rejecting single-digit misreads.
pub fn validate_exp_reading(level: u8, exp: Option<u64>, pct: Option<f64>) -> ExpValidation {
    let Some(cap) = exp_to_next(level) else {
        return ExpValidation::InvalidLevel;
    };
    match (exp, pct) {
        (Some(raw_exp), Some(raw_pct)) => {
            if raw_exp > cap || !(0.0..=100.0).contains(&raw_pct) {
                let expected = (raw_exp as f64 / cap as f64) * 100.0;
                return ExpValidation::Mismatch {
                    expected_pct: expected,
                    error_pct: (expected - raw_pct).abs(),
                };
            }
            let expected = (raw_exp as f64 / cap as f64) * 100.0;
            let err = (expected - raw_pct).abs();
            // Allow small rounding tolerance (larger at very low levels where 1 EXP > 0.05%).
            let min_step_pct = (100.0 / cap as f64).max(0.05);
            let tolerance = (min_step_pct + 0.03).min(1.0);
            if err <= tolerance {
                ExpValidation::Valid {
                    expected_pct: expected,
                    error_pct: err,
                }
            } else {
                ExpValidation::Mismatch {
                    expected_pct: expected,
                    error_pct: err,
                }
            }
        }
        (None, Some(raw_pct)) if (0.0..=100.0).contains(&raw_pct) => {
            let computed = ((raw_pct / 100.0) * cap as f64).round() as u64;
            ExpValidation::PercentageOnly {
                computed_exp: computed.min(cap),
            }
        }
        (Some(raw_exp), None) if raw_exp <= cap => {
            let expected = (raw_exp as f64 / cap as f64) * 100.0;
            ExpValidation::Valid {
                expected_pct: expected,
                error_pct: 0.0,
            }
        }
        _ => ExpValidation::Mismatch {
            expected_pct: 0.0,
            error_pct: 100.0,
        },
    }
}

/// Infers candidate levels when only `exp` and `pct` are known (e.g., if LV badge is temporarily occluded).
pub fn infer_levels_from_exp_and_pct(exp: u64, pct: f64) -> Vec<u8> {
    if pct <= 0.01 || pct >= 100.0 {
        return Vec::new();
    }
    let mut matches = Vec::new();
    for lv in 1..MAX_LEVEL {
        if matches!(
            validate_exp_reading(lv, Some(exp), Some(pct)),
            ExpValidation::Valid { .. }
        ) {
            matches.push(lv);
        }
    }
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exp_table_matches_classic_world_formulas_exactly() {
        for lv in 1u8..=5 {
            let expected = (((lv as u64 * lv as u64) / 2) + 15) * lv as u64;
            assert_eq!(exp_to_next(lv), Some(expected), "lv {lv}");
        }
        for lv in 6u8..=50 {
            let q = (lv as u64 * lv as u64) / 3;
            let expected = (q + 19) * q;
            assert_eq!(exp_to_next(lv), Some(expected), "lv {lv}");
        }
        for lv in 51u8..=89 {
            let prev = exp_to_next(lv - 1).unwrap();
            let expected = ((prev as f64) * 1.0548).trunc() as u64;
            assert_eq!(exp_to_next(lv), Some(expected), "lv {lv}");
        }
        for lv in 90u8..=99 {
            let prev = exp_to_next(lv - 1).unwrap();
            let expected = ((prev as f64) * 2.1).trunc() as u64;
            assert_eq!(exp_to_next(lv), Some(expected), "lv {lv}");
        }
        assert_eq!(exp_to_next(49), Some(655_200));
        assert_eq!(exp_to_next(50), Some(709_716));
        assert_eq!(cumulative_exp(50), Some(6_851_591));
        assert_eq!(cumulative_exp(100), Some(18_194_778_397));
    }

    #[test]
    fn cross_validation_rejects_ocr_digit_misreads() {
        // Level 49 cap = 655,200; 245,120 / 655,200 = 37.4114%
        assert!(matches!(
            validate_exp_reading(49, Some(245_120), Some(37.41)),
            ExpValidation::Valid { .. }
        ));
        // Classic bug from upstream: reading 37.41 as 7.41 must be rejected!
        assert!(matches!(
            validate_exp_reading(49, Some(245_120), Some(7.41)),
            ExpValidation::Mismatch { .. }
        ));
        // Level inference works cleanly when LV badge is occluded
        let inferred = infer_levels_from_exp_and_pct(245_120, 37.41);
        assert_eq!(inferred, vec![49]);
    }
}
