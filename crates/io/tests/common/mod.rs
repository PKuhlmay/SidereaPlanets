//! Shared helpers of the regression tests: where `re-local/` is, the pipeline that produces the stored reference
//! results, and the comparison of 16-bit images. The generator (`reference_gen.rs`) and the tests use the same functions,
//! so a stored reference and the run that is checked against it can only differ by a change of the algorithms.

#![allow(dead_code)] // each test file uses a different part

use planets_core::{
    Image,
    align::{
        AlignParams, Control, LimitMode, PointParams, Reference, align_sequence, apply_threshold,
        default_threshold, find_alignpoints, limit_frames, rank_by_quality,
    },
    stack::{StackParams, stack_sequence},
    wavelet::WaveletSettings,
};
use planets_io::recording::Recording;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// The first existing `re-local/` folder; the repository's own path if there is none (callers then skip).
///
/// Candidates: `$PLANETS_RE_LOCAL`, the repository itself, or - in a worktree below `.claude/worktrees/<name>/` - the
/// main checkout, five levels above `crates/io`.
pub fn re_local() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let candidates = [
        std::env::var_os("PLANETS_RE_LOCAL").map(PathBuf::from),
        Some(manifest.join("../../re-local")),
        Some(manifest.join("../../../../../re-local")),
    ];
    let found = candidates.into_iter().flatten().find(|p| p.is_dir());
    found.unwrap_or_else(|| manifest.join("../../re-local"))
}

/// The Jupiter test recording (reference case R1), if it is there.
pub fn jupiter_video() -> Option<PathBuf> {
    Some(re_local().join("testdata/astropix/JUPITER.AVI")).filter(|p| p.exists())
}

/// Where the stored reference results live. They are produced by this program (`scripts/gen-reference.sh`).
pub fn reference_dir() -> PathBuf {
    re_local().join("reference-own")
}

/// The stored reference folder, if it has been generated.
pub fn existing_reference_dir() -> Option<PathBuf> {
    Some(reference_dir()).filter(|p| p.join("jupiter-stack.tif").exists())
}

/// Smallest PSNR (16-bit peak) a run may have against its stored reference. See `docs/stacking.md`.
///
/// Both sides come from the same code, so a run on the same machine matches bit for bit (infinite dB). What can differ
/// between platforms is float rounding (fused multiply-add, library maths, summation order), which moves single samples
/// by a few units of 65535, i.e. well above 90 dB. A change of the algorithms that is visible at all costs far more:
/// one grey level of 255 over the whole image is 48 dB, a quarter of a grey level 60 dB. 60 dB sits between the two.
pub const MIN_PSNR_DB: f64 = 60.0;

/// Stack of the recording as the app does it with the defaults: Set Alignpoints on frame 1, Align, all frames
/// (Limit keeps all ten of R1), Stack with local correction.
pub fn jupiter_stack(rec: &mut Recording) -> Image {
    let count = rec.info().frame_count;
    let first = rec.read_frame(0).unwrap();
    let candidates = find_alignpoints(&first, &PointParams::default());
    let points = apply_threshold(&candidates, default_threshold(candidates.len()));
    let reference = Reference::new(&first, points, &AlignParams::default());
    let frames: Vec<u32> = (0..count).collect();
    stack_sequence(
        &reference,
        &first,
        &StackParams::default(),
        &frames,
        |i| rec.read_frame(i),
        |_| Control::Continue,
    )
    .unwrap()
    .image
}

/// What the alignment of the recording is reduced to for the stored reference: counts and the quality order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlignSummary {
    /// Alignpoint candidates found on frame 1 with the default values.
    pub candidates: usize,
    /// Alignpoints left after the default threshold.
    pub points: usize,
    /// Frame numbers (1-based), best quality first.
    pub order: Vec<usize>,
}

/// Aligns the recording with the defaults and reduces the result to the summary.
pub fn jupiter_align(rec: &mut Recording) -> AlignSummary {
    let count = rec.info().frame_count;
    let first = rec.read_frame(0).unwrap();
    let candidates = find_alignpoints(&first, &PointParams::default());
    let points = apply_threshold(&candidates, default_threshold(candidates.len()));
    let (n_candidates, n_points) = (candidates.len(), points.len());
    let reference = Reference::new(&first, points, &AlignParams::default());
    let results = align_sequence(
        &reference,
        count,
        |i| rec.read_frame(i),
        |_| Control::Continue,
    )
    .unwrap();
    let order = rank_by_quality(&results).iter().map(|i| i + 1).collect();
    AlignSummary {
        candidates: n_candidates,
        points: n_points,
        order,
    }
}

