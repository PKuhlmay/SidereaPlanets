//! Denoise/Deringing and Masking: the three finishing steps behind the *Adjustments* buttons of the Wavelet tab that work on the
//! sharpened image and the unsharpened stack it came from (`docs/wavelets.md`, "Denoise/Deringing and Masking").
//!
//! The algorithms are our own design. All of them take samples
//! normalised to `0.0..=1.0`, never change the size of the image and return it unchanged (bit for bit) when their strength is zero.

use crate::{
    Image,
    wavelet::{Probe, SPLINE, smooth},
};
use rayon::prelude::*;
use serde::{Deserialize, Serialize};

/// The *Masking* card: where the sharpening applies.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct MaskSettings {
    /// Off: the whole image is sharpened.
    pub enabled: bool,
    /// Brightness of the unsharpened stack on a 0..255 scale: what is at least this bright (the planet) gets the sharpening.
    pub threshold: f32,
    /// Width of the soft edge of the mask in pixels (0 = hard edge).
    pub feather: f32,
    /// Sharpen what lies below the threshold instead.
    pub invert: bool,
}

impl Default for MaskSettings {
    fn default() -> Self {
        Self {
            enabled: false,
            threshold: 20.0,
            feather: 4.0,
            invert: false,
        }
    }
}

/// The *Denoise/Deringing* and *Masking* cards together.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RefineSettings {
    /// *Denoise* strength in percent (0 = off).
    pub denoise: f32,
    /// *Deringing* amount in percent (0 = off).
    pub deringing: f32,
    /// *Deringing* radius in pixels: how far from an edge the dark ring is looked for.
    pub deringing_radius: u32,
    pub mask: MaskSettings,
}

impl Default for RefineSettings {
    fn default() -> Self {
        Self {
            denoise: 0.0,
            deringing: 0.0,
            deringing_radius: 4,
            mask: MaskSettings::default(),
        }
    }
}

/// The ranges the cards offer.
pub const DERINGING_RADIUS: std::ops::RangeInclusive<u32> = 1..=10;
pub const MASK_FEATHER_MAX: f32 = 50.0;

impl RefineSettings {
    /// True when no step changes the image.
    pub fn is_neutral(&self) -> bool {
        self.denoise <= 0.0 && self.deringing <= 0.0 && !self.mask.enabled
    }

    /// The settings cut to the ranges of the cards; a value that is not a number becomes the default.
    pub fn clamped(&self) -> Self {
        let d = Self::default();
        let num = |v: f32, default: f32, lo: f32, hi: f32| {
            if v.is_finite() {
                v.clamp(lo, hi)
            } else {
                default
            }
        };
        Self {
            denoise: num(self.denoise, d.denoise, 0.0, 100.0),
            deringing: num(self.deringing, d.deringing, 0.0, 100.0),
            deringing_radius: self
                .deringing_radius
                .clamp(*DERINGING_RADIUS.start(), *DERINGING_RADIUS.end()),
            mask: MaskSettings {
                enabled: self.mask.enabled,
                threshold: num(self.mask.threshold, d.mask.threshold, 0.0, 255.0),
                feather: num(self.mask.feather, d.mask.feather, 0.0, MASK_FEATHER_MAX),
                invert: self.mask.invert,
            },
        }
    }
}

/// Deringing, then Denoise, then the mask: `sharpened` is the image to finish, `reference` the unsharpened stack it was made from.
/// Without a reference of the same size and channels only Denoise runs (Deringing and the mask compare with it).
pub fn refine(sharpened: &Image, reference: Option<&Image>, settings: &RefineSettings) -> Image {
    let s = settings.clamped();
    let adapted;
    let reference = match reference {
        Some(r) if same_shape(r, sharpened) => Some(r),
        Some(r) => {
            adapted = with_channels(r, sharpened.channels);
            adapted.as_ref()
        }
        None => None,
    };
    let mut out = sharpened.clone();
    if s.deringing > 0.0
        && let Some(reference) = reference
    {
        out = deringing(&out, reference, s.deringing / 100.0, s.deringing_radius);
    }
    if s.denoise > 0.0 {
        out = denoise(&out, s.denoise / 100.0);
    }
    if s.mask.enabled
        && let Some(reference) = reference
    {
        out = blend_by_mask(&out, reference, &mask(reference, &s.mask));
    }
    out
}

fn same_shape(a: &Image, b: &Image) -> bool {
    a.width == b.width && a.height == b.height && a.channels == b.channels
}

/// `reference` as an image with `channels` channels, when it has the size of the image and only the channels differ: the window
/// holds every image as RGB, also the one of a gray recording, whose stack has one channel. `None` for anything else.
fn with_channels(reference: &Image, channels: u8) -> Option<Image> {
    match (reference.channels, channels) {
        (1, 3) => Some(Image {
            width: reference.width,
            height: reference.height,
            channels,
            data: reference.data.iter().flat_map(|&v| [v; 3]).collect(),
        }),
        (from, 1) if from >= 3 => Some(reference.to_luma()),
        _ => None,
    }
}

// --- Deringing ----------------------------------------------------------------------------------

/// Below this local contrast of the reference (highest minus lowest value within the radius) a sample is not near an edge and
/// Deringing leaves it alone; from [`EDGE_FULL`] on it works at full strength; in between it fades in smoothly. A planet limb
/// has a contrast of 0.3 and more, the belts and craters of a planet 0.05 to 0.15.
const EDGE_NONE: f32 = 0.10;
const EDGE_FULL: f32 = 0.30;

