//! The noise level that *Denoise* works against (`docs/wavelets.md`, section "Noise level").
//!
//! A planet picture is mostly sky, and the noise there is a fraction of the noise on the planet. The level of a
//! layer is therefore measured only on the pixels of the object, found from the brightness of the image. Where no
//! object can be told apart, the whole image counts.

use crate::Image;
use rayon::prelude::*;

/// Largest number of pixels per channel used to estimate the noise of a layer.
const NOISE_SAMPLES: usize = 65_536;
/// Converts the median absolute deviation of normally distributed values to their standard deviation.
const MAD_TO_SIGMA: f32 = 1.4826;
/// A pixel belongs to the object when its brightness lies above the sky by this share of the way to the brightest pixels.
const OBJECT_LEVEL: f32 = 0.10;
/// Share of the pixels that is darker than what counts as the brightest: single hot pixels do not set the scale.
const PEAK_PERCENTILE: f32 = 0.999;
/// Fewest pixels an object must cover; with less the whole image is used.
const MIN_OBJECT_PIXELS: usize = 256;
/// Smallest difference between sky and brightest pixels that counts as an object at all.
const MIN_CONTRAST: f32 = 1e-5;
/// The brightest pixels must lie above the sky by more than this many times the noise of the sky to count as an object.
/// Normally distributed noise alone reaches about 3.1 times its spread at the peak percentile; without an object
/// (or with one too small to reach the percentile) the peak is only the top of that noise.
const MIN_CONTRAST_IN_SKY_NOISES: f32 = 5.0;
/// The guard above only applies where the peak is at least this many sky noises above the sky, the least that noise
/// alone reaches at the peak percentile. A peak closer to the median than that is no noise: the median lies on an object
/// that fills more than half of the image, so there is no sky and the "noise of the sky" is the spread of the object.
const MIN_NOISE_PEAK_IN_SKY_NOISES: f32 = 2.0;

/// The pixels a layer's noise is measured on, a fixed selection of at most [`NOISE_SAMPLES`] of them.
pub struct Probe {
    pixels: Vec<u32>,
}

impl Probe {
    /// Picks the pixels of the object in `image` (the *working* image the layers are built from), or of the whole
    /// image when there is no object or it is too small.
    ///
    /// The object is every pixel whose brightness (mean of the channels) lies more than [`OBJECT_LEVEL`] of the way from
    /// the sky (median brightness) to the brightest pixels (99.9th percentile). The brightest pixels must lie well above
    /// the noise of the sky, or there is no object to speak of. That guard needs a real sky: an object that fills more
    /// than half of the image (a moon) puts the median on itself, and is then measured on its brighter half.
    pub fn new(image: &Image) -> Self {
        let channels = usize::from(image.channels).max(1);
        let pixels = image.width as usize * image.height as usize;
        let brightness = |i: usize| -> f32 {
            image.data[i * channels..(i + 1) * channels]
                .iter()
                .sum::<f32>()
                / channels as f32
        };
        // An odd stride avoids always hitting the same column of the image.
        let every = |count: usize| (count / NOISE_SAMPLES).max(1) | 1;
        let whole = || Self {
            pixels: (0..pixels)
                .step_by(every(pixels))
                .map(|i| i as u32)
                .collect(),
        };
        if pixels == 0 {
            return whole();
        }

        let mut samples: Vec<f32> = (0..pixels).step_by(every(pixels)).map(brightness).collect();
        samples.sort_unstable_by(f32::total_cmp);
        let sky = samples[samples.len() / 2];
        let peak = samples[((samples.len() - 1) as f32 * PEAK_PERCENTILE) as usize];
        // Noise of the sky, from the darker half of the pixels (an object smaller than half of the image only adds to
        // the brighter half): the median distance below the sky is the lower quartile's, and 1.4826 times it is the
        // spread of normal noise. With a larger object the median lies on the object and this is its brightness spread.
        let sky_noise = MAD_TO_SIGMA * (sky - samples[samples.len() / 4]);
        let contrast = peak - sky;
        // The peak is only the top of the sky noise when it lies within the range that noise reaches. Below it there is
        // no sky (see MIN_NOISE_PEAK_IN_SKY_NOISES), above it an object.
        let only_noise = (MIN_NOISE_PEAK_IN_SKY_NOISES * sky_noise
            ..=MIN_CONTRAST_IN_SKY_NOISES * sky_noise)
            .contains(&contrast);
        if contrast <= MIN_CONTRAST || only_noise {
            return whole();
        }

        let threshold = sky + OBJECT_LEVEL * (peak - sky);
        let object: Vec<u32> = (0..pixels)
            .into_par_iter()
            .filter(|&i| brightness(i) > threshold)
            .map(|i| i as u32)
            .collect();
        if object.len() < MIN_OBJECT_PIXELS {
            return whole();
        }
        let step = every(object.len());
        Self {
            pixels: object.into_iter().step_by(step).collect(),
        }
    }

