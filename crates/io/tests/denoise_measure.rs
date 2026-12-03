//! Measures how much of layer 1 stays on the planet after *Denoise* (PLANETS-37). Not a regression test: it prints numbers
//! for the two stacks of the ticket and is ignored by default:
//! `cargo test -p planets-io --release --test denoise_measure -- --ignored --nocapture`
//!
//! The stacks are `re-local/reference-own/jupiter-stack.tif` and the file named by `PLANETS_MEASURE_SATURN`
//! (a 32-bit float or 16-bit RGB TIFF); a missing file is skipped.

use planets_core::{
    Image,
    refine::denoise,
    wavelet::{ColourMode, WaveletSettings, do_all, process},
};
use std::path::{Path, PathBuf};

mod common;

fn read(path: &Path) -> Image {
    let rgb = image::open(path).unwrap().into_rgb32f();
    Image {
        width: rgb.width(),
        height: rgb.height(),
        channels: 3,
        data: rgb.as_raw().clone(),
    }
}

/// Pixels of the planet: well above the sky, and at least `border` pixels away from anything that is not.
fn planet_interior(image: &Image, border: usize) -> Vec<bool> {
    let (w, h) = (image.width as usize, image.height as usize);
    let brightness: Vec<f32> = image
        .data
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| (p[0] + p[1] + p[2]) / 3.0)
        .collect();
    let mut sorted = brightness.clone();
    sorted.sort_unstable_by(f32::total_cmp);
    let sky = sorted[sorted.len() / 2];
    let peak = sorted[(sorted.len() as f32 * 0.999) as usize];
    let level = sky + 0.1 * (peak - sky);
    let inside: Vec<bool> = brightness.iter().map(|&b| b > level).collect();
    // Erode with a (2 * border + 1) square, separably.
    let erode = |src: &[bool], horizontal: bool| -> Vec<bool> {
        let mut out = vec![false; w * h];
        for y in 0..h {
            for x in 0..w {
                out[y * w + x] = (0..=2 * border).all(|k| {
                    let (xx, yy) = if horizontal {
                        (x as isize + k as isize - border as isize, y as isize)
                    } else {
                        (x as isize, y as isize + k as isize - border as isize)
                    };
                    xx >= 0
                        && yy >= 0
                        && (xx as usize) < w
                        && (yy as usize) < h
                        && src[yy as usize * w + xx as usize]
                });
            }
        }
        out
    };
    erode(&erode(&inside, true), false)
}

/// Share of layer 1 that is left on the planet after Denoise `strength` (1.0 = nothing removed).
fn left_of_layer_one(stack: &Image, interior: &[bool], strength: f32) -> f64 {
    let mut off = WaveletSettings::default();
    off.layers[0].gain = 0.0;
    let without = process(stack, &off);
    let mut shrunk = WaveletSettings::default();
    shrunk.layers[0].denoise = strength;
    let with = process(stack, &shrunk);
    let (mut layer, mut kept) = (0.0f64, 0.0f64);
    for (i, &inside) in interior.iter().enumerate() {
        if !inside {
            continue;
        }
        for c in 0..3 {
            let k = i * 3 + c;
            layer += f64::from((stack.data[k] - without.data[k]).abs());
            kept += f64::from((with.data[k] - without.data[k]).abs());
        }
    }
    kept / layer
}

fn report(name: &str, path: &Path) {
    if !path.exists() {
        eprintln!("{name}: {} not found, skipped", path.display());
        return;
    }
    let stack = read(path);
    let interior = planet_interior(&stack, 8);
    let share = interior.iter().filter(|&&b| b).count() as f64 / interior.len() as f64;
    let values: Vec<String> = [0.25f32, 1.0, 3.0]
        .iter()
        .map(|&d| {
            format!(
                "{d}: {:.0} %",
                100.0 * left_of_layer_one(&stack, &interior, d)
            )
        })
        .collect();
    eprintln!(
        "{name}: planet interior {:.1} % of the image; layer 1 left on the planet at Denoise {}",
        100.0 * share,
        values.join(", ")
    );
}

#[test]
#[ignore = "measurement, prints numbers"]
fn layer_one_left_on_the_planet() {
    report(
        "Jupiter",
        &common::reference_dir().join("jupiter-stack.tif"),
    );
    let saturn = std::env::var_os("PLANETS_MEASURE_SATURN").map(PathBuf::from);
    if let Some(saturn) = saturn {
        report("Saturn 2022-09-22", &saturn);
    }
}

