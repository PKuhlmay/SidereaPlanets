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

/// The pixels a layer's noise is measured on, a fixed selection of at most [`NOISE_SAMPLES`] of them.
pub struct Probe {
    pixels: Vec<u32>,
}

impl Probe {
    /// Picks the pixels of the object in `image` (the *working* image the layers are built from), or of the whole
    /// image when there is no object or it is too small.
    ///
    /// The object is every pixel whose brightness (mean of the channels) lies more than [`OBJECT_LEVEL`] of the way from
    /// the sky (median brightness) to the brightest pixels (99.9th percentile).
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
        if peak - sky <= MIN_CONTRAST {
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
