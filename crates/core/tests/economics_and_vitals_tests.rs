use mcm_core::economics::{CLASSIC_HP_POTIONS, CLASSIC_MP_POTIONS};
use mcm_core::{AmmoProfile, EconomicsConfig, EconomicsEngine, VitalsEvent};

#[test]
fn matches_every_known_classic_hp_and_mp_potion_with_slack() {
    for spec in CLASSIC_HP_POTIONS {
        for slack_offset in [-3i32, 0, 3] {
            let delta = (spec.restore as i32 + slack_offset).max(1) as u32;
            let mut eng = EconomicsEngine::new(EconomicsConfig::default());
            let max_hp = (delta + 2000).max(5000);
            eng.observe_vitals(Some(1000), Some(max_hp), Some(500), Some(1000), true);
            let evs = eng.observe_vitals(
                Some(1000 + delta),
                Some(max_hp),
                Some(500),
                Some(1000),
                true,
            );
            assert!(
                matches!(
                    evs.as_slice(),
                    [VitalsEvent::HpPotion { cost_mesos, .. }] if *cost_mesos == spec.npc_price
                ),
                "expected HP potion {} (delta {delta}), got {:?}",
                spec.name,
                evs
            );
        }
    }

    for spec in CLASSIC_MP_POTIONS {
        for slack_offset in [-2i32, 0, 2] {
            let delta = (spec.restore as i32 + slack_offset).max(1) as u32;
            let mut eng = EconomicsEngine::new(EconomicsConfig::default());
            let max_mp = (delta + 1000).max(3000);
            eng.observe_vitals(Some(2000), Some(2500), Some(400), Some(max_mp), true);
            let evs = eng.observe_vitals(
                Some(2000),
                Some(2500),
                Some(400 + delta),
                Some(max_mp),
                true,
            );
            assert!(
                matches!(
                    evs.as_slice(),
                    [VitalsEvent::MpPotion { cost_mesos, .. }] if *cost_mesos == spec.npc_price
                ),
                "expected MP potion {} (delta {delta}), got {:?}",
                spec.name,
                evs
            );
        }
    }
}

#[test]
fn topped_off_hp_drink_never_misclassified_as_free_skill_heal() {
    let mut eng = EconomicsEngine::new(EconomicsConfig::default());
    // Player at 2310 / 2500 drinks an Orange Potion -> capped at 2500 (+190 HP = 7.6% of max)
    // Because HP topped off at max, it MUST NOT be treated as a free Critical Recovery heal.
    eng.observe_vitals(Some(2310), Some(2500), Some(700), Some(800), true);
    let evs = eng.observe_vitals(Some(2500), Some(2500), Some(700), Some(800), true);
    assert!(matches!(
        evs.as_slice(),
        [VitalsEvent::HpPotion {
            delta: 190,
            cost_mesos: 190,
            ..
        }]
    ));
    assert_eq!(eng.totals().skill_heals_detected, 0);
}

#[test]
fn passive_regen_and_paused_town_heals_accrue_zero_cost() {
    let mut eng = EconomicsEngine::new(EconomicsConfig::default());
    eng.observe_vitals(Some(1500), Some(2500), Some(500), Some(800), true);

    // Small natural HP/MP regen ticks -> ignored
    let ev1 = eng.observe_vitals(Some(1515), Some(2500), Some(512), Some(800), true);
    assert_eq!(eng.totals().total_consumable_cost(), 0);
    assert!(ev1
        .iter()
        .all(|e| matches!(e, VitalsEvent::PassiveRegen { .. })));

    // Paused in town: full heal to max HP/MP -> updates baseline with 0 cost
    let ev_paused = eng.observe_vitals(Some(2500), Some(2500), Some(800), Some(800), false);
    assert!(ev_paused.is_empty());
    assert_eq!(eng.totals().total_consumable_cost(), 0);

    // Unpause at full HP -> still 0 cost
    let ev_resume = eng.observe_vitals(Some(2500), Some(2500), Some(800), Some(800), true);
    assert!(ev_resume.is_empty());
    assert_eq!(eng.totals().total_consumable_cost(), 0);
}

