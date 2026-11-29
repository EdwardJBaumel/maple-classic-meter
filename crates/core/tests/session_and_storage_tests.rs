use mcm_core::exp_table::exp_to_next;
use mcm_core::replay::format_commas;
use mcm_core::{
    match_classic_map, AmmoProfile, EtcCatalog, EtcItemEntry, GlyphBank, LumaImage, MapChangeGate,
    MesoSnapshotEvent, MesoTracker, RunState, SessionConfig, SessionEngine, SessionStore,
    StatusRowParser,
};

fn make_reading(parser: &StatusRowParser, line: &str, ts: u64) -> mcm_core::StatusReading {
    let img = parser.glyph_bank().render_line(line, 12, 246, 6, 4, 1);
    parser.parse(&img, ts, None)
}

#[test]
fn multi_level_up_and_no_reset_map_switching_preserve_exact_exp() {
    let parser = StatusRowParser::default();
    let mut cfg = SessionConfig {
        no_reset_on_map_change: true,
        ..SessionConfig::default()
    };
    cfg.economics.ammo = AmmoProfile::lucky_seven_kumbi();
    let mut engine = SessionEngine::new(cfg);
    engine.set_map_name("Forgotten Hollow");

    // Lv 48 cap = 604,416; start at 604,000 (99.93%)
    let lv48_cap = exp_to_next(48).unwrap();
    let lv49_cap = exp_to_next(49).unwrap();

    engine.ingest(&make_reading(
        &parser,
        &format!(
            "48 [2300/2480] [700/790] 604,000 [{:.2}%]",
            (604_000.0 / lv48_cap as f64) * 100.0
        ),
        0,
    ));
    // Level up to 49 with 500 EXP -> gained (604,416 - 604,000) + 500 = 916
    engine.ingest(&make_reading(
        &parser,
        &format!(
            "49 [2500/2500] [800/800] 500 [{:.2}%]",
            (500.0 / lv49_cap as f64) * 100.0
        ),
        3_000,
    ));

    // Switch map with no_reset_on_map_change = true -> keeps session intact and joins map names
    let finished = engine.set_map_name("Lorang and Clang");
    assert!(finished.is_none());
    assert_eq!(
        engine.snapshot().map_name,
        "Forgotten Hollow / Lorang and Clang"
    );

    // Continue gaining EXP to 655,000 then level up to 50 with 200 EXP
    engine.ingest(&make_reading(
        &parser,
        &format!(
            "49 [2400/2500] [768/800] 655,000 [{:.2}%]",
            (655_000.0 / lv49_cap as f64) * 100.0
        ),
        6_000,
    ));
    engine.ingest(&make_reading(
        &parser,
        "50 [2520/2520] [812/812] 200 [0.03%]",
        9_000,
    ));

    // Total gained = (604,416 - 604,000) + 655,200 + 200 = 655,816
    let snap = engine.snapshot();
    assert_eq!(snap.level, 50);
    assert_eq!(snap.exp_gained, 655_816);
}

#[test]
fn map_change_with_reset_enabled_emits_completed_run_and_clears_state() {
    let parser = StatusRowParser::default();
    let mut engine = SessionEngine::new(SessionConfig::default());
    engine.set_map_name("Forgotten Hollow");

    engine.ingest(&make_reading(
        &parser,
        "49 [2400/2500] [700/800] 100,000 [15.26%]",
        0,
    ));
    engine.ingest(&make_reading(
        &parser,
        "49 [2400/2500] [668/800] 101,000 [15.42%]",
        4_000,
    ));

    let completed = engine
        .set_map_name("Sleepy Dungeon V")
        .expect("map transition emits finished run");
    assert_eq!(completed.map_name, "Forgotten Hollow");
    assert_eq!(completed.exp_gained, 1_000);
    assert_eq!(completed.active_secs, 4);

    let next_snap = engine.snapshot();
    assert_eq!(next_snap.map_name, "Sleepy Dungeon V");
    assert_eq!(next_snap.exp_gained, 0);
    assert_eq!(next_snap.active_secs, 0);
}

