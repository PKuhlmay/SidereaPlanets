//! How long the Rust side of a slider step takes in the session: `wavelet_preview` for the Processing Area and
//! `WaveletPreview::wire`, the packing the Tauri command does with the answer, on a frame of JUPITER.AVI after Do All,
//! in colour and without colour. The window adds transfer and drawing; `app/src/previewBench.ts` measures those
//! (`docs/wavelets.md`, Vorschau). Numbers only mean something in a release build:
//! `cargo test -p planets-session --release --test preview_timing -- --ignored --nocapture`

use planets_core::wavelet::{ColourMode, Region};
use planets_session::{Session, wavelet_default_settings};
use std::{path::PathBuf, time::Instant};

/// Largest median time for one slider step in the session, rendering and packing together (20 frames per second, as
/// in `crates/core/tests/wavelet_preview_timing.rs`).
const BUDGET_MS: f64 = 50.0;

fn jupiter() -> Option<PathBuf> {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let candidates = [
        std::env::var_os("PLANETS_RE_LOCAL").map(PathBuf::from),
        Some(manifest.join("../../re-local")),
        Some(manifest.join("../../../../../re-local")),
    ];
    let re_local = candidates.into_iter().flatten().find(|p| p.is_dir())?;
    let path = re_local.join("testdata/astropix/JUPITER.AVI");
    path.exists().then_some(path)
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    sorted[((sorted.len() - 1) as f64 * p).round() as usize]
}

#[test]
#[ignore = "timing, run in release"]
fn a_slider_step_in_the_session_fits_the_frame_budget() {
    let Some(path) = jupiter() else {
        eprintln!("JUPITER.AVI not found in re-local/, skipped");
        return;
    };
    let session = Session::new().unwrap();
    let info = session.open_recording(&[path]).unwrap();
    session.wavelet_set_source_frame(0).unwrap();
    let mut settings = wavelet_default_settings();
    settings.layers[1].gain = 2.0;
    session
        .wavelet_do_all(&settings, ColourMode::Colour, &planets_session::NoProgress)
        .unwrap();
    let area = Region::centered(512, info.width, info.height);

    for (name, mode) in [("colour", ColourMode::Colour), ("gray", ColourMode::Gray)] {
        let mut steps = Vec::new();
        let mut packs = Vec::new();
        let mut totals = Vec::new();
        for i in 0..200 {
            settings.layers[0].gain = 1.0 + (i % 40) as f32 * 0.25;
            let started = Instant::now();
            let preview = session
                .wavelet_preview(Some(&settings), area, mode)
                .unwrap();
            let rendered = started.elapsed().as_secs_f64() * 1000.0;
            let region = preview.region();
            // What the command does with the answer: header and pixels into one buffer.
            let packing = Instant::now();
            let wire = preview.wire();
            let packed = packing.elapsed().as_secs_f64() * 1000.0;
            let pixels = (region.width * region.height) as usize;
            let bytes = if mode == ColourMode::Gray { 1 } else { 4 };
            assert_eq!(wire.len(), 16 + pixels * bytes, "{name}: wire length");
            std::hint::black_box(wire);
            steps.push(rendered);
            packs.push(packed);
            totals.push(rendered + packed);
        }
        steps.sort_by(f64::total_cmp);
        packs.sort_by(f64::total_cmp);
        totals.sort_by(f64::total_cmp);
        let median = percentile(&totals, 0.5);
        eprintln!(
            "{}x{}, area 512, {name}: session step median {:.2} ms, p95 {:.2} ms; wire() median {:.2} ms; \
             step with wire() median {median:.2} ms, p95 {:.2} ms",
            info.width,
            info.height,
            percentile(&steps, 0.5),
            percentile(&steps, 0.95),
            percentile(&packs, 0.5),
            percentile(&totals, 0.95)
        );
        assert!(
            median <= BUDGET_MS,
            "{name}: {median:.2} ms per slider step with wire()"
        );
    }
}
