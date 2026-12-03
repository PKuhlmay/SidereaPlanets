//! Wavelet sharpening, the core of Siderea Planets (`docs/wavelets.md`, `docs/workflow.md` section 4).
//!
//! The image is split into six detail layers and a remainder. Layer `n` is the difference between the
//! image smoothed `n - 1` times and `n` times, so a layer holds the structures of one scale. Each layer
//! gets a gain (slider) and optional denoising, its *Sharpen* sets the width of its smoothing kernel,
//! and everything is added up again. With all gains at 1.0 the sum is the input image. With the
//! Gaussian filter the layers behind the first start from the image smoothed with a B3 spline, so the finest
//! pixel noise belongs to layer 1 alone (`docs/wavelets.md`, section "Smoothing").
//!
//! Two ways to get there:
//! - [`process`] for *Do All*: streams through the layers and only needs three buffers.
//! - [`Decomposition`] for the live preview: keeps the layers of the visible area, so moving a slider
//!   only recombines them (see [`preview::Previewer`]).

pub mod noise;
pub mod output;
pub mod preview;
pub mod scheme;
pub mod settings;

pub use noise::{NoiseLevels, Probe};
pub use output::{ColourMode, apply_output_curve, finish, output_curve, uses_luma, working_image};
pub use preview::{Preview, Previewer, Region, rgba_region};
pub use settings::{
    DEFAULT_SHARPEN, Filter, LAYERS, LayerSettings, Scheme, Structure, WaveletSettings,
};

use crate::{Image, align::Control};
use rayon::prelude::*;
pub(crate) use settings::SPLINE;

/// Pixels per parallel work item when walking over samples.
const CHUNK_PIXELS: usize = 4096;

/// Smooths `src` with a separable kernel whose taps are `spacing` pixels apart. Edges are replicated.
/// `tmp` is scratch space of the same size.
pub(crate) fn smooth(
    src: &[f32],
    out: &mut [f32],
    tmp: &mut [f32],
    (width, height, channels): (usize, usize, usize),
    taps: &[f32],
    spacing: usize,
) {
    let row_len = width * channels;
    let reach = (taps.len() / 2) as isize;
    let step = spacing as isize;

    // Horizontal pass: src -> tmp.
    tmp.par_chunks_mut(row_len)
        .zip(src.par_chunks(row_len))
        .for_each(|(dst, row)| {
            for x in 0..width {
                for c in 0..channels {
                    let mut acc = 0.0;
                    for (t, &w) in taps.iter().enumerate() {
                        let xx = (x as isize + (t as isize - reach) * step)
                            .clamp(0, width as isize - 1) as usize;
                        acc += w * row[xx * channels + c];
                    }
                    dst[x * channels + c] = acc;
                }
            }
        });

    // Vertical pass: tmp -> out, whole rows at a time.
    let tmp: &[f32] = tmp;
    out.par_chunks_mut(row_len)
        .enumerate()
        .for_each(|(y, dst)| {
            dst.fill(0.0);
            for (t, &w) in taps.iter().enumerate() {
                let yy = (y as isize + (t as isize - reach) * step).clamp(0, height as isize - 1)
                    as usize;
                let row = &tmp[yy * row_len..(yy + 1) * row_len];
                for (d, &s) in dst.iter_mut().zip(row) {
                    *d += w * s;
                }
            }
        });
}

/// Builds the first `count` layers of `image` and hands each to `visit` (index, samples). `sharpen` holds the
/// *Sharpen* of every layer, which sets the width of the kernel its layer is smoothed with.
fn for_each_layer(
    image: &Image,
    structure: &Structure,
    sharpen: &[f32; LAYERS],
    count: usize,
    mut visit: impl FnMut(usize, &[f32]),
) {
    for_each_layer_until(image, structure, sharpen, count, |k, layer| {
        visit(k, layer);
        Control::Continue
    });
}