#[test]
fn auto_pause_excludes_idle_time_and_resumes_cleanly_on_exp_gain() {
    let parser = StatusRowParser::default();
    let mut engine = SessionEngine::new(SessionConfig::default());
    engine.set_map_name("Forgotten Hollow");

    engine.ingest(&make_reading(
        &parser,
        "49 [2400/2500] [700/800] 100,000 [15.26%]",
        0,
    ));
    engine.ingest(&make_reading(
        &parser,
        "49 [2400/2500] [684/800] 100,107 [15.28%]",
        2_000,
    ));
    assert_eq!(engine.snapshot().state, RunState::Running);

    // 20 seconds idle -> auto-paused
    engine.ingest(&make_reading(
        &parser,
        "49 [2400/2500] [684/800] 100,107 [15.28%]",
        22_000,
    ));
    assert_eq!(engine.snapshot().state, RunState::AutoPaused);
    let paused_secs = engine.snapshot().active_secs;

    // Still idle 10 seconds later -> active_secs must NOT advance
    engine.ingest(&make_reading(
        &parser,
        "49 [2400/2500] [684/800] 100,107 [15.28%]",
        32_000,
    ));
    assert_eq!(engine.snapshot().active_secs, paused_secs);

    // Next kill resumes immediately
    engine.ingest(&make_reading(
        &parser,
        "49 [2400/2500] [668/800] 100,214 [15.30%]",
        34_000,
    ));
    assert_eq!(engine.snapshot().state, RunState::Running);
    assert_eq!(engine.snapshot().exp_gained, 214);
}

#[test]
fn meso_tracker_roi_deduplicates_identical_frames_and_reads_digits() {
    let bank = GlyphBank::classic_status_default();
    let mut tracker = MesoTracker::default();

    let roi1 = bank.render_line(&format_commas(1_250_000), 15, 245, 5, 4, 1);
    let ev1 = tracker.observe_roi(&roi1, &bank, false);
    assert_eq!(ev1, Some(MesoSnapshotEvent::Baseline { mesos: 1_250_000 }));

    // Identical frame is skipped by dHash gate
    assert_eq!(tracker.observe_roi(&roi1, &bank, false), None);

    // Updated mesos (+3,450)
    let roi2 = bank.render_line(&format_commas(1_253_450), 15, 245, 5, 4, 1);
    let ev2 = tracker.observe_roi(&roi2, &bank, false);
    assert_eq!(
        ev2,
        Some(MesoSnapshotEvent::Looted {
            delta: 3_450,
            total_looted: 3_450
        })
    );
}

#[test]
fn etc_grid_snapshot_reads_icons_and_stack_counts_end_to_end() {
    let bank = GlyphBank::classic_status_default();
    let slot_w = 36u32;
    let slot_h = 36u32;

    // Helper that draws a distinct top-half icon pattern + bottom-half stack count into a slot
    let build_slot = |pattern_left: bool, qty_str: &str| -> LumaImage {
        let mut slot = LumaImage::filled(slot_w, slot_h, 16);
        let x_range = if pattern_left { 4..18 } else { 18..32 };
        for y in 4..16 {
            for x in x_range.clone() {
                slot.set(x, y, 220);
            }
        }
        let qty_img = bank.render_line(qty_str, 16, 250, 2, 2, 1);
        for y in 0..qty_img.height.min(14) {
            for x in 0..qty_img.width.min(slot_w) {
                slot.set(x, 22 + y, qty_img.get(x, y));
            }
        }
        slot
    };

    // Build catalog hashes from reference slots
    let ref_a = build_slot(true, "10");
    let ref_b = build_slot(false, "10");
    let catalog = EtcCatalog::new(
        vec![
            EtcItemEntry {
                item_id: 4000901,
                name: "Echopus Tentacle".to_string(),
                npc_sell_price: 42,
                icon_dhash: ref_a.dhash_64(),
            },
            EtcItemEntry {
                item_id: 4000902,
                name: "Aqumander Scale".to_string(),
                npc_sell_price: 38,
                icon_dhash: ref_b.dhash_64(),
            },
        ],
        12,
    );

    let compose_grid = |slots: &[LumaImage]| -> LumaImage {
        let mut grid = LumaImage::filled(slot_w * 2, slot_h, 16);
        for (idx, s) in slots.iter().enumerate() {
            let x_off = (idx as u32) * slot_w;
            for y in 0..slot_h {
                for x in 0..slot_w {
                    grid.set(x_off + x, y, s.get(x, y));
                }
            }
        }
        grid
    };

    let start_grid = compose_grid(&[build_slot(true, "15"), build_slot(false, "20")]);
    let end_grid = compose_grid(&[build_slot(true, "85"), build_slot(false, "50")]);

    let snap_start = catalog.snapshot_grid(&start_grid, 2, 1, slot_w, slot_h, &bank);
    let snap_end = catalog.snapshot_grid(&end_grid, 2, 1, slot_w, slot_h, &bank);
    let diff = catalog.diff_value(&snap_start, &snap_end);

    // Gained: 70 * 42 = 2,940 + 30 * 38 = 1,140 -> 4,080 mesos
    assert_eq!(diff.total_npc_value, 4_080);
    assert_eq!(diff.gained_items.len(), 2);
}