    /// Noise level of a layer per channel: the robust standard deviation (median absolute deviation) of its samples
    /// on the selected pixels.
    pub fn sigma(&self, layer: &[f32], channels: usize) -> Vec<f32> {
        (0..channels)
            .map(|c| {
                let mut samples: Vec<f32> = self
                    .pixels
                    .iter()
                    .map(|&i| layer[i as usize * channels + c].abs())
                    .collect();
                if samples.is_empty() {
                    return 0.0;
                }
                let mid = samples.len() / 2;
                let (_, median, _) = samples.select_nth_unstable_by(mid, f32::total_cmp);
                *median * MAD_TO_SIGMA
            })
            .collect()
    }

    /// How many pixels the level is measured on.
    pub fn len(&self) -> usize {
        self.pixels.len()
    }

    pub fn is_empty(&self) -> bool {
        self.pixels.is_empty()
    }
}

/// The noise level of the first layers of an image, per layer and channel. Made once for the whole image, so that
/// *Do All* and the preview of an area of it use the same level.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct NoiseLevels {
    sigma: Vec<Vec<f32>>,
}

impl NoiseLevels {
    pub(super) fn new(sigma: Vec<Vec<f32>>) -> Self {
        Self { sigma }
    }

    /// Number of layers the levels are known for.
    pub fn layers(&self) -> usize {
        self.sigma.len()
    }