/// Like [`for_each_layer`], but stops as soon as `visit` answers [`Control::Cancel`] and tells whether all layers
/// were built.
///
/// Layer `k` is `base - smoothed(base)`. The base of the first layer is the image. The base of the second is the image
/// itself smoothed once more with the B3 spline when the filter is Gaussian (its kernel is too narrow to take the
/// finest noise out of the next layers) and the smoothed image of the first layer otherwise; each further layer goes on
/// from the smoothed image of the one before.
fn for_each_layer_until(
    image: &Image,
    structure: &Structure,
    sharpen: &[f32; LAYERS],
    count: usize,
    mut visit: impl FnMut(usize, &[f32]) -> Control,
) -> bool {
    let dims = (
        image.width as usize,
        image.height as usize,
        usize::from(image.channels).max(1),
    );
    if count == 0 || dims.0 == 0 || dims.1 == 0 {
        return true;
    }
    let mut current = image.data.clone();
    let mut next = vec![0.0; current.len()];
    let mut scratch = vec![0.0; current.len()];
    for (k, &width) in sharpen.iter().enumerate().take(count) {
        smooth(
            &current,
            &mut next,
            &mut scratch,
            dims,
            &structure.taps(width),
            structure.spacing(k),
        );
        scratch
            .par_chunks_mut(CHUNK_PIXELS)
            .zip(
                current
                    .par_chunks(CHUNK_PIXELS)
                    .zip(next.par_chunks(CHUNK_PIXELS)),
            )
            .for_each(|(layer, (a, b))| {
                for ((l, &a), &b) in layer.iter_mut().zip(a).zip(b) {
                    *l = a - b;
                }
            });
        if visit(k, &scratch) == Control::Cancel {
            return false;
        }
        if k == 0 && count > 1 && structure.filter == Filter::Gaussian {
            smooth(&image.data, &mut current, &mut scratch, dims, &SPLINE, 1);
        } else {
            std::mem::swap(&mut current, &mut next);
        }
    }
    true
}

/// The noise level of the first `layers` layers of `image`, measured on its object ([`Probe`]). *Do All* measures the
/// same values layer by layer while it runs, so a preview that is given these levels agrees with it.
pub fn noise_levels(
    image: &Image,
    structure: &Structure,
    sharpen: &[f32; LAYERS],
    layers: usize,
) -> NoiseLevels {
    let channels = usize::from(image.channels).max(1);
    let probe = Probe::new(image);
    let mut sigma = Vec::with_capacity(layers);
    for_each_layer(image, structure, sharpen, layers, |_, layer| {
        sigma.push(probe.sigma(layer, channels));
    });
    NoiseLevels::new(sigma)
}

/// Adds the change one layer makes to `out`: `gain * denoised(layer) - layer`. Starting from the
/// unchanged image, adding this for every layer gives the result.
fn add_delta(
    out: &mut [f32],
    layer: &[f32],
    channels: usize,
    settings: &LayerSettings,
    noise: &[f32],
) {
    let gain = settings.gain;
    let thresholds: Vec<f32> = noise
        .iter()
        .map(|s| s * settings.denoise.max(0.0))
        .collect();
    out.par_chunks_mut(CHUNK_PIXELS * channels)
        .zip(layer.par_chunks(CHUNK_PIXELS * channels))
        .for_each(|(out, layer)| {
            for (o, l) in out
                .chunks_exact_mut(channels)
                .zip(layer.chunks_exact(channels))
            {
                for c in 0..channels {
                    let v = l[c];
                    let shrunk = (v.abs() - thresholds[c]).max(0.0).copysign(v);
                    o[c] += gain * shrunk - v;
                }
            }
        });
}

/// Applies the settings to the whole image (*Do All*). The result is not clamped to `0.0..=1.0`.
pub fn process(image: &Image, settings: &WaveletSettings) -> Image {
    process_until(image, settings, |_, _| Control::Continue)
        .expect("a checkpoint that never cancels always gets a result")
}

/// [`process`] that can be stopped; `checkpoint(done, total)` is called before the first layer and after each layer
/// (`done` of `total` finished). `None` if it answered [`Control::Cancel`].
fn process_until(
    image: &Image,
    settings: &WaveletSettings,
    mut checkpoint: impl FnMut(u32, u32) -> Control,
) -> Option<Image> {
    let settings = settings.clone().clamped();
    let mut result = image.clone();
    let channels = usize::from(image.channels).max(1);
    let total = settings.layers_needed();
    if checkpoint(0, total as u32) == Control::Cancel {
        return None;
    }
    // The noise is measured once on the object of the whole image, like the preview does.
    let probe = settings
        .layers
        .iter()
        .any(|l| !l.is_neutral() && l.denoise > 0.0)
        .then(|| Probe::new(image));
    let finished = for_each_layer_until(
        image,
        &settings.structure,
        &settings.sharpen(),
        total,
        |k, layer| {
            let layer_settings = &settings.layers[k];
            if !layer_settings.is_neutral() {
                let noise = match &probe {
                    Some(probe) if layer_settings.denoise > 0.0 => probe.sigma(layer, channels),
                    _ => vec![0.0; channels],
                };
                add_delta(&mut result.data, layer, channels, layer_settings, &noise);
            }
            checkpoint(k as u32 + 1, total as u32)
        },
    );
    finished.then_some(result)
}