/// Luminance plane of an image.
fn luma(image: &Image) -> Vec<f32> {
    image
        .data
        .as_chunks::<3>()
        .0
        .iter()
        .map(|p| (p[0] + p[1] + p[2]) / 3.0)
        .collect()
}

/// Root mean square of `a - b` over the pixels inside the mask.
fn rms_of_difference(a: &[f32], b: &[f32], interior: &[bool]) -> f64 {
    let (mut sum, mut count) = (0.0f64, 0usize);
    for ((&x, &y), &inside) in a.iter().zip(b).zip(interior) {
        if inside {
            sum += f64::from(x - y).powi(2);
            count += 1;
        }
    }
    (sum / count as f64).sqrt()
}

/// Noise (the finest scale, sigma 0.8 against 2) and the contrast of cloud bands (sigma 3 against 15) on the planet after
/// the *Denoise* card at 0, 20, 40 and 80 %, with a typical sharpening: layer 1 = 6, layer 2 = 3, layer 3 = 2.
fn report_card(name: &str, path: &Path) {
    if !path.exists() {
        return;
    }
    let stack = read(path);
    let interior = planet_interior(&stack, 8);
    let (w, h) = (stack.width as usize, stack.height as usize);
    let mut settings = WaveletSettings::default();
    settings.layers[0].gain = 6.0;
    settings.layers[1].gain = 3.0;
    settings.layers[2].gain = 2.0;
    let sharpened = do_all(&stack, &settings, ColourMode::Colour);
    // The most even 24 x 24 square of the planet: the least change of the smoothed brightness (sigma 3) inside it.
    let smooth0 = common::gauss(&luma(&sharpened), w, h, 3.0);
    let mut even = (f64::MAX, 0usize, 0usize);
    for y in (0..h.saturating_sub(24)).step_by(4) {
        for x in (0..w.saturating_sub(24)).step_by(4) {
            let all_inside = (0..24).all(|dy| (0..24).all(|dx| interior[(y + dy) * w + x + dx]));
            if !all_inside {
                continue;
            }
            let values: Vec<f32> = (0..24)
                .flat_map(|dy| (0..24).map(move |dx| (dy, dx)))
                .map(|(dy, dx)| smooth0[(y + dy) * w + x + dx])
                .collect();
            let mean = values.iter().sum::<f32>() / 576.0;
            let var = values
                .iter()
                .map(|v| f64::from(v - mean).powi(2))
                .sum::<f64>()
                / 576.0;
            if var < even.0 {
                even = (var, x, y);
            }
        }
    }
    let patch: Vec<bool> = (0..w * h)
        .map(|i| {
            let (x, y) = (i % w, i / w);
            even.0 < f64::MAX
                && (even.1..even.1 + 24).contains(&x)
                && (even.2..even.2 + 24).contains(&y)
        })
        .collect();
    let mut first: Option<(f64, f64, f64)> = None;
    for percent in [0.0f32, 20.0, 40.0, 80.0] {
        let plane = luma(&denoise(&sharpened, percent / 100.0));
        let g = |sigma| common::gauss(&plane, w, h, sigma);
        let (fine, medium, coarse, wide) = (g(0.8), g(2.0), g(3.0), g(15.0));
        let noise = rms_of_difference(&fine, &medium, &interior);
        let bands = rms_of_difference(&coarse, &wide, &interior);
        let even_noise = rms_of_difference(&fine, &medium, &patch);
        let (n0, b0, e0) = *first.get_or_insert((noise, bands, even_noise));
        eprintln!(
            "{name}, Denoise {percent:>2} %: noise {:.0} %, noise in the most even square {:.0} %, band contrast {:.0} % (of the values at 0 %)",
            100.0 * noise / n0,
            100.0 * even_noise / e0,
            100.0 * bands / b0
        );
    }
}

#[test]
#[ignore = "measurement, prints numbers"]
fn denoise_card_noise_and_band_contrast() {
    report_card(
        "Jupiter",
        &common::reference_dir().join("jupiter-stack.tif"),
    );
    if let Some(saturn) = std::env::var_os("PLANETS_MEASURE_SATURN").map(PathBuf::from) {
        report_card("Saturn 2022-09-22", &saturn);
    }
}