    /// The level of layer `layer` per channel, if it was measured.
    pub fn of(&self, layer: usize) -> Option<&[f32]> {
        self.sigma.get(layer).map(Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mono(width: u32, height: u32, value: impl Fn(usize, usize) -> f32) -> Image {
        let mut img = Image::new(width, height, 1);
        for y in 0..height as usize {
            for x in 0..width as usize {
                img.data[y * width as usize + x] = value(x, y);
            }
        }
        img
    }

    #[test]
    fn the_level_is_the_spread_of_the_samples() {
        // Alternating +-0.5 has a median absolute value of 0.5.
        let flat = mono(40, 25, |_, _| 0.3);
        let layer: Vec<f32> = (0..1000)
            .map(|i| if i % 2 == 0 { 0.5 } else { -0.5 })
            .collect();
        let sigma = Probe::new(&flat).sigma(&layer, 1);
        assert!((sigma[0] - 0.5 * MAD_TO_SIGMA).abs() < 1e-6);
    }

    #[test]
    fn a_flat_image_is_measured_everywhere() {
        let flat = mono(40, 25, |_, _| 0.3);
        assert_eq!(Probe::new(&flat).len(), 1000);
    }

    #[test]
    fn the_object_is_the_bright_part_on_a_dark_sky() {
        // A 20 x 20 square of 0.8 on a sky of 0.05 in an image of 100 x 100 (4 % of it).
        let img = mono(100, 100, |x, y| {
            if (40..60).contains(&x) && (40..60).contains(&y) {
                0.8
            } else {
                0.05
            }
        });
        let probe = Probe::new(&img);
        assert_eq!(probe.len(), 400);
        // Each selected pixel lies inside the square.
        assert!(probe.pixels.iter().all(|&i| {
            let (x, y) = (i as usize % 100, i as usize / 100);
            (40..60).contains(&x) && (40..60).contains(&y)
        }));
    }

    #[test]
    fn a_dot_too_small_to_be_an_object_leaves_the_whole_image_in_use() {
        let img = mono(100, 100, |x, y| if x < 5 && y < 5 { 0.9 } else { 0.1 });
        assert_eq!(Probe::new(&img).len(), 10_000);
    }

    /// Pseudo random value in -0.5..0.5, always the same for the same input.
    fn hashed(i: usize) -> f32 {
        let mut x = (i as u32).wrapping_mul(2_654_435_761).wrapping_add(12_345);
        x ^= x >> 15;
        x = x.wrapping_mul(2_246_822_519);
        x ^= x >> 13;
        x = x.wrapping_mul(3_266_489_917);
        x ^= x >> 16;
        (x % 100_000) as f32 / 100_000.0 - 0.5
    }

    /// Roughly normal noise with a standard deviation of `sigma` (twelve uniform values have a variance of 1).
    fn gaussian(i: usize, sigma: f32) -> f32 {
        sigma * (0..12).map(|k| hashed(i * 12 + k)).sum::<f32>()
    }

    /// Whether a selection holds about as many pixels below the median brightness as above it, as a selection of the
    /// whole image does; one that only took the upper flank of the sky noise holds almost none below.
    fn is_spread_over_the_sky(img: &Image, probe: &Probe) -> bool {
        let mut sorted = img.data.clone();
        sorted.sort_unstable_by(f32::total_cmp);
        let median = sorted[sorted.len() / 2];
        let below = probe
            .pixels
            .iter()
            .filter(|&&i| img.data[i as usize] < median)
            .count();
        let share = below as f32 / probe.len() as f32;
        (0.4..0.6).contains(&share)
    }

    #[test]
    fn a_tiny_disc_on_a_noisy_sky_does_not_pick_the_upper_flank_of_the_sky_noise() {
        // 400 x 400 pixels, a disc of radius 6 (113 pixels, 0.07 %, fewer than the 0.1 % above the peak percentile)
        // far above a sky of 0.05 with a noise of 0.01. The disc is too small to be told apart, so the whole image counts.
        let img = mono(400, 400, |x, y| {
            let sky = 0.05 + gaussian(y * 400 + x, 0.01);
            let (dx, dy) = (x as f32 - 200.0, y as f32 - 200.0);
            if dx * dx + dy * dy <= 36.0 { 0.8 } else { sky }
        });
        let probe = Probe::new(&img);
        assert!(is_spread_over_the_sky(&img, &probe));
    }

    #[test]
    fn an_image_of_sky_noise_alone_is_measured_everywhere() {
        let img = mono(300, 300, |x, y| 0.05 + gaussian(y * 300 + x, 0.01));
        let probe = Probe::new(&img);
        assert!(is_spread_over_the_sky(&img, &probe));
    }

    #[test]
    fn a_disc_on_a_noisy_sky_is_still_found() {
        // 200 x 200 pixels, a disc of radius 20 (1257 pixels, 3 %) of 0.8 on a sky of 0.05 with a noise of 0.01 on both.
        let img = mono(200, 200, |x, y| {
            let (dx, dy) = (x as f32 - 100.0, y as f32 - 100.0);
            let on_disc = dx * dx + dy * dy <= 400.0;
            let base = if on_disc { 0.8 } else { 0.05 };
            base + gaussian(y * 200 + x, 0.01)
        });
        let probe = Probe::new(&img);
        assert!(probe.len() > 1000);
        assert!(probe.pixels.iter().all(|&i| {
            let (dx, dy) = (
                (i as usize % 200) as f32 - 100.0,
                (i as usize / 200) as f32 - 100.0,
            );
            dx * dx + dy * dy <= 400.0
        }));
    }

    #[test]
    fn a_disc_covering_two_thirds_of_the_image_is_measured_on_its_bright_part() {
        // 100 x 100 pixels, a limb darkened disc of radius 45.5 (6500 pixels, 65 %) from 0.8 in the centre to 0.4 at the
        // rim on a sky of 0.05. The median lies on the disc, so its brightness spread is no sky noise and the guard against
        // tiny objects must not apply: the brighter part of the disc is measured, not the whole image.
        let on_disc = |x: usize, y: usize| {
            let (dx, dy) = (x as f32 - 49.5, y as f32 - 49.5);
            dx * dx + dy * dy <= 45.5 * 45.5
        };
        let img = mono(100, 100, |x, y| {
            let (dx, dy) = (x as f32 - 49.5, y as f32 - 49.5);
            if on_disc(x, y) {
                0.8 - 0.4 * (dx * dx + dy * dy) / (45.5 * 45.5)
            } else {
                0.05
            }
        });
        let disc = (0..100 * 100)
            .filter(|&i| on_disc(i % 100, i / 100))
            .count();
        assert!((6400..6600).contains(&disc));
        let probe = Probe::new(&img);
        // Every pixel lies on the disc, and the selection is its inner part (about 70 % of it), not the whole image.
        assert!(
            probe
                .pixels
                .iter()
                .all(|&i| on_disc(i as usize % 100, i as usize / 100))
        );
        assert!((disc / 2..disc * 9 / 10).contains(&probe.len()));
    }

    #[test]
    fn an_image_filled_by_a_brightness_gradient_is_measured_on_its_brighter_half() {
        // 100 x 100 pixels from 0.3 on the left to 0.8 on the right with a noise of 0.01: no sky at all, as with a moon
        // that fills the frame. The brighter half is measured, as the documentation says, not the whole image.
        let img = mono(100, 100, |x, y| {
            0.3 + 0.5 * x as f32 / 99.0 + gaussian(y * 100 + x, 0.01)
        });
        let probe = Probe::new(&img);
        assert!(probe.len() < 5000);
        assert!(probe.len() > 3500);
        assert!(probe.pixels.iter().all(|&i| i as usize % 100 >= 50));
    }

    #[test]
    fn an_empty_image_has_nothing_to_measure() {
        let probe = Probe::new(&Image::new(0, 0, 1));
        assert_eq!(probe.len(), 0);
        assert!(probe.is_empty());
        assert_eq!(probe.sigma(&[], 1), vec![0.0]);
    }

    #[test]
    fn a_few_hot_pixels_in_the_sky_do_not_move_the_object_off_the_disc() {
        // A disc of radius 30 (about 2830 pixels, 7 %) of 0.8 on a sky of 0.05, and ten hot pixels of 10 in the sky: fewer
        // than 0.1 % of the pixels, so they must not set the scale the object is found at.
        let hot = [
            (3, 4),
            (190, 7),
            (11, 150),
            (170, 170),
            (5, 100),
            (100, 3),
            (60, 190),
            (150, 40),
            (20, 60),
            (180, 120),
        ];
        let img = mono(200, 200, |x, y| {
            let (dx, dy) = (x as f32 - 100.0, y as f32 - 100.0);
            if hot.contains(&(x, y)) {
                10.0
            } else if dx * dx + dy * dy <= 900.0 {
                0.8
            } else {
                0.05
            }
        });
        let probe = Probe::new(&img);
        let on_disc = |i: u32| {
            let (dx, dy) = (
                (i as usize % 200) as f32 - 100.0,
                (i as usize / 200) as f32 - 100.0,
            );
            dx * dx + dy * dy <= 900.0
        };
        // The whole disc, and nothing of the sky but the hot pixels themselves.
        let disc = (0..200 * 200).filter(|&i| on_disc(i)).count();
        assert!(disc > 2800);
        assert_eq!(probe.pixels.iter().filter(|&&i| on_disc(i)).count(), disc);
        assert_eq!(
            probe.pixels.iter().filter(|&&i| !on_disc(i)).count(),
            hot.len()
        );
    }

    #[test]
    fn a_large_image_is_sampled_down() {
        let img = mono(1000, 800, |x, y| {
            if (x / 50 + y / 50) % 2 == 0 { 0.2 } else { 0.7 }
        });
        assert!(Probe::new(&img).len() <= NOISE_SAMPLES + 1);
    }

    #[test]
    fn colour_channels_get_their_own_level() {
        let mut img = Image::new(30, 30, 3);
        img.data.fill(0.5);
        let probe = Probe::new(&img);
        let layer: Vec<f32> = (0..30 * 30 * 3)
            .map(|i| if i % 3 == 0 { 0.2 } else { 0.0 })
            .collect();
        let sigma = probe.sigma(&layer, 3);
        assert!((sigma[0] - 0.2 * MAD_TO_SIGMA).abs() < 1e-6);
        assert_eq!(sigma[1], 0.0);
    }
}