/// Dark rings: raises every sample of `sharpened` that fell below the lowest value `reference` has within `radius` pixels, but only
/// near strong edges of the reference. `amount` 0..1.
///
/// For a sample `s` with the lowest `lo` and highest `hi` reference value in the square window of `radius` around it and the edge
/// weight `w` = smoothstep of `hi - lo` between [`EDGE_NONE`] and [`EDGE_FULL`]: `s' = s + amount * w * max(0, lo - s)`.
/// Samples are only ever raised, and only those below the minimum of the unsharpened stack.
pub fn deringing(sharpened: &Image, reference: &Image, amount: f32, radius: u32) -> Image {
    let mut out = sharpened.clone();
    if amount <= 0.0 || !same_shape(sharpened, reference) {
        return out;
    }
    let amount = amount.min(1.0);
    let radius = radius.max(1) as usize;
    let (w, h, c) = (
        sharpened.width as usize,
        sharpened.height as usize,
        usize::from(sharpened.channels).max(1),
    );
    let lo = window_extreme(&reference.data, w, h, c, radius, f32::min);
    let hi = window_extreme(&reference.data, w, h, c, radius, f32::max);
    out.data
        .par_iter_mut()
        .zip(lo.par_iter().zip(hi.par_iter()))
        .for_each(|(s, (&lo, &hi))| {
            let under = lo - *s;
            if under > 0.0 {
                let t = ((hi - lo - EDGE_NONE) / (EDGE_FULL - EDGE_NONE)).clamp(0.0, 1.0);
                *s += amount * (t * t * (3.0 - 2.0 * t)) * under;
            }
        });
    out
}

/// The lowest or highest value (`pick` is `f32::min` or `f32::max`) of every sample within `radius` pixels in x and y, per channel.
/// Two passes of a one dimensional window; the window is cut at the border of the image.
fn window_extreme(
    data: &[f32],
    width: usize,
    height: usize,
    channels: usize,
    radius: usize,
    pick: fn(f32, f32) -> f32,
) -> Vec<f32> {
    let row_len = width * channels;
    let mut across = vec![0.0f32; data.len()];
    across
        .par_chunks_mut(row_len)
        .zip(data.par_chunks(row_len))
        .for_each(|(out, row)| {
            for x in 0..width {
                let from = x.saturating_sub(radius);
                let to = (x + radius).min(width - 1);
                for ch in 0..channels {
                    let mut v = row[from * channels + ch];
                    for xx in from + 1..=to {
                        v = pick(v, row[xx * channels + ch]);
                    }
                    out[x * channels + ch] = v;
                }
            }
        });
    let mut out = vec![0.0f32; data.len()];
    out.par_chunks_mut(row_len)
        .enumerate()
        .for_each(|(y, out)| {
            let from = y.saturating_sub(radius);
            let to = (y + radius).min(height - 1);
            out.copy_from_slice(&across[from * row_len..(from + 1) * row_len]);
            for yy in from + 1..=to {
                for (o, &v) in out
                    .iter_mut()
                    .zip(&across[yy * row_len..(yy + 1) * row_len])
                {
                    *o = pick(*o, v);
                }
            }
        });
    out
}

// --- Denoise ------------------------------------------------------------------------------------

/// Number of scales [`denoise`] works on: the smoothing steps of the B3 spline at tap spacing 1, 2 and 4, so noise up to
/// about eight pixels wide is reached.
const DENOISE_SCALES: usize = 3;
/// Standard deviation of the noise at scale 1, 2 and 3 relative to scale 1, for white noise (measured on the transform
/// used here; Starck and Murtagh give the same ratios for the two-dimensional B3 spline).
const DENOISE_SCALE_NOISE: [f32; DENOISE_SCALES] = [1.0, 0.2254, 0.0964];
/// Threshold in multiples of the noise level of a scale at strength 1.
const DENOISE_THRESHOLD: f32 = 3.0;

/// Smooths noise without blurring edges: wavelet shrinkage over three scales with a threshold that follows the noise of the image.
///
/// The image is split into three detail scales (B3 spline, tap spacing 1, 2 and 4, per channel) and a remainder. The noise
/// level of the finest scale is measured on the object of the image ([`crate::wavelet::Probe`]: the same selection and the same robust
/// estimate as *Denoise* of the layers), and that of the next two follows from it by the fixed ratios of white noise
/// (`DENOISE_SCALE_NOISE`). With `t` = `3 * strength` times the noise level of its scale, a detail value `d` becomes
/// `d * (1 - (t / d)^2)` when it is larger than `t` and 0 when it is not (the non-negative garrote: continuous like the soft
/// threshold, but detail well above the noise, such as the edge of the planet or a faint band, loses almost nothing). The image
/// is put together again from the shrunk details and the remainder. `strength` is 0..1; 0 returns the image bit for bit.
pub fn denoise(image: &Image, strength: f32) -> Image {
    let strength = if strength.is_finite() {
        strength.clamp(0.0, 1.0)
    } else {
        0.0
    };
    let channels = usize::from(image.channels).max(1);
    let dims = (image.width as usize, image.height as usize, channels);
    if strength <= 0.0 || image.data.is_empty() {
        return image.clone();
    }
    let probe = Probe::new(image);
    let mut current = image.data.clone();
    let mut next = vec![0.0f32; current.len()];
    let mut scratch = vec![0.0f32; current.len()];
    let mut sum = vec![0.0f32; current.len()];
    let mut level = vec![0.0f32; channels];
    for (scale, ratio) in DENOISE_SCALE_NOISE.iter().enumerate() {
        smooth(&current, &mut next, &mut scratch, dims, &SPLINE, 1 << scale);
        // The detail of this scale is what the smoothing took away.
        scratch
            .par_iter_mut()
            .zip(current.par_iter().zip(next.par_iter()))
            .for_each(|(d, (a, b))| *d = a - b);
        if scale == 0 {
            level = probe.sigma(&scratch, channels);
        }
        let thresholds: Vec<f32> = level
            .iter()
            .map(|sigma| DENOISE_THRESHOLD * strength * sigma * ratio)
            .collect();
        sum.par_chunks_mut(channels)
            .zip(scratch.par_chunks(channels))
            .for_each(|(sum, detail)| {
                for ((s, &d), &t) in sum.iter_mut().zip(detail).zip(&thresholds) {
                    *s += if d.abs() > t {
                        d * (1.0 - (t / d).powi(2))
                    } else {
                        0.0
                    };
                }
            });
        std::mem::swap(&mut current, &mut next);
    }
    let mut out = image.clone();
    out.data
        .par_iter_mut()
        .zip(current.par_iter().zip(sum.par_iter()))
        .for_each(|(o, (rest, detail))| *o = rest + detail);
    out
}

// --- Mask ---------------------------------------------------------------------------------------

