//! Regression test of the frame quality measure on the degraded Jupiter case (`docs/quality-measure.md`): the planet
//! region of frame 1 of the Jupiter test recording, blurred by a known amount (sigma 0 to 2 pixels) with the same sensor
//! noise on every frame. The true order of sharpness is therefore known, and the measure has to follow it. The recording
//! lives in `re-local/` and is not in the repository; without it the tests are skipped. The stored results
//! (`jupiter-degraded-stack.tif`, `jupiter-degraded-align.json`) come from `scripts/gen-reference.sh`.

use planets_io::recording::Recording;

mod common;

/// Smallest rank correlation with the true sharpness.
const MIN_RANK_CORRELATION: f64 = 0.93;

fn jupiter() -> Option<Recording> {
    common::jupiter_video().map(|path| Recording::open(&path).unwrap())
}

#[test]
fn degraded_jupiter_is_ranked_by_its_true_sharpness() {
    let Some(mut rec) = jupiter() else {
        eprintln!("JUPITER.AVI not found in re-local/, skipped");
        return;
    };
    let run = common::degraded_case(&mut rec);
    let sharpness: Vec<f32> = run.blur.iter().map(|b| -b).collect();
    let rho = common::rank_correlation(&run.quality, &sharpness);
    eprintln!("rank correlation of the quality with the true sharpness: {rho:.3}");
    assert!(rho > MIN_RANK_CORRELATION, "rank correlation {rho:.3}");
}

#[test]
fn degraded_jupiter_matches_the_stored_results() {
    let (Some(mut rec), Some(dir)) = (jupiter(), common::existing_reference_dir()) else {
        eprintln!("JUPITER.AVI or re-local/reference-own not found, skipped");
        return;
    };
    let (Ok(text), true) = (
        std::fs::read_to_string(dir.join("jupiter-degraded-align.json")),
        dir.join("jupiter-degraded-stack.tif").exists(),
    ) else {
        eprintln!("the degraded-case references are not generated yet, skipped");
        return;
    };
    let stored: common::DegradedSummary = serde_json::from_str(&text).unwrap();
    let (_, stored_stack) = common::read_tiff(&dir.join("jupiter-degraded-stack.tif"));
    let run = common::degraded_case(&mut rec);

    // Near-ties may swap on another platform, so a rank correlation, not equality.
    let rank_of = |order: &[usize]| {
        let mut r = vec![0.0f32; order.len()];
        for (rank, &frame) in order.iter().enumerate() {
            r[frame - 1] = -(rank as f32);
        }
        r
    };
    let rho = common::rank_correlation(&rank_of(&run.summary.order), &rank_of(&stored.order));
    assert!(
        rho > 0.95,
        "rank correlation with the stored order {rho:.3}"
    );

    let db = common::psnr_u16(&common::to_u16(&run.stack), &stored_stack);
    eprintln!("stack against the stored reference: {db:.2} dB");
    assert!(
        db >= common::MIN_PSNR_DB,
        "{db:.2} dB against the stored reference, the threshold is {} dB",
        common::MIN_PSNR_DB
    );
}