/// The wavelet settings of the stored case "Layer 1 = 10.0": everything default, the slider of layer 1 at 10.0.
pub fn layer_one_at_ten() -> WaveletSettings {
    let mut settings = WaveletSettings::default();
    settings.layers[0].gain = 10.0;
    settings
}

/// The wavelet settings of the stored case "Layers 2 to 6 raised": everything default (Gaussian filter, Linear scheme),
/// the sliders of layers 2 to 6 at 5.0, 10.0, 8.0, 6.0 and 4.0. With the Gaussian filter these layers start from the image
/// smoothed with the B3 spline (`docs/wavelets.md`) and layer 1 does not, so this case covers what the "Layer 1 = 10.0"
/// case cannot.
pub fn layers_two_to_six_raised() -> WaveletSettings {
    let mut settings = WaveletSettings::default();
    for (layer, gain) in settings.layers[1..]
        .iter_mut()
        .zip([5.0, 10.0, 8.0, 6.0, 4.0])
    {
        layer.gain = gain;
    }
    settings
}

/// Samples of an image as 16-bit values, the way *Save image* writes them.
pub fn to_u16(image: &Image) -> Vec<u16> {
    image
        .data
        .iter()
        .map(|v| (v.clamp(0.0, 1.0) * 65535.0).round() as u16)
        .collect()
}

/// A stored 16-bit RGB TIFF as an image (samples ÷ 65535) and as raw samples.
pub fn read_tiff(path: &std::path::Path) -> (Image, Vec<u16>) {
    let rgb = image::open(path).unwrap().into_rgb16();
    let samples = rgb.as_raw().clone();
    let image = Image {
        width: rgb.width(),
        height: rgb.height(),
        channels: 3,
        data: samples.iter().map(|&v| f32::from(v) / 65535.0).collect(),
    };
    (image, samples)
}

/// PSNR in dB between two 16-bit sample buffers (peak 65535); infinite if they are equal.
pub fn psnr_u16(a: &[u16], b: &[u16]) -> f64 {
    assert_eq!(a.len(), b.len(), "the images differ in size");
    let mse = a
        .iter()
        .zip(b)
        .map(|(&a, &b)| (f64::from(a) - f64::from(b)).powi(2))
        .sum::<f64>()
        / a.len() as f64;
    10.0 * (65535.0f64.powi(2) / mse).log10()
}

// ---------------------------------------------------------------------------------------------------------------------
// The degraded Jupiter case (PLANETS-23, `docs/quality-measure.md`): one frame of the recording, blurred by a known
// amount and with the same sensor noise on every frame, so that the true order of sharpness is known.

/// Frames of the degraded case.
pub const DEGRADED_FRAMES: usize = 40;
/// Standard deviation of the noise added to every frame, on the 0..1 scale of the samples.
pub const DEGRADED_NOISE: f32 = 0.04;

/// A small deterministic generator (the test results must not depend on a library's version).
pub struct Lcg(pub u64);

impl Lcg {
    /// Uniform in `0.0..1.0`.
    pub fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / (1u64 << 53) as f64
    }

    /// Standard normal (Box-Muller).
    pub fn normal(&mut self) -> f32 {
        let (u, v) = (self.next().max(1e-12), self.next());
        ((-2.0 * u.ln()).sqrt() * (2.0 * std::f64::consts::PI * v).cos()) as f32
    }
}

/// Separable Gaussian blur of one plane, edge pixels repeated.
pub fn gauss(src: &[f32], w: usize, h: usize, sigma: f32) -> Vec<f32> {
    let radius = (3.0 * sigma).ceil() as isize;
    let kernel: Vec<f32> = (-radius..=radius)
        .map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp())
        .collect();
    let norm: f32 = kernel.iter().sum();
    let at = |v: isize, len: usize| v.clamp(0, len as isize - 1) as usize;
    let mut tmp = vec![0.0f32; src.len()];
    for y in 0..h {
        for x in 0..w {
            let sum: f32 = kernel
                .iter()
                .enumerate()
                .map(|(k, kv)| kv * src[y * w + at(x as isize + k as isize - radius, w)])
                .sum();
            tmp[y * w + x] = sum / norm;
        }
    }
    let mut out = vec![0.0f32; src.len()];
    for y in 0..h {
        for x in 0..w {
            let sum: f32 = kernel
                .iter()
                .enumerate()
                .map(|(k, kv)| kv * tmp[at(y as isize + k as isize - radius, h) * w + x])
                .sum();
            out[y * w + x] = sum / norm;
        }
    }
    out
}