/// The mask of the sharpening, one value 0..1 per pixel (1 = fully sharpened), from the brightness of `reference`.
///
/// A pixel is inside where its luminance is at least `threshold / 255`; that binary mask is softened with a Gaussian of standard
/// deviation `feather / 2` pixels (a hard edge for a feather of 0) and, with `invert`, turned around. A mask that is the same
/// everywhere stays exactly 0 or 1.
pub fn mask(reference: &Image, settings: &MaskSettings) -> Vec<f32> {
    let (w, h) = (reference.width as usize, reference.height as usize);
    let limit = settings.threshold.clamp(0.0, 255.0) / 255.0;
    let mut m: Vec<f32> = reference
        .to_luma()
        .data
        .iter()
        .map(|&l| if l >= limit { 1.0 } else { 0.0 })
        .collect();
    let sigma = settings.feather.clamp(0.0, MASK_FEATHER_MAX) / 2.0;
    if sigma > 0.0 && w > 0 && h > 0 {
        m = gaussian_blur(&m, w, h, sigma);
        for v in &mut m {
            // Rounding of the weights must not leave 0.9999999 where the mask is 1.
            *v = if *v >= 1.0 - 1e-5 {
                1.0
            } else if *v <= 1e-5 {
                0.0
            } else {
                *v
            };
        }
    }
    if settings.invert {
        for v in &mut m {
            *v = 1.0 - *v;
        }
    }
    m
}

/// A separable Gaussian of standard deviation `sigma` (cut at three sigma) over a one channel plane; the border repeats its edge.
fn gaussian_blur(plane: &[f32], width: usize, height: usize, sigma: f32) -> Vec<f32> {
    let reach = (3.0 * sigma).ceil() as i64;
    let mut kernel: Vec<f32> = (-reach..=reach)
        .map(|i| (-(i * i) as f32 / (2.0 * sigma * sigma)).exp())
        .collect();
    let total: f32 = kernel.iter().sum();
    for k in &mut kernel {
        *k /= total;
    }
    let mut across = vec![0.0f32; plane.len()];
    across
        .par_chunks_mut(width)
        .zip(plane.par_chunks(width))
        .for_each(|(out, row)| {
            for (x, o) in out.iter_mut().enumerate() {
                *o = kernel
                    .iter()
                    .enumerate()
                    .map(|(k, &wgt)| {
                        let xx = (x as i64 + k as i64 - reach).clamp(0, width as i64 - 1);
                        wgt * row[xx as usize]
                    })
                    .sum();
            }
        });
    let mut out = vec![0.0f32; plane.len()];
    out.par_chunks_mut(width).enumerate().for_each(|(y, row)| {
        for (k, &wgt) in kernel.iter().enumerate() {
            let yy = (y as i64 + k as i64 - reach).clamp(0, height as i64 - 1) as usize;
            for (o, &v) in row.iter_mut().zip(&across[yy * width..(yy + 1) * width]) {
                *o += wgt * v;
            }
        }
    });
    out
}

/// `reference` where the mask is 0, `sharpened` where it is 1, in between `reference + mask * (sharpened - reference)`. The two images
/// must have the same size; the mask one value per pixel. Otherwise `sharpened` is returned.
pub fn blend_by_mask(sharpened: &Image, reference: &Image, mask: &[f32]) -> Image {
    let pixels = sharpened.width as usize * sharpened.height as usize;
    if !same_shape(sharpened, reference) || mask.len() != pixels {
        return sharpened.clone();
    }
    let c = usize::from(sharpened.channels).max(1);
    let mut out = sharpened.clone();
    out.data
        .par_chunks_mut(c)
        .zip(reference.data.par_chunks(c))
        .zip(mask.par_iter())
        .for_each(|((px, base), &m)| {
            if m <= 0.0 {
                px.copy_from_slice(base);
            } else if m < 1.0 {
                for (v, &b) in px.iter_mut().zip(base) {
                    *v = b + m * (*v - b);
                }
            }
        });
    out
}

/// The colour the mask is shown in over the image.
const OVERLAY_TINT: [f32; 3] = [0.1, 0.6, 1.0];
/// How strongly the tint covers the image where the mask is 1.
const OVERLAY_OPACITY: f32 = 0.55;