#[test]
fn map_matcher_and_sqlite_on_disk_persistence_roundtrip() {
    assert_eq!(
        match_classic_map("Ant Tunnel lV").unwrap().name,
        "Ant Tunnel IV"
    );
    assert_eq!(
        match_classic_map("Sleepy Dungeon V").unwrap().name,
        "Sleepy Dungeon V"
    );
    assert!(match_classic_map("xz").is_none());

    let mut gate = MapChangeGate::default();
    let img_a = LumaImage::filled(120, 16, 20);
    let mut img_b = LumaImage::filled(120, 16, 20);
    for x in 10..70 {
        for y in 3..13 {
            img_b.set(x, y, 230);
        }
    }
    assert!(gate.should_run_ocr(&img_a));
    assert!(!gate.should_run_ocr(&img_a));
    assert!(gate.should_run_ocr(&img_b));
    assert_eq!(gate.stats(), (2, 1));

    // On-disk SQLite persistence across reopen
    let db_path = std::env::temp_dir().join("mcm_storage_roundtrip.db");
    let _ = std::fs::remove_file(&db_path);
    {
        let store = SessionStore::open(&db_path).expect("open db");
        let mut eng = SessionEngine::new(SessionConfig::default());
        eng.set_map_name("Forgotten Hollow");
        let parser = StatusRowParser::default();
        eng.ingest(&make_reading(
            &parser,
            "49 [2400/2500] [700/800] 100,000 [15.26%]",
            0,
        ));
        eng.ingest(&make_reading(
            &parser,
            "49 [2400/2500] [684/800] 102,000 [15.57%]",
            10_000,
        ));
        let run = eng.finish_and_reset().expect("completed run");
        let id = store.insert_run(&run).expect("insert");
        store.rename_map(id, "Forgotten Hollow II").expect("rename");
    }
    {
        let reopened = SessionStore::open(&db_path).expect("reopen db");
        let runs = reopened.list_runs(10).expect("list");
        assert_eq!(runs.len(), 1);
        assert_eq!(runs[0].map_name, "Forgotten Hollow II");
        assert_eq!(runs[0].exp_gained, 2_000);
        let csv = reopened.export_csv().expect("csv");
        assert!(csv.contains("Forgotten Hollow II"));

        // Persist and reload character stat/skill snapshot
        let prof = mcm_core::CharacterProfile::default();
        reopened
            .save_character_profile(&prof, 5_000)
            .expect("save profile");
        let loaded_profs = reopened.list_character_profiles().expect("list profiles");
        assert_eq!(loaded_profs.len(), 1);
        assert_eq!(loaded_profs[0].luk_stat, 255);
        assert_eq!(loaded_profs[0].skill_level("Critical Throw"), 16);
    }
    let _ = std::fs::remove_file(&db_path);
}
