use criterion::{black_box, criterion_group, criterion_main, Criterion};
use mcm_core::{
    render_status_fixture, AmmoProfile, RenderProfile, SessionConfig, SessionEngine,
    StatusRowParser,
};

fn bench_status_pipeline(c: &mut Criterion) {
    let parser = StatusRowParser::default();
    let line = "49 [2450/2500] [680/800] 245,120 [37.41%]";
    let img_1x = render_status_fixture(parser.glyph_bank(), line, RenderProfile::Sharp1x);
    let img_2x_filtered =
        render_status_fixture(parser.glyph_bank(), line, RenderProfile::Filtered2x);

    c.bench_function("status_row_parse_1x_sharp", |b| {
        b.iter(|| parser.parse(black_box(&img_1x), 1_000, None))
    });

    c.bench_function("status_row_parse_2x_bilinear_filtered", |b| {
        b.iter(|| parser.parse(black_box(&img_2x_filtered), 1_000, None))
    });

    let reading = parser.parse(&img_2x_filtered, 1_000, None);
    let mut cfg = SessionConfig::default();
    cfg.economics.ammo = AmmoProfile::lucky_seven_kumbi();
    let mut engine = SessionEngine::new(cfg);

    c.bench_function("session_ingest_tick", |b| {
        let mut ts = 1_000u64;
        b.iter(|| {
            ts += 1_000;
            let mut r = reading.clone();
            r.timestamp_ms = ts;
            black_box(engine.ingest(&r))
        })
    });
}

criterion_group!(benches, bench_status_pipeline);
criterion_main!(benches);