#[test]
fn ammo_burn_handles_mp_remainder_carryover_mastery_refund_and_spike_clamp() {
    let cfg = EconomicsConfig {
        ammo: AmmoProfile {
            enabled: true,
            skill_name: "Lucky Seven".to_string(),
            mp_per_cast: 16,
            mesos_per_cast: 300.0,
            refund_rate: 0.20, // 20% star refund -> 240 mesos/cast
            max_casts_per_tick: 4,
        },
        ..EconomicsConfig::default()
    };
    let mut eng = EconomicsEngine::new(cfg);
    eng.observe_vitals(Some(2500), Some(2500), Some(800), Some(800), true);

    // Tick 1: -8 MP (partial cast, buffered in mp_remainder)
    let ev1 = eng.observe_vitals(Some(2500), Some(2500), Some(792), Some(800), true);
    assert!(ev1.is_empty());

    // Tick 2: -8 MP more -> completes 1 cast (16 MP total) -> 240 mesos
    let ev2 = eng.observe_vitals(Some(2500), Some(2500), Some(784), Some(800), true);
    assert!(matches!(
        ev2.as_slice(),
        [VitalsEvent::AmmoCast {
            casts: 1,
            cost_mesos: 240,
            ..
        }]
    ));

    // Tick 3: Huge -400 MP drop (e.g. MP drain debuff or glitch) -> clamped to max_casts_per_tick = 4
    let ev3 = eng.observe_vitals(Some(2500), Some(2500), Some(384), Some(800), true);
    assert!(matches!(
        ev3.as_slice(),
        [VitalsEvent::AmmoCast {
            casts: 4,
            cost_mesos: 960,
            ..
        }]
    ));
    assert_eq!(eng.totals().estimated_casts, 5);
    assert_eq!(eng.totals().ammo_cost, 1_200);
}

#[test]
fn flat_per_hp_and_per_mp_fallback_pricing_mode_works() {
    let cfg = EconomicsConfig {
        use_known_potion_prices: false,
        fallback_meso_per_hp: 1.0,
        fallback_meso_per_mp: 2.0,
        ..EconomicsConfig::default()
    };
    let mut eng = EconomicsEngine::new(cfg);
    eng.observe_vitals(Some(1800), Some(2500), Some(500), Some(800), true);

    // +250 HP at 1 meso/HP = 250; +150 MP at 2 mesos/MP = 300
    eng.observe_vitals(Some(2050), Some(2500), Some(650), Some(800), true);
    assert_eq!(eng.totals().hp_potion_cost, 250);
    assert_eq!(eng.totals().mp_potion_cost, 300);
}

#[test]
fn stat_based_critical_recovery_tracks_expected_hp_and_optional_credit() {
    let mut cfg = EconomicsConfig {
        ammo: AmmoProfile::lucky_seven_kumbi(),
        crit_recovery: mcm_core::CriticalRecoveryProfile::night_walker_lv49(),
        ..EconomicsConfig::default()
    };
    cfg.crit_recovery.use_expected_offset_credit = true;

    let mut eng = EconomicsEngine::new(cfg);
    eng.observe_vitals(Some(2000), Some(2500), Some(800), Some(800), true);

    // Drink 1 Orange Potion (150 mesos) and fire 2 Lucky Sevens (-32 MP -> 4 stars * 15% crit = 0.6 expected procs * 185 HP = 111 HP saved)
    eng.observe_vitals(Some(2250), Some(2500), Some(768), Some(800), true);

    assert!((eng.totals().expected_crit_recovery_procs - 0.6).abs() < 1e-6);
    assert!((eng.totals().expected_crit_recovery_hp - 111.0).abs() < 1e-6);
    assert_eq!(eng.totals().expected_crit_recovery_mesos_saved, 111);
    // Offset credit reduces 150m raw HP potion cost to 39m net HP cost
    assert_eq!(eng.totals().stat_offset_credit_applied, 111);
    assert_eq!(eng.totals().total_potion_cost(), 39);
}
