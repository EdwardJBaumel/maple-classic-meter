use mcm_core::exp_table::exp_to_next;
use mcm_core::replay::format_commas;
use mcm_core::{
    render_status_fixture, FrameSource, GlyphBank, LumaImage, MapOcrProvider, RenderProfile,
};

/// Simulates a Lv 49 Night Walker grinding Forgotten Hollow (Echopus 107 EXP, Aqumander 98 EXP,
/// Duskmander 133 EXP) with Lucky Seven MP spend, Orange Potion drinks, Critical Recovery heals,
/// and Lemon MP restores. Used for headless CI, UI development, and live browser/Tauri demos.
pub struct ForgottenHollowSimulator {
    bank: GlyphBank,
    profile: RenderProfile,
    tick: u64,
    timestamp_ms: u64,
    level: u8,
    exp: u64,
    hp: u32,
    hp_max: u32,
    mp: u32,
    mp_max: u32,
    mesos: u64,
    map_name: String,
}

impl ForgottenHollowSimulator {
    pub fn new(profile: RenderProfile) -> Self {
        Self {
            bank: GlyphBank::classic_status_default(),
            profile,
            tick: 0,
            timestamp_ms: 0,
            level: 49,
            exp: 245_000,
            hp: 2_380,
            hp_max: 2_500,
            mp: 720,
            mp_max: 800,
            mesos: 1_592_500,
            map_name: "Forgotten Hollow".to_string(),
        }
    }

    pub fn current_mesos(&self) -> u64 {
        self.mesos
    }

    pub fn current_map(&self) -> &str {
        &self.map_name
    }

    /// Advance 1 second of realistic Forgotten Hollow grinding and return rendered status ROI.
    pub fn next_status_frame(&mut self) -> (LumaImage, u64) {
        self.tick += 1;
        self.timestamp_ms += 1_000;

        // Mob rotation: Echopus (107), Aqumander (98), Duskmander (133)
        let mob_exp = match self.tick % 5 {
            0 => 133,
            1 | 3 => 107,
            2 => 98,
            _ => 0,
        };
        if mob_exp > 0 {
            let cap = exp_to_next(self.level).unwrap_or(1);
            self.exp += mob_exp;
            if self.exp >= cap && self.level < 99 {
                self.exp -= cap;
                self.level += 1;
                self.hp_max += 24;
                self.mp_max += 14;
                self.hp = self.hp_max;
                self.mp = self.mp_max;
            }
            // Typical 1-2 Lucky Seven casts (-16 or -32 MP)
            let casts = if self.tick.is_multiple_of(4) { 1 } else { 2 };
            self.mp = self.mp.saturating_sub(casts * 16);
            // Periodic meso drop pickup
            self.mesos += 140 + (self.tick % 4) * 35;
        }

        // Occasional mob touch (-145 HP)
        if self.tick.is_multiple_of(7) {
            self.hp = self.hp.saturating_sub(145);
        }

        // Critical Recovery skill heal (+185 HP = 7.4% of 2,500 -> free!)
        if self.tick.is_multiple_of(19) && self.hp + 200 <= self.hp_max {
            self.hp += 185;
        } else if self.hp <= 1_950 {
            // Orange Potion (+250 HP -> 150 mesos, beats Critical Recovery band)
            self.hp = (self.hp + 250).min(self.hp_max);
        }

        // Lemon MP restore (+150 MP -> 150 mesos)
        if self.mp <= 450 {
            self.mp = (self.mp + 150).min(self.mp_max);
        }

        let cap = exp_to_next(self.level).unwrap_or(1);
        let pct = (self.exp as f64 / cap as f64) * 100.0;
        let text = format!(
            "{} [{}/{}] [{}/{}] {} [{pct:.2}%]",
            self.level,
            self.hp,
            self.hp_max,
            self.mp,
            self.mp_max,
            format_commas(self.exp)
        );
        let img = render_status_fixture(&self.bank, &text, self.profile);
        (img, self.timestamp_ms)
    }
}

impl FrameSource for ForgottenHollowSimulator {
    fn capture_status_row(&mut self) -> Option<(LumaImage, u64)> {
        Some(self.next_status_frame())
    }

    fn capture_inventory_mesos(&mut self) -> Option<LumaImage> {
        let text = format_commas(self.mesos);
        Some(render_status_fixture(&self.bank, &text, self.profile))
    }

    fn window_title(&self) -> Option<String> {
        Some("MapleStory Classic World [Simulator]".to_string())
    }
}

pub struct StaticMapOcr {
    pub title: String,
}

impl MapOcrProvider for StaticMapOcr {
    fn read_title(&mut self, _minimap_title_roi: &LumaImage) -> Option<String> {
        Some(self.title.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mcm_core::{AmmoProfile, ReadQuality, SessionConfig, SessionEngine, StatusRowParser};

    #[test]
    fn simulator_produces_valid_parseable_frames_and_economics_over_300_ticks() {
        let mut sim = ForgottenHollowSimulator::new(RenderProfile::Filtered2x);
        let parser = StatusRowParser::default();
        let mut cfg = SessionConfig::default();
        cfg.economics.ammo = AmmoProfile::lucky_seven_kumbi();
        let mut engine = SessionEngine::new(cfg);
        engine.set_map_name(sim.current_map());
        engine.observe_mesos(sim.current_mesos(), false);

        for i in 0..300 {
            let (img, ts) = sim.capture_status_row().expect("frame");
            let reading = parser.parse(&img, ts, Some(49));
            assert_eq!(
                reading.quality,
                ReadQuality::Valid,
                "tick {i} invalid: {}",
                reading.raw_text
            );
            engine.ingest(&reading);
            if i % 30 == 29 {
                let meso_roi = sim.capture_inventory_mesos().expect("meso roi");
                let line = parser.glyph_bank().read_line(&meso_roi);
                let digits: String = line.text.chars().filter(|c| c.is_ascii_digit()).collect();
                let parsed_mesos = digits.parse::<u64>().expect("valid mesos");
                assert_eq!(parsed_mesos, sim.current_mesos());
                engine.observe_mesos(parsed_mesos, false);
            }
        }

        let snap = engine.snapshot();
        assert!(snap.exp_gained > 20_000);
        assert!(snap.economics.hp_potions_used > 0);
        assert!(snap.economics.mp_potions_used > 0);
        assert!(snap.economics.skill_heals_detected > 0);
        assert!(snap.economics.estimated_casts > 100);
        assert_eq!(snap.inspector.rejected_frames, 0);
    }

    #[test]
    fn static_map_ocr_returns_configured_title() {
        let mut ocr = StaticMapOcr {
            title: "Forgotten Hollow".to_string(),
        };
        let dummy = LumaImage::filled(32, 12, 0);
        assert_eq!(ocr.read_title(&dummy).as_deref(), Some("Forgotten Hollow"));
    }
}