/// `image` with the mask tinted blue on top, for the preview of the card: where the mask is 1 the sharpening applies. Always three
/// channels (a gray image becomes a colour one).
pub fn mask_overlay(image: &Image, mask: &[f32]) -> Image {
    let c = usize::from(image.channels).max(1);
    let mut out = Image::new(image.width, image.height, 3);
    // A mask of another size covers nothing.
    let none;
    let mask = if mask.len() == image.width as usize * image.height as usize {
        mask
    } else {
        none = vec![0.0; image.width as usize * image.height as usize];
        &none
    };
    out.data
        .par_chunks_mut(3)
        .zip(image.data.par_chunks(c))
        .zip(mask.par_iter())
        .for_each(|((px, src), &m)| {
            let alpha = OVERLAY_OPACITY * m.clamp(0.0, 1.0);
            for (ch, v) in px.iter_mut().enumerate() {
                let base = if c >= 3 { src[ch] } else { src[0] };
                *v = base + alpha * (OVERLAY_TINT[ch] - base);
            }
        });
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: u32 = 24;

    /// A 1 channel image of `W` x `h` whose value only depends on the column.
    fn columns(h: u32, f: impl Fn(u32) -> f32) -> Image {
        let mut image = Image::new(W, h, 1);
        for (i, v) in image.data.iter_mut().enumerate() {
            *v = f(i as u32 % W);
        }
        image
    }

    /// Dark sky left of column 12, a bright planet right of it.
    fn limb(x: u32) -> f32 {
        if x < 12 { 0.05 } else { 0.8 }
    }

    /// What sharpening does at a limb: a dip below the sky next to the edge and an overshoot above the planet.
    fn ringing(x: u32) -> f32 {
        match x {
            9..=11 => 0.0,
            12..=13 => 0.9,
            _ => limb(x),
        }
    }

    /// Pseudo random value in -0.5..0.5, always the same.
    fn uniform(i: usize) -> f32 {
        let mut x = (i as u32).wrapping_mul(2_654_435_761).wrapping_add(12_345);
        x ^= x >> 15;
        x = x.wrapping_mul(2_246_822_519);
        x ^= x >> 13;
        (x % 10_000) as f32 / 10_000.0 - 0.5
    }

    /// Pseudo random, about normally distributed noise (sum of twelve uniform values) with the spread of uniform noise in
    /// -0.5..0.5 (standard deviation 1/√12), always the same. An `amplitude` times it has the spread of uniform noise of
    /// `amplitude` peak to peak. Normal, as the noise of a recording is, so the probe finds no object in a picture of
    /// noise alone.
    fn noise(i: usize) -> f32 {
        (0..12).map(|k| uniform(i * 12 + k)).sum::<f32>() / 12f32.sqrt()
    }

    fn std_dev(values: &[f32]) -> f32 {
        let mean = values.iter().sum::<f32>() / values.len() as f32;
        (values.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / values.len() as f32).sqrt()
    }

    /// The lowest value of `image` within `radius` pixels (square window), found the slow way.
    fn local_min(image: &Image, x: u32, y: u32, radius: u32) -> f32 {
        let mut lowest = f32::MAX;
        for yy in y.saturating_sub(radius)..=(y + radius).min(image.height - 1) {
            for xx in x.saturating_sub(radius)..=(x + radius).min(image.width - 1) {
                lowest = lowest.min(image.data[(yy * image.width + xx) as usize]);
            }
        }
        lowest
    }

    // --- Settings -------------------------------------------------------------------------------

    #[test]
    fn the_defaults_change_nothing() {
        assert!(RefineSettings::default().is_neutral());
        let mut s = RefineSettings::default();
        s.mask.enabled = true;
        assert!(!s.is_neutral());
        let s = RefineSettings {
            denoise: 1.0,
            ..RefineSettings::default()
        };
        assert!(!s.is_neutral());
        let s = RefineSettings {
            deringing: 1.0,
            ..RefineSettings::default()
        };
        assert!(!s.is_neutral());
    }

    #[test]
    fn values_are_cut_to_the_ranges_of_the_cards() {
        let c = RefineSettings {
            denoise: 250.0,
            deringing: -3.0,
            deringing_radius: 99,
            mask: MaskSettings {
                enabled: true,
                threshold: f32::NAN,
                feather: 500.0,
                invert: true,
            },
        }
        .clamped();
        assert_eq!(
            (c.denoise, c.deringing, c.deringing_radius),
            (100.0, 0.0, 10)
        );
        assert_eq!(c.mask.threshold, MaskSettings::default().threshold);
        assert_eq!(c.mask.feather, MASK_FEATHER_MAX);
        assert!(c.mask.enabled && c.mask.invert);
    }

    #[test]
    fn the_settings_read_from_partial_json() {
        let s: RefineSettings =
            serde_json::from_str(r#"{"denoise": 30, "mask": {"enabled": true}}"#).unwrap();
        assert_eq!(s.denoise, 30.0);
        assert_eq!(s.deringing_radius, 4);
        assert!(s.mask.enabled);
        assert_eq!(s.mask.threshold, 20.0);
        let none: RefineSettings = serde_json::from_str("{}").unwrap();
        assert_eq!(none, RefineSettings::default());
    }

    // --- Deringing ------------------------------------------------------------------------------

    #[test]
    fn deringing_never_leaves_a_sample_below_the_local_minimum_of_the_unsharpened_stack() {
        let reference = columns(5, limb);
        let sharpened = columns(5, ringing);
        let out = deringing(&sharpened, &reference, 1.0, 3);
        for y in 0..5 {
            for x in 0..W {
                let i = (y * W + x) as usize;
                let floor = local_min(&reference, x, y, 3);
                assert!(
                    out.data[i] >= floor.min(sharpened.data[i]),
                    "({x},{y}): {} below the unsharpened minimum {floor}",
                    out.data[i]
                );
                assert!(out.data[i] >= sharpened.data[i], "({x},{y}) got darker");
            }
        }
        // The dip next to the limb is gone: it is back at the level of the sky.
        assert_eq!(out.data[(2 * W + 10) as usize], 0.05);
    }

    #[test]
    fn deringing_only_raises_what_fell_below_and_leaves_the_overshoot() {
        let reference = columns(3, limb);
        let sharpened = columns(3, ringing);
        let out = deringing(&sharpened, &reference, 1.0, 3);
        for x in 9..12 {
            assert!(
                out.data[(W + x) as usize] > 0.0,
                "the dip at column {x} is raised"
            );
        }
        for x in (0..9).chain(12..W) {
            let i = (W + x) as usize;
            assert_eq!(out.data[i], sharpened.data[i], "column {x} changed");
        }
    }

    #[test]
    fn deringing_amount_is_the_share_of_the_correction() {
        let reference = columns(3, limb);
        let sharpened = columns(3, ringing);
        let i = (W + 10) as usize;
        let full = deringing(&sharpened, &reference, 1.0, 3).data[i];
        let half = deringing(&sharpened, &reference, 0.5, 3).data[i];
        assert_eq!(full, 0.05, "the full correction lifts the dip to the sky");
        assert!(
            (half - (0.0 + full) / 2.0).abs() < 1e-6,
            "half {half}, full {full}"
        );
    }

    #[test]
    fn deringing_leaves_weak_edges_alone() {
        // A texture of amplitude 0.06: sharpening may make it deeper, this is detail and not a ring.
        let reference = columns(5, |x| 0.4 + if x % 2 == 0 { 0.03 } else { -0.03 });
        let sharpened = columns(5, |x| 0.4 + if x % 2 == 0 { 0.06 } else { -0.06 });
        assert_eq!(deringing(&sharpened, &reference, 1.0, 3), sharpened);
    }

    #[test]
    fn deringing_at_zero_returns_the_image_bit_exact() {
        let reference = columns(5, limb);
        let sharpened = columns(5, ringing);
        assert_eq!(deringing(&sharpened, &reference, 0.0, 3), sharpened);
    }

    #[test]
    fn deringing_works_on_every_channel_of_a_colour_image() {
        let mut reference = Image::new(W, 3, 3);
        let mut sharpened = Image::new(W, 3, 3);
        for (i, px) in reference.data.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            px.fill(limb(i as u32 % W));
        }
        for (i, px) in sharpened.data.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            px.fill(ringing(i as u32 % W));
        }
        let out = deringing(&sharpened, &reference, 1.0, 3);
        let at = (W + 10) as usize * 3;
        assert_eq!(&out.data[at..at + 3], &[0.05, 0.05, 0.05]);
    }

    // --- Denoise --------------------------------------------------------------------------------

    fn noisy_flat(level: f32, amplitude: f32) -> Image {
        let mut image = Image::new(W, 16, 1);
        for (i, v) in image.data.iter_mut().enumerate() {
            *v = level + amplitude * noise(i);
        }
        image
    }

    #[test]
    fn the_noisy_test_images_without_an_object_are_measured_on_the_whole_image() {
        // The tests below speak of the noise of the whole image; the probe must not take a brightness-cut part of
        // the noise for an object, or the measured noise level is biased and the tests check that bias.
        let mut images = vec![
            noisy_flat(0.5, 0.08),
            noisy_channels(96, 96, &[0.02, 0.08, 0.2]),
        ];
        images.extend([0.07, 0.15, 0.4].map(|a| striped(a).1));
        images.push(blobs());
        let cut: Vec<(usize, usize)> = images
            .iter()
            .enumerate()
            .map(|(k, image)| (k, Probe::new(image).len()))
            .filter(|&(k, len)| len != images[k].width as usize * images[k].height as usize)
            .collect();
        assert!(cut.is_empty(), "image and pixels measured: {cut:?}");
        // With the weakest noise the stripes lie almost six noise levels apart: the brighter stripes are an object of
        // their own and are measured as a whole (at least 98 % of their pixels, none of the darker ones), not cut
        // through their noise.
        let upper_stripes = 160 * 96 / 2;
        let measured = Probe::new(&striped(0.03).1).len();
        assert!(
            (upper_stripes * 98 / 100..=upper_stripes).contains(&measured),
            "{measured} of {upper_stripes}"
        );
    }

    #[test]
    fn denoise_at_zero_returns_the_image_bit_exact() {
        let image = noisy_flat(0.5, 0.1);
        assert_eq!(denoise(&image, 0.0), image);
    }

    #[test]
    fn denoise_reduces_noise_in_a_flat_area() {
        let image = noisy_flat(0.5, 0.08);
        let out = denoise(&image, 1.0);
        assert!(
            std_dev(&out.data) < 0.6 * std_dev(&image.data),
            "{} against {}",
            std_dev(&out.data),
            std_dev(&image.data)
        );
    }

    #[test]
    fn denoise_removes_more_noise_with_more_strength() {
        let image = noisy_flat(0.5, 0.08);
        let deviations: Vec<f32> = [0.0, 0.25, 0.5, 1.0]
            .map(|s| std_dev(&denoise(&image, s).data))
            .to_vec();
        for pair in deviations.windows(2) {
            assert!(pair[1] < pair[0], "{deviations:?}");
        }
    }

    #[test]
    fn denoise_keeps_a_strong_edge() {
        let image = columns(8, limb);
        let out = denoise(&image, 1.0);
        for (a, b) in out.data.iter().zip(&image.data) {
            assert!((a - b).abs() < 0.01, "{a} against {b}");
        }
    }

    #[test]
    fn denoise_leaves_a_flat_image_flat() {
        let image = columns(8, |_| 0.37);
        for (a, b) in denoise(&image, 1.0).data.iter().zip(&image.data) {
            assert!((a - b).abs() < 1e-6);
        }
    }

    /// The strength the help recommends as a start value.
    const RECOMMENDED: f32 = 0.4;

    /// Plateaus of 0.45 and 0.50 in stripes 16 columns wide (contrast 0.05), about the width of a faint cloud band on a
    /// small planet; the image is 160 x 96.
    fn stripes(x: usize) -> f32 {
        if (x / 16).is_multiple_of(2) {
            0.45
        } else {
            0.5
        }
    }

    /// Mean of the columns of stripe `stripe` that lie at least 4 columns from its edges, in the middle rows.
    fn plateau(image: &Image, stripe: usize) -> f32 {
        let mut values = Vec::new();
        for y in 16..80 {
            for x in stripe * 16 + 4..stripe * 16 + 12 {
                values.push(image.data[y * 160 + x]);
            }
        }
        values.iter().sum::<f32>() / values.len() as f32
    }

    /// Mean contrast between neighbouring stripes in the middle of the image.
    fn stripe_contrast(image: &Image) -> f32 {
        (1..8)
            .map(|k| (plateau(image, k) - plateau(image, k + 1)).abs())
            .sum::<f32>()
            / 7.0
    }

    /// `stripes` with noise of `amplitude` (peak to peak) added, and the clean image.
    fn striped(amplitude: f32) -> (Image, Image) {
        let mut clean = Image::new(160, 96, 1);
        for (i, v) in clean.data.iter_mut().enumerate() {
            *v = stripes(i % 160);
        }
        let mut noisy = clean.clone();
        for (i, v) in noisy.data.iter_mut().enumerate() {
            *v += amplitude * noise(i);
        }
        (clean, noisy)
    }

    /// Standard deviation of `image - clean` in the middle of the image, away from the border and from the edges of the
    /// stripes (four columns on each side), so what is measured is noise and not the softening of an edge.
    fn error_of(image: &Image, clean: &Image) -> f32 {
        let w = image.width as usize;
        let diff: Vec<f32> = (16..image.height as usize - 16)
            .flat_map(|y| (16..w - 16).map(move |x| (y, x)))
            .filter(|(_, x)| (4..12).contains(&(x % 16)))
            .map(|(y, x)| image.data[y * w + x] - clean.data[y * w + x])
            .collect();
        std_dev(&diff)
    }

    #[test]
    fn denoise_removes_half_the_noise_of_a_weak_pattern_and_keeps_its_contrast() {
        // Noise of 0.02 (standard deviation) on stripes of contrast 0.05: the stripes are only 2.5 noise levels high.
        let (clean, noisy) = striped(0.07);
        let out = denoise(&noisy, RECOMMENDED);
        let before = error_of(&noisy, &clean);
        let after = error_of(&out, &clean);
        assert!(after <= 0.5 * before, "{after} left of {before}");
        // The contrast is the difference of the plateaus, measured four columns away from the edges.
        let contrast = stripe_contrast(&out);
        assert!(contrast >= 0.9 * 0.05, "contrast {contrast} of 0.05");
    }

    /// Uniform white noise smoothed twice: blobs a few pixels across with a spread of 0.02 around 0.5, 96 x 96. Smoothing
    /// makes the noise almost normal, so the probe measures it on the whole image.
    fn blobs() -> Image {
        let mut blobs = Image::new(96, 96, 1);
        for (i, v) in blobs.data.iter_mut().enumerate() {
            *v = uniform(i);
        }
        for _ in 0..2 {
            let src = blobs.data.clone();
            for y in 0..96usize {
                for x in 0..96usize {
                    let at = |dx: isize, dy: isize| {
                        let xx = (x as isize + dx).clamp(0, 95) as usize;
                        let yy = (y as isize + dy).clamp(0, 95) as usize;
                        src[yy * 96 + xx]
                    };
                    blobs.data[y * 96 + x] = 0.25 * at(-1, 0) + 0.5 * at(0, 0) + 0.25 * at(1, 0);
                    blobs.data[y * 96 + x] =
                        0.25 * at(0, -1) + 0.5 * blobs.data[y * 96 + x] + 0.25 * at(0, 1);
                }
            }
        }
        let level = 0.02 / std_dev(&blobs.data);
        let mut image = Image::new(96, 96, 1);
        for (v, b) in image.data.iter_mut().zip(&blobs.data) {
            *v = 0.5 + level * b;
        }
        image
    }

    #[test]
    fn denoise_reaches_noise_that_is_several_pixels_wide() {
        // Blobs a few pixels across, which no 5 x 5 window can average out. The share left lies between 0.66 and 0.70
        // over twenty patterns of this kind and between 0.68 and 0.74 when the noise before smoothing is normal
        // (docs/wavelets.md); the bound holds for this pattern, not for every one.
        let image = blobs();
        let mut flat = image.clone();
        flat.data.fill(0.5);
        let out = denoise(&image, RECOMMENDED);
        let before = error_of(&image, &flat);
        let after = error_of(&out, &flat);
        assert!(after <= 0.7 * before, "{after} left of {before}");
    }

    #[test]
    fn denoise_acts_the_same_on_weak_and_strong_noise() {
        // The strength is a multiple of the noise of the image, not a fixed brightness difference.
        let mut ratios = Vec::new();
        for amplitude in [0.03, 0.15, 0.4] {
            let (clean, noisy) = striped(amplitude);
            let out = denoise(&noisy, RECOMMENDED);
            let (before, after) = (error_of(&noisy, &clean), error_of(&out, &clean));
            assert!(
                after <= 0.6 * before,
                "amplitude {amplitude}: {after} of {before}"
            );
            ratios.push(after / before);
        }
        // The share of the noise that is left is about the same for all three amplitudes, not only below the bound.
        let (lowest, highest) = ratios
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &r| (lo.min(r), hi.max(r)));
        assert!(
            highest - lowest <= 0.1,
            "share of the noise left, weak to strong: {ratios:?}"
        );
    }

    #[test]
    fn denoise_measures_the_noise_on_the_planet_not_on_the_sky() {
        // A disc with noise on a sky without any: judged from the whole image the noise level would be zero.
        let mut image = Image::new(96, 96, 1);
        let mut flat = image.clone();
        for y in 0..96usize {
            for x in 0..96usize {
                let (dx, dy) = (x as f32 - 47.5, y as f32 - 47.5);
                let on_disc = (dx * dx + dy * dy).sqrt() < 28.0;
                let i = y * 96 + x;
                flat.data[i] = if on_disc { 0.6 } else { 0.05 };
                image.data[i] = flat.data[i] + if on_disc { 0.07 * noise(i) } else { 0.0 };
            }
        }
        let out = denoise(&image, RECOMMENDED);
        let error_inside = |im: &Image| {
            let diff: Vec<f32> = (0..96usize * 96)
                .filter(|i| {
                    let (dx, dy) = ((i % 96) as f32 - 47.5, (i / 96) as f32 - 47.5);
                    (dx * dx + dy * dy).sqrt() < 20.0
                })
                .map(|i| im.data[i] - flat.data[i])
                .collect();
            std_dev(&diff)
        };
        assert!(error_inside(&out) <= 0.5 * error_inside(&image));
    }

    /// A vertical edge between a sky of 0.2 and a planet of 0.6 (contrast 0.4) at column 64 of 96, 64 rows, with noise of
    /// `amplitude` (peak to peak) on top; the clean edge comes along. The planet is the smaller part, so the sky is the median.
    fn edge_with_noise(amplitude: f32) -> (Image, Image) {
        let mut clean = Image::new(96, 64, 1);
        for (i, v) in clean.data.iter_mut().enumerate() {
            *v = if i % 96 < 64 { 0.2 } else { 0.6 };
        }
        let mut noisy = clean.clone();
        for (i, v) in noisy.data.iter_mut().enumerate() {
            *v += amplitude * noise(i);
        }
        (clean, noisy)
    }

    /// Mean over the rows 8..56 of every column: the profile across the edge, with the noise averaged down by the 48 rows.
    fn profile(image: &Image) -> Vec<f32> {
        (0..96)
            .map(|x| (8..56).map(|y| image.data[y * 96 + x]).sum::<f32>() / 48.0)
            .collect()
    }

    /// Distance in columns between the 10 % and the 90 % point of the rise from `low` to `high`, interpolated linearly.
    fn rise_width(profile: &[f32], low: f32, high: f32) -> f32 {
        let at = |level: f32| {
            let target = low + level * (high - low);
            let k = (1..profile.len())
                .find(|&k| profile[k - 1] < target && profile[k] >= target)
                .expect("the profile crosses the level");
            k as f32 - 1.0 + (target - profile[k - 1]) / (profile[k] - profile[k - 1])
        };
        at(0.9) - at(0.1)
    }

    /// Standard deviation of `image - clean` over the rows 8..56 and the columns `from..to`.
    fn error_in_columns(image: &Image, clean: &Image, from: usize, to: usize) -> f32 {
        let diff: Vec<f32> = (8..56)
            .flat_map(|y| (from..to).map(move |x| y * 96 + x))
            .map(|i| image.data[i] - clean.data[i])
            .collect();
        std_dev(&diff)
    }

    #[test]
    fn denoise_keeps_the_profile_of_a_strong_edge_in_noise_and_lowers_the_noise_on_both_sides() {
        // Noise of 0.012 (standard deviation) next to an edge of 0.4: 35 noise levels high.
        let (clean, noisy) = edge_with_noise(0.04);
        // The clean edge rises within a single column: from 0.2 to 0.6 between column 63 and 64.
        let clean_width = rise_width(&profile(&clean), 0.2, 0.6);
        assert!((clean_width - 0.8).abs() < 1e-4, "{clean_width}");
        for strength in [RECOMMENDED, 1.0] {
            let out = denoise(&noisy, strength);
            let p = profile(&out);
            // The step across the edge (three columns on each side) is still 0.4, to within a tenth.
            let step = (p[64..67].iter().sum::<f32>() - p[61..64].iter().sum::<f32>()) / 3.0;
            assert!(
                (step - 0.4).abs() <= 0.04,
                "strength {strength}: step {step} of 0.4"
            );
            // The rise is at most one column wider than that of the clean edge.
            let width = rise_width(&p, 0.2, 0.6);
            assert!(
                width <= clean_width + 1.0,
                "strength {strength}: rise over {width} columns, clean {clean_width}"
            );
            // The noise on both sides, more than eight columns from the edge, goes down.
            for (side, from, to) in [("sky", 8, 52), ("planet", 76, 88)] {
                let before = error_in_columns(&noisy, &clean, from, to);
                let after = error_in_columns(&out, &clean, from, to);
                assert!(
                    after <= 0.7 * before,
                    "strength {strength}, {side}: {after} left of {before}"
                );
            }
        }
    }

    /// `width` x `height` image with `channels` channels and noise of `amplitude` per channel (a different pattern in each).
    fn noisy_channels(width: u32, height: u32, amplitudes: &[f32]) -> Image {
        let mut image = Image::new(width, height, amplitudes.len() as u8);
        for (i, px) in image.data.chunks_mut(amplitudes.len()).enumerate() {
            for (c, v) in px.iter_mut().enumerate() {
                *v = 0.5 + amplitudes[c] * noise(i + c * 1_000_003);
            }
        }
        image
    }

    /// Standard deviation of channel `c` of an image.
    fn channel_std_dev(image: &Image, c: usize) -> f32 {
        let plane: Vec<f32> = image
            .data
            .chunks(usize::from(image.channels))
            .map(|px| px[c])
            .collect();
        std_dev(&plane)
    }

    #[test]
    fn denoise_takes_the_noise_level_of_every_colour_channel_on_its_own() {
        // Red hardly noisy, green with four times, blue with ten times its noise.
        let image = noisy_channels(96, 96, &[0.02, 0.08, 0.2]);
        let out = denoise(&image, RECOMMENDED);
        let ratios: Vec<f32> = (0..3)
            .map(|c| channel_std_dev(&out, c) / channel_std_dev(&image, c))
            .collect();
        // Every channel loses its own share of the noise: the same share for all, none left untouched.
        for (c, r) in ratios.iter().enumerate() {
            assert!(*r <= 0.5, "channel {c} keeps {r} of its noise: {ratios:?}");
        }
        let (lowest, highest) = ratios
            .iter()
            .fold((f32::MAX, f32::MIN), |(lo, hi), &r| (lo.min(r), hi.max(r)));
        assert!(
            highest - lowest <= 0.1,
            "share of the noise left per channel: {ratios:?}"
        );
    }

    #[test]
    fn denoise_survives_images_of_a_few_pixels() {
        // Smaller than the tap spacing of the coarsest scale (4 pixels, reach 8): no panic, finite values, same shape.
        for (w, h, c) in [
            (1u32, 1u32, 1u8),
            (1, 1, 3),
            (2, 5, 1),
            (2, 5, 3),
            (1, 7, 1),
            (7, 1, 3),
            (1, 64, 1),
            (64, 1, 1),
        ] {
            let image = noisy_channels(w, h, &vec![0.1; usize::from(c)]);
            let out = denoise(&image, 1.0);
            assert_eq!(
                (out.width, out.height, out.channels, out.data.len()),
                (w, h, c, image.data.len()),
                "{w} x {h} x {c}"
            );
            assert!(
                out.data.iter().all(|v| v.is_finite()),
                "{w} x {h} x {c}: {:?}",
                out.data
            );
        }
    }

    #[test]
    fn denoise_leaves_a_noise_free_image_with_structure_as_it_is() {
        // Stripes plus a slow ramp, no noise at all: the level is zero, so nothing may be taken away.
        let mut image = Image::new(160, 96, 1);
        for (i, v) in image.data.iter_mut().enumerate() {
            *v = stripes(i % 160) + 0.0005 * (i / 160) as f32;
        }
        let out = denoise(&image, 1.0);
        for (i, (a, b)) in out.data.iter().zip(&image.data).enumerate() {
            assert!((a - b).abs() <= 1e-6, "sample {i}: {a} against {b}");
        }
    }

    // --- Mask -----------------------------------------------------------------------------------

    fn settings(threshold: f32, feather: f32, invert: bool) -> MaskSettings {
        MaskSettings {
            enabled: true,
            threshold,
            feather,
            invert,
        }
    }

    #[test]
    fn a_threshold_of_zero_selects_everything_and_the_top_of_the_scale_nothing() {
        let reference = columns(6, limb);
        assert!(
            mask(&reference, &settings(0.0, 0.0, false))
                .iter()
                .all(|&m| m == 1.0)
        );
        assert!(
            mask(&reference, &settings(255.0, 0.0, false))
                .iter()
                .all(|&m| m == 0.0)
        );
        // The same with a soft edge: a uniform mask stays exactly 0 or 1.
        assert!(
            mask(&reference, &settings(0.0, 7.0, false))
                .iter()
                .all(|&m| m == 1.0)
        );
        assert!(
            mask(&reference, &settings(255.0, 7.0, false))
                .iter()
                .all(|&m| m == 0.0)
        );
    }

    #[test]
    fn a_hard_mask_follows_the_threshold_and_invert_turns_it_around() {
        // 0.05 is 12.75 on the 0..255 scale, 0.8 is 204.
        let reference = columns(4, limb);
        let m = mask(&reference, &settings(100.0, 0.0, false));
        let inverted = mask(&reference, &settings(100.0, 0.0, true));
        for (i, (&a, &b)) in m.iter().zip(&inverted).enumerate() {
            let planet = i as u32 % W >= 12;
            assert_eq!(a, if planet { 1.0 } else { 0.0 }, "pixel {i}");
            assert_eq!(b, 1.0 - a, "pixel {i}");
        }
    }

    #[test]
    fn the_mask_is_made_from_the_brightness_of_a_colour_image() {
        let mut reference = Image::new(2, 1, 3);
        reference
            .data
            .copy_from_slice(&[0.9, 0.9, 0.9, 0.1, 0.1, 0.1]);
        assert_eq!(
            mask(&reference, &settings(128.0, 0.0, false)),
            vec![1.0, 0.0]
        );
    }

    #[test]
    fn feathering_makes_the_edge_rise_steadily_and_wider_with_the_radius() {
        let reference = columns(9, limb);
        let mut widths = Vec::new();
        for feather in [1.0, 3.0, 6.0, 12.0] {
            let m = mask(&reference, &settings(100.0, feather, false));
            // The middle row, from the sky to the planet.
            let row = &m[(4 * W) as usize..(5 * W) as usize];
            for pair in row.windows(2) {
                assert!(pair[1] >= pair[0], "feather {feather}: {row:?}");
            }
            assert!(row.iter().all(|m| (0.0..=1.0).contains(m)));
            widths.push(row.iter().filter(|&&m| m > 0.0 && m < 1.0).count());
        }
        assert!(widths[0] > 0, "{widths:?}");
        for pair in widths.windows(2) {
            assert!(pair[1] >= pair[0], "{widths:?}");
        }
        assert!(widths[3] > widths[0], "{widths:?}");
    }

    #[test]
    fn a_soft_edge_is_half_way_at_the_threshold_line() {
        let reference = columns(9, limb);
        let m = mask(&reference, &settings(100.0, 4.0, false));
        let row = &m[(4 * W) as usize..(5 * W) as usize];
        assert!(row[11] > 0.25 && row[11] < 0.5, "{}", row[11]);
        assert!(row[12] > 0.5 && row[12] < 0.75, "{}", row[12]);
    }

    #[test]
    fn blending_by_a_mask_of_zero_and_one_gives_exactly_one_of_the_two_images() {
        let reference = columns(4, limb);
        let sharpened = columns(4, ringing);
        let ones = vec![1.0; (W * 4) as usize];
        let zeros = vec![0.0; (W * 4) as usize];
        assert_eq!(blend_by_mask(&sharpened, &reference, &ones), sharpened);
        assert_eq!(blend_by_mask(&sharpened, &reference, &zeros), reference);
        let halves = vec![0.5; (W * 4) as usize];
        let mixed = blend_by_mask(&sharpened, &reference, &halves);
        let i = 10;
        assert!((mixed.data[i] - (reference.data[i] + sharpened.data[i]) / 2.0).abs() < 1e-6);
    }

    #[test]
    fn the_overlay_leaves_what_the_mask_does_not_cover_and_tints_the_rest() {
        let image = columns(2, |_| 0.5);
        let overlay = mask_overlay(&image, &[0.0, 1.0, 0.0, 1.0].repeat(12));
        assert_eq!(overlay.channels, 3);
        assert_eq!(&overlay.data[0..3], &[0.5, 0.5, 0.5]);
        let tinted = &overlay.data[3..6];
        assert!(
            tinted[2] > tinted[1] && tinted[1] > tinted[0],
            "blue on top of gray: {tinted:?}"
        );
    }

    // --- All together ---------------------------------------------------------------------------

    #[test]
    fn default_settings_return_the_sharpened_image_bit_exact() {
        let reference = columns(5, limb);
        let sharpened = columns(5, ringing);
        assert_eq!(
            refine(&sharpened, Some(&reference), &RefineSettings::default()),
            sharpened
        );
    }

    #[test]
    fn the_mask_keeps_the_stack_where_it_does_not_apply() {
        let reference = columns(5, limb);
        let sharpened = columns(5, ringing);
        let settings = RefineSettings {
            mask: settings(100.0, 0.0, false),
            ..RefineSettings::default()
        };
        let out = refine(&sharpened, Some(&reference), &settings);
        for i in 0..out.data.len() {
            let planet = i as u32 % W >= 12;
            assert_eq!(
                out.data[i],
                if planet {
                    sharpened.data[i]
                } else {
                    reference.data[i]
                }
            );
        }
    }

    #[test]
    fn without_a_matching_reference_only_denoise_runs() {
        let sharpened = noisy_flat(0.5, 0.08);
        let settings = RefineSettings {
            denoise: 100.0,
            deringing: 100.0,
            mask: settings(100.0, 0.0, false),
            ..RefineSettings::default()
        };
        let alone = refine(&sharpened, None, &settings);
        assert_eq!(alone, denoise(&sharpened, 1.0));
        let other_size = Image::new(3, 3, 1);
        assert_eq!(refine(&sharpened, Some(&other_size), &settings), alone);
    }

    #[test]
    fn a_gray_stack_is_the_reference_of_the_colour_image_made_from_it() {
        // The window holds every image as RGB, also the one of a gray recording.
        let reference = columns(5, limb);
        let mut sharpened = Image::new(W, 5, 3);
        for (i, px) in sharpened.data.as_chunks_mut::<3>().0.iter_mut().enumerate() {
            px.fill(ringing(i as u32 % W));
        }
        let settings = RefineSettings {
            mask: settings(100.0, 0.0, false),
            ..RefineSettings::default()
        };
        let out = refine(&sharpened, Some(&reference), &settings);
        assert_eq!(out.channels, 3);
        // Column 10 is the dip of the sharpened image, in the sky: the mask puts the stack back.
        assert_eq!(
            &out.data[30..33],
            &[0.05, 0.05, 0.05],
            "the sky is the stack"
        );
        let planet = 13 * 3;
        assert_eq!(&out.data[planet..planet + 3], &[0.9, 0.9, 0.9]);
    }

    #[test]
    fn the_steps_run_in_the_order_deringing_denoise_mask() {
        let reference = columns(6, limb);
        let sharpened = columns(6, ringing);
        let settings = RefineSettings {
            denoise: 60.0,
            deringing: 100.0,
            deringing_radius: 3,
            mask: settings(100.0, 2.0, false),
        };
        let expected = blend_by_mask(
            &denoise(&deringing(&sharpened, &reference, 1.0, 3), 0.6),
            &reference,
            &mask(&reference, &settings.mask),
        );
        assert_eq!(refine(&sharpened, Some(&reference), &settings), expected);
    }
}