/// `base` blurred by `blur` (sigma in pixels), moved by whole pixels and with Gaussian noise of `noise` added.
pub fn degrade(base: &Image, blur: f32, noise: f32, shift: (isize, isize), rng: &mut Lcg) -> Image {
    let (w, h) = (base.width as usize, base.height as usize);
    let ch = usize::from(base.channels);
    let mut out = base.clone();
    for c in 0..ch {
        let plane: Vec<f32> = base.data.iter().skip(c).step_by(ch).copied().collect();
        let plane = if blur > 0.0 {
            gauss(&plane, w, h, blur)
        } else {
            plane
        };
        for y in 0..h {
            for x in 0..w {
                let sx = (x as isize - shift.0).clamp(0, w as isize - 1) as usize;
                let sy = (y as isize - shift.1).clamp(0, h as isize - 1) as usize;
                out.data[(y * w + x) * ch + c] = plane[sy * w + sx] + noise * rng.normal();
            }
        }
    }
    out
}

/// The region of the first frame that holds the planet.
pub fn crop_to(image: &Image, x0: usize, y0: usize, width: usize, height: usize) -> Image {
    let (w, ch) = (image.width as usize, usize::from(image.channels));
    let mut out = Image::new(width as u32, height as u32, image.channels);
    for y in 0..height {
        let src = ((y0 + y) * w + x0) * ch;
        out.data[y * width * ch..(y + 1) * width * ch]
            .copy_from_slice(&image.data[src..src + width * ch]);
    }
    out
}

/// The degraded frames (blur sigma uniform in 0..2 pixels, shift up to 2 pixels) with their blur, from the planet region of
/// frame 1 of the recording.
pub fn degraded_frames(rec: &mut Recording) -> (Image, Vec<Image>, Vec<f32>) {
    let base = crop_to(&rec.read_frame(0).unwrap(), 310, 60, 488, 446);
    let mut rng = Lcg(42);
    let (mut frames, mut blurs) = (Vec::new(), Vec::new());
    for _ in 0..DEGRADED_FRAMES {
        let blur = (rng.next() * 2.0) as f32;
        let shift = (
            (rng.next() * 5.0) as isize - 2,
            (rng.next() * 5.0) as isize - 2,
        );
        frames.push(degrade(&base, blur, DEGRADED_NOISE, shift, &mut rng));
        blurs.push(blur);
    }
    (base, frames, blurs)
}

/// What the degraded case is reduced to for the stored reference.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DegradedSummary {
    /// Frame numbers (1-based), best quality first.
    pub order: Vec<usize>,
}

/// A run of the degraded case.
pub struct DegradedRun {
    /// The blur sigma that was applied to every frame: the truth the quality has to follow (smaller is sharper).
    pub blur: Vec<f32>,
    /// The quality of every frame as Align rates it.
    pub quality: Vec<f32>,
    /// The stack of the best 30 % of the frames.
    pub stack: Image,
    pub summary: DegradedSummary,
}

/// The degraded case through the pipeline: alignpoints on the undegraded region, Align, the best 30 % of the frames
/// stacked.
pub fn degraded_case(rec: &mut Recording) -> DegradedRun {
    let (base, frames, blur) = degraded_frames(rec);
    let candidates = find_alignpoints(&base, &PointParams::default());
    let points = apply_threshold(&candidates, default_threshold(candidates.len()));
    let reference = Reference::new(&base, points, &AlignParams::default());
    let results = align_sequence(
        &reference,
        frames.len() as u32,
        |i| Ok::<_, std::convert::Infallible>(frames[i as usize].clone()),
        |_| Control::Continue,
    )
    .unwrap();
    let selection: Vec<u32> = limit_frames(&results, LimitMode::BestPercent(30.0))
        .iter()
        .map(|&i| i as u32)
        .collect();
    let stack = stack_sequence(
        &reference,
        &base,
        &StackParams::default(),
        &selection,
        |i| Ok::<_, std::convert::Infallible>(frames[i as usize].clone()),
        |_| Control::Continue,
    )
    .unwrap()
    .image;
    let order = rank_by_quality(&results).iter().map(|i| i + 1).collect();
    DegradedRun {
        blur,
        quality: results.iter().map(|r| r.quality).collect(),
        stack,
        summary: DegradedSummary { order },
    }
}

/// Spearman rank correlation of two series (larger is better in both; no ties expected).
pub fn rank_correlation(a: &[f32], b: &[f32]) -> f64 {
    let ranks = |v: &[f32]| {
        let mut idx: Vec<usize> = (0..v.len()).collect();
        idx.sort_by(|&i, &j| v[i].total_cmp(&v[j]));
        let mut r = vec![0.0f64; v.len()];
        for (rank, &i) in idx.iter().enumerate() {
            r[i] = rank as f64;
        }
        r
    };
    let (ra, rb) = (ranks(a), ranks(b));
    let n = a.len() as f64;
    let d2: f64 = ra.iter().zip(&rb).map(|(x, y)| (x - y).powi(2)).sum();
    1.0 - 6.0 * d2 / (n * (n * n - 1.0))
}
