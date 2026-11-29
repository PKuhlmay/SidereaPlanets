//! Calibration of the frames before they are aligned and stacked: a darkframe is subtracted and the frames are divided by
//! a normalised flatfield (`docs/stacking.md`, "Darkframe und Flatfield").
//!
//! Samples are normalised to `0.0..=1.0`; a calibrated frame is clamped to that range again.

use crate::Image;
use std::fmt;

/// The lowest gain a pixel of the normalised flatfield may have. A pixel darker than a tenth of the mean (a dead pixel,
/// a dust shadow without light) would otherwise blow the frame up there; it divides by this value instead.
pub const FLAT_FLOOR: f32 = 0.1;

/// Why a calibration frame cannot be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CalibrationError {
    /// The calibration frame and the frame it is applied to differ in size or in number of channels.
    Mismatch {
        what: &'static str,
        have: (u32, u32, u8),
        want: (u32, u32, u8),
    },
    /// The flatfield has no light in it: its mean is zero in a channel, so there is nothing to normalise to.
    BlackFlat,
    /// A master frame is made of frames of different sizes.
    DifferentFrames,
}

impl fmt::Display for CalibrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Mismatch { what, have, want } => write!(
                f,
                "the {what} is {}×{} with {}, the recording is {}×{} with {}",
                have.0,
                have.1,
                channels_text(have.2),
                want.0,
                want.1,
                channels_text(want.2)
            ),
            Self::BlackFlat => write!(f, "the flatfield is black, it has no light to divide by"),
            Self::DifferentFrames => write!(f, "the frames differ in size or in color"),
        }
    }
}

impl std::error::Error for CalibrationError {}

fn channels_text(channels: u8) -> String {
    match channels {
        1 => "1 channel (gray)".to_owned(),
        3 => "3 channels (color)".to_owned(),
        n => format!("{n} channels"),
    }
}

/// Width, height and number of channels of an image.
pub fn layout(image: &Image) -> (u32, u32, u8) {
    (image.width, image.height, image.channels)
}

/// Whether `image` (named `what` in the message) has the size and channels `want`.
pub fn check_layout(
    what: &'static str,
    image: &Image,
    want: (u32, u32, u8),
) -> Result<(), CalibrationError> {
    if layout(image) == want {
        Ok(())
    } else {
        Err(CalibrationError::Mismatch {
            what,
            have: layout(image),
            want,
        })
    }
}

/// The mean of several frames of the same size, for a master darkframe or flatfield made of a video or a series of images.
#[derive(Debug, Default)]
pub struct Mean {
    sum: Vec<f64>,
    layout: Option<(u32, u32, u8)>,
    count: u32,
}

impl Mean {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a frame; it must have the size and channels of the first one.
    pub fn add(&mut self, frame: &Image) -> Result<(), CalibrationError> {
        match self.layout {
            None => {
                self.layout = Some(layout(frame));
                self.sum = vec![0.0; frame.data.len()];
            }
            Some(first) if first != layout(frame) => return Err(CalibrationError::DifferentFrames),
            Some(_) => {}
        }
        for (sum, &v) in self.sum.iter_mut().zip(&frame.data) {
            *sum += f64::from(v);
        }
        self.count += 1;
        Ok(())
    }

    /// The mean of the frames added; `None` if there were none.
    pub fn finish(self) -> Option<Image> {
        let (width, height, channels) = self.layout?;
        let n = f64::from(self.count);
        Some(Image {
            width,
            height,
            channels,
            data: self.sum.into_iter().map(|s| (s / n) as f32).collect(),
        })
    }
}

/// The flatfield as a gain per pixel: every channel divided by its own mean, so that the mean gain is 1 and the flat only
/// evens out the light, never the overall brightness. Gains below [`FLAT_FLOOR`] are raised to it. Dividing per channel also
/// takes a color cast of the light source out of the frames, which is the aim of a flatfield.
pub fn normalized_flat(flat: &Image) -> Result<Image, CalibrationError> {
    let stride = usize::from(flat.channels).max(1);
    let mut sums = vec![0.0f64; stride];
    for px in flat.data.chunks_exact(stride) {
        for (sum, &v) in sums.iter_mut().zip(px) {
            *sum += f64::from(v);
        }
    }
    let pixels = (flat.data.len() / stride).max(1) as f64;
    let means: Vec<f32> = sums.iter().map(|s| (s / pixels) as f32).collect();
    if means.iter().any(|&m| m <= 0.0) {
        return Err(CalibrationError::BlackFlat);
    }
    let mut gain = flat.clone();
    for px in gain.data.chunks_exact_mut(stride) {
        for (v, &mean) in px.iter_mut().zip(&means) {
            *v = (*v / mean).max(FLAT_FLOOR);
        }
    }
    Ok(gain)
}

/// What is applied to every frame that is read: the darkframe, then the flatfield.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Calibration {
    /// Subtracted from every frame (the master darkframe).
    pub dark: Option<Image>,
    /// The gain of the flatfield, see [`normalized_flat`]; every frame is divided by it.
    pub gain: Option<Image>,
}

impl Calibration {
    /// Nothing to apply.
    pub fn is_empty(&self) -> bool {
        self.dark.is_none() && self.gain.is_none()
    }