/// *Do All*: sharpens the whole image the way the window shows it, with the output tone curve ([`output_curve`]) and the
/// colour treatment of `mode` ([`ColourMode`]). The result is clamped to `0.0..=1.0`. The live preview
/// gives the same pixels for its area ([`Previewer::render`]).
pub fn do_all(image: &Image, settings: &WaveletSettings, mode: ColourMode) -> Image {
    let working = working_image(image, mode);
    finish(image, process(&working, settings), mode)
}

/// [`do_all`] that can be stopped: `checkpoint(done, total)` is called before the first layer and after each layer
/// (`done` layers of `total` are finished) and answers whether to go on. `None` if it asked to stop. Only the
/// whole-image path pays for the calls, a handful per run; the live preview does not use it.
pub fn do_all_until(
    image: &Image,
    settings: &WaveletSettings,
    mode: ColourMode,
    checkpoint: impl FnMut(u32, u32) -> Control,
) -> Option<Image> {
    let working = working_image(image, mode);
    let worked = process_until(&working, settings, checkpoint)?;
    Some(finish(image, worked, mode))
}

/// The layers of an image, kept so that a change of gain or *Denoise* only recombines them.
pub struct Decomposition {
    structure: Structure,
    sharpen: [f32; LAYERS],
    base: Image,
    layers: Vec<Vec<f32>>,
}

impl Decomposition {
    /// Builds all [`LAYERS`] layers of `image` for the given structure and *Sharpen* values.
    pub fn new(image: &Image, structure: Structure, sharpen: [f32; LAYERS]) -> Self {
        let mut layers = Vec::with_capacity(LAYERS);
        for_each_layer(image, &structure, &sharpen, LAYERS, |_, layer| {
            layers.push(layer.to_vec());
        });
        Self {
            structure,
            sharpen,
            base: image.clone(),
            layers,
        }
    }

    /// The structure the layers were built for. Settings with another one need a new decomposition.
    pub fn structure(&self) -> &Structure {
        &self.structure
    }

    /// The *Sharpen* values the layers were built with. Other values need a new decomposition.
    pub fn sharpen(&self) -> &[f32; LAYERS] {
        &self.sharpen
    }

    /// Recombines the layers with the given gains. `noise` holds the levels *Denoise* works against (see
    /// [`noise_levels`]); a layer without one is not denoised. Equal to [`process`] on the image the layers came from
    /// when `noise` was measured on the whole of it.
    pub fn compose(&self, settings: &WaveletSettings, noise: &NoiseLevels) -> Image {
        let settings = settings.clone().clamped();
        let channels = usize::from(self.base.channels).max(1);
        let mut result = self.base.clone();
        for (k, layer) in self.layers.iter().enumerate() {
            let layer_settings = &settings.layers[k];
            if !layer_settings.is_neutral() {
                let none = vec![0.0; channels];
                let level = noise.of(k).unwrap_or(&none);
                add_delta(&mut result.data, layer, channels, layer_settings, level);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A deterministic test image with structure at several scales.
    fn test_image(width: u32, height: u32, channels: u8) -> Image {
        let mut img = Image::new(width, height, channels);
        let ch = usize::from(channels);
        for y in 0..height as usize {
            for x in 0..width as usize {
                for c in 0..ch {
                    let v = 0.5
                        + 0.2 * ((x as f32 * 0.9 + c as f32).sin() * (y as f32 * 0.7).cos())
                        + 0.2 * ((x as f32 * 0.05).sin() + (y as f32 * 0.04).cos()) / 2.0;
                    img.data[(y * width as usize + x) * ch + c] = v;
                }
            }
        }
        img
    }

    fn default_sharpen() -> [f32; LAYERS] {
        WaveletSettings::default().sharpen()
    }

    /// Compose with the noise of the whole image, as the preview does.
    fn compose(decomposition: &Decomposition, image: &Image, s: &WaveletSettings) -> Image {
        let noise = noise_levels(image, &s.structure, &s.sharpen(), LAYERS);
        decomposition.compose(s, &noise)
    }

    fn max_diff(a: &Image, b: &Image) -> f32 {
        a.data
            .iter()
            .zip(&b.data)
            .map(|(a, b)| (a - b).abs())
            .fold(0.0, f32::max)
    }

    fn boost(layer: usize, gain: f32) -> WaveletSettings {
        let mut s = WaveletSettings::default();
        s.layers[layer].gain = gain;
        s
    }

    #[test]
    fn default_settings_leave_the_image_unchanged() {
        let img = test_image(40, 30, 3);
        assert_eq!(process(&img, &WaveletSettings::default()), img);
    }

    #[test]
    fn a_flat_image_has_no_detail_to_amplify() {
        let mut flat = Image::new(20, 20, 1);
        flat.data.fill(0.4);
        let structure = WaveletSettings::default().structure;
        for_each_layer(&flat, &structure, &default_sharpen(), LAYERS, |_, layer| {
            assert!(layer.iter().all(|v| v.abs() < 1e-6));
        });
        let out = process(&flat, &boost(0, 50.0));
        assert!(max_diff(&out, &flat) < 1e-5);
    }

    #[test]
    fn raising_layer_one_sharpens_the_finest_structures() {
        let img = test_image(64, 64, 1);
        let out = process(&img, &boost(0, 5.0));
        // The first layer is img - smooth(img); the result must be img + 4 * that layer.
        let structure = WaveletSettings::default().structure;
        let mut layer = Vec::new();
        for_each_layer(&img, &structure, &default_sharpen(), 1, |_, l| {
            layer = l.to_vec()
        });
        for ((o, i), l) in out.data.iter().zip(&img.data).zip(&layer) {
            assert!((o - (i + 4.0 * l)).abs() < 1e-5);
        }
        assert!(max_diff(&out, &img) > 0.01);
    }

    #[test]
    fn gain_zero_removes_the_layer() {
        let img = test_image(64, 64, 1);
        let out = process(&img, &boost(0, 0.0));
        let structure = WaveletSettings::default().structure;
        let mut layer = Vec::new();
        for_each_layer(&img, &structure, &default_sharpen(), 1, |_, l| {
            layer = l.to_vec()
        });
        for ((o, i), l) in out.data.iter().zip(&img.data).zip(&layer) {
            assert!((o - (i - l)).abs() < 1e-5);
        }
    }

    #[test]
    fn a_layer_that_is_off_is_not_applied() {
        let img = test_image(32, 32, 3);
        let mut s = boost(1, 8.0);
        s.layers[1].enabled = false;
        assert_eq!(process(&img, &s), img);
    }

    #[test]
    fn denoise_removes_small_detail_and_keeps_strong_edges() {
        // Fine ripple (small) next to a strong step edge. Denoising removes all of layer 1, so what is left
        // is the image smoothed once. The kernel 0.05 / 0.9 / 0.05 turns a checkerboard into
        // (0.9 - 0.1) = 0.8 of itself per axis, so 0.8 * 0.8 = 0.64 of the ripple stays. That holds in the
        // interior; in the first and last row the replicated edge row breaks the cancellation (0.9 instead
        // of 0.8 vertically), so the ripple is measured in row 4.
        let mut img = Image::new(64, 8, 1);
        for y in 0..8usize {
            for x in 0..64usize {
                let edge = if x < 32 { 0.2 } else { 0.8 };
                let noise = if (x + y) % 2 == 0 { 0.004 } else { -0.004 };
                img.data[y * 64 + x] = edge + noise;
            }
        }
        let mut s = WaveletSettings::default();
        s.layers[0].denoise = 3.0;
        let out = process(&img, &s);
        let ripple = |im: &Image| (im.data[4 * 64 + 10] - im.data[4 * 64 + 11]).abs();
        let kept = ripple(&out) / ripple(&img);
        assert!(
            (kept - 0.64).abs() < 0.02,
            "{kept} of the ripple is left, expected 0.64"
        );
        // The step survives.
        assert!((out.data[40] - out.data[24]) > 0.5);
    }

    #[test]
    fn decomposition_compose_equals_process() {
        let img = test_image(50, 40, 3);
        let mut s = WaveletSettings::default();
        s.layers[0].gain = 6.0;
        s.layers[2].gain = -1.0;
        s.layers[3].denoise = 1.0;
        s.layers[3].gain = 2.0;
        s.layers[5].sharpen = 0.2;
        s.layers[5].gain = 3.0;
        let decomposition = Decomposition::new(&img, s.structure, s.sharpen());
        assert!(max_diff(&compose(&decomposition, &img, &s), &process(&img, &s)) < 1e-5);
    }

    #[test]
    fn dyadic_and_the_default_filter_also_sum_correctly() {
        let img = test_image(60, 60, 1);
        let mut s = boost(2, 4.0);
        s.structure.scheme = Scheme::Dyadic;
        s.structure.filter = Filter::Default;
        let decomposition = Decomposition::new(&img, s.structure, s.sharpen());
        assert!(max_diff(&compose(&decomposition, &img, &s), &process(&img, &s)) < 1e-5);
        assert_ne!(process(&img, &s), img);
    }

    #[test]
    fn colour_channels_are_processed_independently() {
        let img = test_image(40, 40, 3);
        let mono_of = |c: usize| Image {
            width: 40,
            height: 40,
            channels: 1,
            data: img.data.iter().skip(c).step_by(3).copied().collect(),
        };
        let s = boost(0, 4.0);
        let out = process(&img, &s);
        for c in 0..3 {
            let expected = process(&mono_of(c), &s);
            for (i, e) in expected.data.iter().enumerate() {
                assert!((out.data[i * 3 + c] - e).abs() < 1e-6);
            }
        }
    }

    /// White-ish noise that depends only on the position, so two images share the noise on the same pixels.
    fn grain(x: usize, y: usize) -> f32 {
        let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (y as u32).wrapping_mul(0x85EB_CA6B);
        let mut sum = 0.0;
        for _ in 0..4 {
            h ^= h << 13;
            h ^= h >> 17;
            h ^= h << 5;
            sum += h as f32 / u32::MAX as f32 - 0.5;
        }
        sum * 0.06
    }

    /// A noisy disc on a sky without noise that covers `percent` percent of a 256 x 256 image.
    fn noisy_disc(percent: f32) -> Image {
        let size = 256usize;
        let radius = (percent / 100.0 * (size * size) as f32 / std::f32::consts::PI).sqrt();
        let mut img = Image::new(size as u32, size as u32, 1);
        for y in 0..size {
            for x in 0..size {
                let (dx, dy) = (x as f32 - 127.5, y as f32 - 127.5);
                if (dx * dx + dy * dy).sqrt() < radius {
                    img.data[y * size + x] = 0.6 + grain(x, y);
                } else {
                    img.data[y * size + x] = 0.05;
                }
            }
        }
        img
    }

    /// How much of the finest layer `Denoise 1.0` takes away inside the disc (edge ring left out): 0 = nothing, 1 = all.
    fn share_of_layer_one_removed(percent: f32) -> f32 {
        let img = noisy_disc(percent);
        let size = 256usize;
        let radius = (percent / 100.0 * (size * size) as f32 / std::f32::consts::PI).sqrt() - 6.0;
        let mut s = WaveletSettings::default();
        s.layers[0].denoise = 1.0;
        let out = process(&img, &s);
        let mut before = 0.0f64;
        let mut after = 0.0f64;
        let structure = s.structure;
        for_each_layer(&img, &structure, &default_sharpen(), 1, |_, layer| {
            for y in 0..size {
                for x in 0..size {
                    let (dx, dy) = (x as f32 - 127.5, y as f32 - 127.5);
                    if (dx * dx + dy * dy).sqrt() < radius {
                        let i = y * size + x;
                        // The result is image - layer + shrunk layer, so shrunk = result - (image - layer).
                        let shrunk = out.data[i] - (img.data[i] - layer[i]);
                        before += f64::from(layer[i].abs());
                        after += f64::from(shrunk.abs());
                    }
                }
            }
        });
        (1.0 - after / before) as f32
    }

    #[test]
    fn denoise_removes_the_same_share_whatever_part_of_the_image_the_object_covers() {
        let small = share_of_layer_one_removed(2.0);
        let large = share_of_layer_one_removed(30.0);
        // The noise sits on the object: it is judged from there, not from the empty sky around it.
        assert!(small > 0.5, "{small} removed from the small disc");
        assert!(large > 0.5, "{large} removed from the large disc");
        assert!(
            (small - large).abs() <= 0.1 * small.max(large),
            "{small} against {large}"
        );
    }

    /// Uniform white noise in `-0.5..0.5`, the same on every call.
    fn white_noise(width: u32, height: u32) -> Image {
        let mut state = 0x2545_F491_4F6C_DD1D_u64;
        let mut img = Image::new(width, height, 1);
        for v in &mut img.data {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            *v = (state >> 40) as f32 / (1u64 << 24) as f32 - 0.5;
        }
        img
    }

    fn rms(values: &[f32]) -> f32 {
        (values.iter().map(|v| v * v).sum::<f32>() / values.len() as f32).sqrt()
    }

    /// The first layer of `img` for the given *Sharpen* of layer 1.
    fn layer_one(img: &Image, sharpen: f32) -> Vec<f32> {
        let mut s = WaveletSettings::default();
        s.layers[0].sharpen = sharpen;
        let mut out = Vec::new();
        for_each_layer(img, &s.structure, &s.sharpen(), 1, |_, l| out = l.to_vec());
        out
    }

    #[test]
    fn a_wider_kernel_catches_more_noise_in_layer_one() {
        let img = white_noise(96, 96);
        let widths = [0.05, 0.1, 0.15, 0.2, 0.3];
        let caught: Vec<f32> = widths.iter().map(|&s| rms(&layer_one(&img, s))).collect();
        for pair in caught.windows(2) {
            assert!(pair[0] < pair[1], "{caught:?}");
        }
        // Sharpen 0 smooths nothing, so the layer is empty.
        assert!(layer_one(&img, 0.0).iter().all(|v| *v == 0.0));
    }

    #[test]
    fn switching_layer_one_off_takes_out_more_noise_the_wider_its_kernel_is() {
        let img = white_noise(96, 96);
        let left = |sharpen: f32| {
            let mut s = boost(0, 0.0);
            s.layers[0].sharpen = sharpen;
            rms(&process(&img, &s).data)
        };
        let (start, wider, widest) = (left(DEFAULT_SHARPEN), left(0.15), left(0.2));
        assert!(start < rms(&img.data), "{start}");
        assert!(wider < start && widest < wider, "{start} {wider} {widest}");
    }

    /// Layer `index` (0-based) of `img` for the given settings.
    fn layer_at(img: &Image, s: &WaveletSettings, index: usize) -> Vec<f32> {
        let mut out = Vec::new();
        for_each_layer(img, &s.structure, &s.sharpen(), index + 1, |k, l| {
            if k == index {
                out = l.to_vec();
            }
        });
        out
    }

    #[test]
    fn a_wider_layer_one_leaves_less_noise_for_layer_two_with_the_default_filter() {
        // With the Default filter layer 2 goes on from the smoothed image of layer 1, which holds the noise layer 1 did
        // not catch. White noise through the kernel `t` times B3 spline plus `1 - t` times identity keeps `Σ taps²` of
        // its power: 1 for `t = 0`, about 0.51 for 0.5 and 0.27 for 1 (Sharpen 0.1). So layer 2 gets less noise the
        // wider layer 1 is, up to the start width.
        let img = white_noise(96, 96);
        let mut s = WaveletSettings::default();
        s.structure.filter = Filter::Default;
        let noise_in_layer_two = |sharpen: f32| {
            s.layers[0].sharpen = sharpen;
            rms(&layer_at(&img, &s, 1))
        };
        let noise: Vec<f32> = [0.0, 0.05, 0.1].map(noise_in_layer_two).to_vec();
        for pair in noise.windows(2) {
            assert!(pair[0] > pair[1], "{noise:?}");
        }
    }

    #[test]
    fn layer_two_does_not_depend_on_layer_one_with_the_gaussian_filter() {
        // With the Gaussian filter the layers behind the first start from the image smoothed once with the B3 spline.
        let img = white_noise(64, 64);
        let mut s = WaveletSettings::default();
        let reference = layer_at(&img, &s, 1);
        let layer_one = layer_at(&img, &s, 0);
        for sharpen in [0.0, 0.05, 0.3, 0.5] {
            s.layers[0].sharpen = sharpen;
            assert_eq!(layer_at(&img, &s, 1), reference, "Sharpen {sharpen}");
        }
        // The first layer does follow its width, so the check above is not about two equal layers.
        s.layers[0].sharpen = 0.3;
        assert_ne!(layer_at(&img, &s, 0), layer_one);
    }

    #[test]
    fn sharpen_does_not_change_how_strongly_the_slider_acts() {
        // The slider is the factor of the layer, whatever its width: gain 3 adds twice the layer to the image.
        let img = white_noise(64, 64);
        for sharpen in [0.1, 0.2] {
            let mut s = boost(0, 3.0);
            s.layers[0].sharpen = sharpen;
            let out = process(&img, &s);
            let layer = layer_one(&img, sharpen);
            for ((o, i), l) in out.data.iter().zip(&img.data).zip(&layer) {
                assert!((o - (i + 2.0 * l)).abs() < 1e-5);
            }
        }
    }

    /// Share of the power of a 128 x 128 piece of the image that lies at periods of 2 to 4 pixels (radial frequency
    /// 0.25 to 0.5 per pixel), after a Hann window.
    fn finest_share(layer: &[f32], width: usize, left: usize, top: usize) -> f64 {
        const N: usize = 128;
        let window = |i: usize| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / N as f64).cos();
        let mut re = vec![0.0f64; N * N];
        for y in 0..N {
            for x in 0..N {
                re[y * N + x] =
                    f64::from(layer[(top + y) * width + left + x]) * window(x) * window(y);
            }
        }
        let mut im = vec![0.0f64; N * N];
        fft_2d(&mut re, &mut im, N);
        let (mut fine, mut all) = (0.0, 0.0);
        for v in 0..N {
            for u in 0..N {
                let freq = |k: usize| (if k <= N / 2 { k } else { N - k }) as f64 / N as f64;
                let power = re[v * N + u].powi(2) + im[v * N + u].powi(2);
                all += power;
                if freq(u).hypot(freq(v)) >= 0.25 {
                    fine += power;
                }
            }
        }
        fine / all
    }

    /// In-place radix-2 FFT of `n` values at `offset` with the given `stride`.
    fn fft_1d(re: &mut [f64], im: &mut [f64], offset: usize, stride: usize, n: usize) {
        let at = |i: usize| offset + i * stride;
        let mut j = 0;
        for i in 1..n {
            let mut bit = n >> 1;
            while j & bit != 0 {
                j ^= bit;
                bit >>= 1;
            }
            j |= bit;
            if i < j {
                re.swap(at(i), at(j));
                im.swap(at(i), at(j));
            }
        }
        let mut len = 2;
        while len <= n {
            let angle = -std::f64::consts::TAU / len as f64;
            for start in (0..n).step_by(len) {
                for k in 0..len / 2 {
                    let (wr, wi) = ((angle * k as f64).cos(), (angle * k as f64).sin());
                    let (a, b) = (at(start + k), at(start + k + len / 2));
                    let tr = re[b] * wr - im[b] * wi;
                    let ti = re[b] * wi + im[b] * wr;
                    re[b] = re[a] - tr;
                    im[b] = im[a] - ti;
                    re[a] += tr;
                    im[a] += ti;
                }
            }
            len <<= 1;
        }
    }

    fn fft_2d(re: &mut [f64], im: &mut [f64], n: usize) {
        for y in 0..n {
            fft_1d(re, im, y * n, 1, n);
        }
        for x in 0..n {
            fft_1d(re, im, x, n, n);
        }
    }

    #[test]
    fn the_finest_noise_stays_in_layer_one_with_the_default_settings() {
        // The pieces are cut well inside the image, further from the edge than the layers reach.
        let img = white_noise(192, 192);
        let s = WaveletSettings::default();
        let mut shares = Vec::new();
        for_each_layer(&img, &s.structure, &s.sharpen(), LAYERS, |_, layer| {
            shares.push(finest_share(layer, 192, 32, 32));
        });
        assert!(shares[0] > 0.4, "layer 1 {shares:?}");
        assert!(shares[1] <= 0.30, "layer 2 {shares:?}");
        for (k, share) in shares.iter().enumerate().skip(2) {
            assert!(*share <= 0.10, "layer {} {shares:?}", k + 1);
        }
    }

    #[test]
    fn the_finest_noise_stays_out_of_the_coarse_layers_in_the_dyadic_scheme_too() {
        let img = white_noise(256, 256);
        let mut s = WaveletSettings::default();
        s.structure.scheme = Scheme::Dyadic;
        let mut shares = Vec::new();
        for_each_layer(&img, &s.structure, &s.sharpen(), LAYERS, |_, layer| {
            shares.push(finest_share(layer, 256, 64, 64));
        });
        assert!(shares[1] <= 0.30, "{shares:?}");
        for share in &shares[2..] {
            assert!(*share <= 0.10, "{shares:?}");
        }
    }

    #[test]
    fn do_all_with_default_settings_is_the_output_tone_curve() {
        let img = test_image(40, 30, 3);
        let out = do_all(&img, &WaveletSettings::default(), ColourMode::Colour);
        assert_ne!(out, img);
        for (o, i) in out.data.iter().zip(&img.data) {
            assert_eq!(*o, output_curve(*i));
        }
    }

    #[test]
    fn do_all_applies_the_curve_after_the_layers() {
        let img = test_image(64, 64, 1);
        let s = boost(0, 5.0);
        let mut expected = process(&img, &s);
        apply_output_curve(&mut expected);
        assert_eq!(do_all(&img, &s, ColourMode::Colour), expected);
    }

    /// A checkpoint that records its calls and stops at the call with the given number (1-based).
    fn stopping_at(
        stop: usize,
        calls: &mut Vec<(u32, u32)>,
    ) -> impl FnMut(u32, u32) -> Control + '_ {
        move |done, total| {
            calls.push((done, total));
            if calls.len() == stop {
                Control::Cancel
            } else {
                Control::Continue
            }
        }
    }

    #[test]
    fn do_all_until_gives_the_result_of_do_all_when_nothing_stops_it() {
        let img = test_image(48, 40, 3);
        let mut s = boost(0, 4.0);
        s.layers[2].gain = 3.0;
        let mut calls = Vec::new();
        let out = do_all_until(&img, &s, ColourMode::Colour, stopping_at(0, &mut calls));
        assert_eq!(out, Some(do_all(&img, &s, ColourMode::Colour)));
        // Before the first layer and after each of the three layers that are needed.
        assert_eq!(calls, vec![(0, 3), (1, 3), (2, 3), (3, 3)]);
    }

    #[test]
    fn do_all_until_stops_before_the_first_layer() {
        let img = test_image(48, 40, 3);
        let s = boost(0, 4.0);
        let mut calls = Vec::new();
        let out = do_all_until(&img, &s, ColourMode::Colour, stopping_at(1, &mut calls));
        assert_eq!(out, None);
        assert_eq!(calls, vec![(0, 1)]);
    }

    #[test]
    fn do_all_until_stops_between_layers_without_working_on() {
        let img = test_image(48, 40, 1);
        let mut s = WaveletSettings::default();
        s.layers[4].gain = 2.0;
        let mut calls = Vec::new();
        // Stops at the third call: after two of the five layers.
        let out = do_all_until(&img, &s, ColourMode::Colour, stopping_at(3, &mut calls));
        assert_eq!(out, None);
        assert_eq!(calls, vec![(0, 5), (1, 5), (2, 5)]);
    }

    #[test]
    fn do_all_until_can_stop_even_when_no_layer_is_needed() {
        let img = test_image(16, 16, 1);
        let mut calls = Vec::new();
        let out = do_all_until(
            &img,
            &WaveletSettings::default(),
            ColourMode::Colour,
            stopping_at(1, &mut calls),
        );
        assert_eq!(out, None);
    }

    #[test]
    fn do_all_in_gray_sharpens_the_luminance_only() {
        let img = test_image(48, 40, 3);
        let s = boost(0, 5.0);
        let out = do_all(&img, &s, ColourMode::Gray);
        assert_eq!((out.channels, out.width, out.height), (1, 48, 40));
        let mut expected = process(&img.to_luma(), &s);
        apply_output_curve(&mut expected);
        assert_eq!(out, expected);
    }

    #[test]
    fn do_all_with_lrgb_keeps_the_hue_of_the_stack() {
        let img = test_image(48, 40, 3);
        let s = boost(0, 4.0);
        let out = do_all(&img, &s, ColourMode::Lrgb);
        assert_eq!(out.channels, 3);
        assert_ne!(out, do_all(&img, &s, ColourMode::Colour));
        // Where nothing is clamped, the ratio of the channels is that of the stack.
        let mut checked = 0;
        for (o, i) in out
            .data
            .as_chunks::<3>()
            .0
            .iter()
            .zip(img.data.as_chunks::<3>().0)
        {
            if o.iter().all(|v| *v > 0.01 && *v < 0.99) {
                assert!((o[0] / o[1] - i[0] / i[1]).abs() < 1e-3);
                assert!((o[2] / o[1] - i[2] / i[1]).abs() < 1e-3);
                checked += 1;
            }
        }
        assert!(checked > 500, "only {checked} pixels were checked");
    }
}