    /// `frame - dark`, cut off at 0, then divided by the gain of the flatfield, cut off at 1.
    pub fn calibrate(&self, mut frame: Image) -> Result<Image, CalibrationError> {
        for (what, other) in [("darkframe", &self.dark), ("flatfield", &self.gain)] {
            if let Some(other) = other {
                check_layout(what, other, layout(&frame))?;
            }
        }
        if let Some(dark) = &self.dark {
            for (v, &d) in frame.data.iter_mut().zip(&dark.data) {
                *v = (*v - d).max(0.0);
            }
        }
        if let Some(gain) = &self.gain {
            for (v, &g) in frame.data.iter_mut().zip(&gain.data) {
                *v = (*v / g).min(1.0);
            }
        }
        Ok(frame)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn image(width: u32, height: u32, channels: u8, data: &[f32]) -> Image {
        Image {
            width,
            height,
            channels,
            data: data.to_vec(),
        }
    }

    #[test]
    fn the_darkframe_is_subtracted_and_cut_off_at_zero() {
        let calibration = Calibration {
            dark: Some(image(2, 1, 1, &[0.1, 0.5])),
            gain: None,
        };
        let out = calibration.calibrate(image(2, 1, 1, &[0.4, 0.3])).unwrap();
        assert!((out.data[0] - 0.3).abs() < 1e-6, "{:?}", out.data);
        assert_eq!(out.data[1], 0.0);
    }

    #[test]
    fn the_flatfield_is_normalised_to_a_mean_gain_of_one() {
        // Mean 0.5: the gains are 0.5 and 1.5, so the mean gain is 1.
        let gain = normalized_flat(&image(2, 1, 1, &[0.25, 0.75])).unwrap();
        assert!((gain.data[0] - 0.5).abs() < 1e-6, "{:?}", gain.data);
        assert!((gain.data[1] - 1.5).abs() < 1e-6, "{:?}", gain.data);
    }

    #[test]
    fn a_flatfield_is_normalised_per_channel() {
        // A red cast in the light: red 0.8 everywhere, green 0.4 everywhere. Both channels end at gain 1.
        let gain = normalized_flat(&image(2, 1, 3, &[0.8, 0.4, 0.4, 0.8, 0.4, 0.4])).unwrap();
        assert!(
            gain.data.iter().all(|&g| (g - 1.0).abs() < 1e-6),
            "{:?}",
            gain.data
        );
    }

    #[test]
    fn dark_areas_of_the_flatfield_do_not_blow_the_frame_up() {
        // One dead pixel among bright ones: its gain stops at the floor.
        let gain = normalized_flat(&image(4, 1, 1, &[0.0, 1.0, 1.0, 1.0])).unwrap();
        assert_eq!(gain.data[0], FLAT_FLOOR);
    }

    #[test]
    fn a_black_flatfield_is_refused() {
        assert_eq!(
            normalized_flat(&image(2, 1, 1, &[0.0, 0.0])),
            Err(CalibrationError::BlackFlat)
        );
    }

    #[test]
    fn frames_are_divided_by_the_gain_and_stay_within_the_range() {
        let calibration = Calibration {
            dark: None,
            gain: Some(image(2, 1, 1, &[0.5, 2.0])),
        };
        let out = calibration.calibrate(image(2, 1, 1, &[0.3, 0.6])).unwrap();
        // 0.3 / 0.5 = 0.6; 0.6 / 2.0 = 0.3.
        assert!((out.data[0] - 0.6).abs() < 1e-6, "{:?}", out.data);
        assert!((out.data[1] - 0.3).abs() < 1e-6, "{:?}", out.data);
        let bright = calibration.calibrate(image(2, 1, 1, &[0.9, 0.1])).unwrap();
        assert_eq!(bright.data[0], 1.0);
    }

    #[test]
    fn the_darkframe_comes_off_before_the_flatfield_divides() {
        let calibration = Calibration {
            dark: Some(image(1, 1, 1, &[0.1])),
            gain: Some(image(1, 1, 1, &[0.5])),
        };
        // (0.3 - 0.1) / 0.5 = 0.4; the other order would give 0.3 / 0.5 - 0.1 = 0.5.
        let out = calibration.calibrate(image(1, 1, 1, &[0.3])).unwrap();
        assert!((out.data[0] - 0.4).abs() < 1e-6, "{:?}", out.data);
    }

    #[test]
    fn a_frame_of_another_size_or_color_is_refused_with_both_sizes() {
        let calibration = Calibration {
            dark: Some(image(2, 1, 1, &[0.0, 0.0])),
            gain: None,
        };
        let error = calibration
            .calibrate(image(3, 1, 3, &[0.0; 9]))
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            "the darkframe is 2×1 with 1 channel (gray), the recording is 3×1 with 3 channels (color)"
        );
    }

    #[test]
    fn an_empty_calibration_changes_nothing() {
        let frame = image(2, 1, 1, &[0.2, 0.7]);
        assert!(Calibration::default().is_empty());
        assert_eq!(
            Calibration::default().calibrate(frame.clone()).unwrap(),
            frame
        );
    }

    #[test]
    fn the_mean_of_frames_is_the_master() {
        let mut mean = Mean::new();
        mean.add(&image(2, 1, 1, &[0.2, 0.4])).unwrap();
        mean.add(&image(2, 1, 1, &[0.4, 0.8])).unwrap();
        let master = mean.finish().unwrap();
        assert!((master.data[0] - 0.3).abs() < 1e-6, "{:?}", master.data);
        assert!((master.data[1] - 0.6).abs() < 1e-6, "{:?}", master.data);
        assert_eq!(Mean::new().finish(), None);
    }

    #[test]
    fn frames_of_different_sizes_make_no_master() {
        let mut mean = Mean::new();
        mean.add(&image(2, 1, 1, &[0.2, 0.4])).unwrap();
        assert_eq!(
            mean.add(&image(1, 1, 1, &[0.2])),
            Err(CalibrationError::DifferentFrames)
        );
    }
}
