//! Darkframe, Flatfield and Reference Image (`docs/stacking.md`, "Darkframe und Flatfield" and "Referenzbild").
//!
//! A darkframe and a flatfield calibrate every frame the moment it is read from the recording, so that Set Alignpoints, Align,
//! Stack, *Save Aligned* and *Save Integrated* all work on calibrated frames. A reference image replaces the reference frame
//! as the picture the alignpoints are set on and every frame is registered against.

use crate::{Session, SessionError, error::lock, image::RgbaImage};
use planets_core::{
    Image,
    calibration::{Calibration, check_layout, layout, normalized_flat},
};
use planets_io::calibration::{load_master, load_reference};
use serde::Serialize;
use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// A loaded calibration frame or reference image, as the window lists it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CalibrationFile {
    /// The file name, or for several files the name of the first.
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub channels: u8,
}

/// What is loaded.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct CalibrationInfo {
    pub darkframe: Option<CalibrationFile>,
    pub flatfield: Option<CalibrationFile>,
    pub reference: Option<CalibrationFile>,
}

#[derive(Default)]
struct Loaded {
    calibration: Calibration,
    reference: Option<Image>,
    info: CalibrationInfo,
}

/// The calibration frames and the reference image of the session. Replaced as a whole, so a frame that is being calibrated
/// is never torn between two states.
#[derive(Default)]
pub(crate) struct CalibrationState {
    loaded: Mutex<Arc<Loaded>>,
}

impl CalibrationState {
    fn get(&self) -> Result<Arc<Loaded>, SessionError> {
        Ok(lock(&self.loaded)?.clone())
    }

    fn update(&self, change: impl FnOnce(&mut Loaded)) -> Result<(), SessionError> {
        let mut guard = lock(&self.loaded)?;
        let mut next = Loaded {
            calibration: guard.calibration.clone(),
            reference: guard.reference.clone(),
            info: guard.info.clone(),
        };
        change(&mut next);
        *guard = Arc::new(next);
        Ok(())
    }

    /// Applies the darkframe and the flatfield to a frame that was just read.
    pub(crate) fn apply(&self, frame: Image) -> Result<Image, SessionError> {
        let loaded = self.get()?;
        if loaded.calibration.is_empty() {
            return Ok(frame);
        }
        loaded
            .calibration
            .calibrate(frame)
            .map_err(SessionError::failed)
    }

    /// The loaded reference image, if there is one.
    pub(crate) fn reference(&self) -> Result<Option<Image>, SessionError> {
        Ok(self.get()?.reference.clone())
    }

    /// Drops the darkframe, the flatfield and the reference image.
    pub(crate) fn clear(&self) -> Result<(), SessionError> {
        *lock(&self.loaded)? = Arc::default();
        Ok(())
    }

    /// Drops what does not fit a recording of this size and color.
    pub(crate) fn keep_only_fitting(&self, want: (u32, u32, u8)) -> Result<(), SessionError> {
        self.update(|loaded| {
            let fits = |image: &Option<Image>| image.as_ref().is_none_or(|i| layout(i) == want);
            if !fits(&loaded.calibration.dark) {
                loaded.calibration.dark = None;
                loaded.info.darkframe = None;
            }
            if !fits(&loaded.calibration.gain) {
                loaded.calibration.gain = None;
                loaded.info.flatfield = None;
            }
            if !fits(&loaded.reference) {
                loaded.reference = None;
                loaded.info.reference = None;
            }
        })
    }
}

fn describe(paths: &[PathBuf], image: &Image) -> CalibrationFile {
    let name = paths
        .first()
        .and_then(|p| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    CalibrationFile {
        name,
        width: image.width,
        height: image.height,
        channels: image.channels,
    }
}

impl Session {
    /// Width, height and channels of the frames of the open recording.
    fn frame_layout(&self) -> Result<(u32, u32, u8), SessionError> {
        Ok(layout(&self.read_raw(0)?))
    }

    /// What is loaded now.
    pub fn calibration_info(&self) -> Result<CalibrationInfo, SessionError> {
        Ok(self.calibration.get()?.info.clone())
    }

    /// Loads a darkframe: one image, or the mean of a video or a series. It is subtracted from every frame that is read from now
    /// on. Starts a new alignment of the results (they were made without it), the alignpoints stay.
    pub fn load_darkframe(&self, paths: &[PathBuf]) -> Result<CalibrationFile, SessionError> {
        let want = self.frame_layout()?;
        let master = load_master(paths).map_err(SessionError::failed)?;
        check_layout("darkframe", &master, want).map_err(SessionError::failed)?;
        let file = describe(paths, &master);
        self.calibration.update(|loaded| {
            loaded.calibration.dark = Some(master);
            loaded.info.darkframe = Some(file.clone());
        })?;
        self.forget_results()?;
        Ok(file)
    }

    /// Loads a flatfield, normalised to a mean gain of 1 per channel; every frame is divided by it from now on.
    pub fn load_flatfield(&self, paths: &[PathBuf]) -> Result<CalibrationFile, SessionError> {
        let want = self.frame_layout()?;
        let master = load_master(paths).map_err(SessionError::failed)?;
        check_layout("flatfield", &master, want).map_err(SessionError::failed)?;
        let gain = normalized_flat(&master).map_err(SessionError::failed)?;
        let file = describe(paths, &master);
        self.calibration.update(|loaded| {
            loaded.calibration.gain = Some(gain);
            loaded.info.flatfield = Some(file.clone());
        })?;
        self.forget_results()?;
        Ok(file)
    }

    /// Loads the reference image. The alignpoints that were set on a frame belong to that frame, so they go too.
    pub fn load_reference_image(&self, path: &Path) -> Result<CalibrationFile, SessionError> {
        let want = self.frame_layout()?;
        let image = load_reference(path).map_err(SessionError::failed)?;
        check_layout("reference image", &image, want).map_err(SessionError::failed)?;
        let file = describe(&[path.to_path_buf()], &image);
        self.calibration.update(|loaded| {
            loaded.reference = Some(image);
            loaded.info.reference = Some(file.clone());
        })?;
        self.forget_alignment()?;
        Ok(file)
    }

    /// Takes the darkframe out again.
    pub fn remove_darkframe(&self) -> Result<(), SessionError> {
        self.calibration.update(|loaded| {
            loaded.calibration.dark = None;
            loaded.info.darkframe = None;
        })?;
        self.forget_results()
    }

    /// Takes the flatfield out again.
    pub fn remove_flatfield(&self) -> Result<(), SessionError> {
        self.calibration.update(|loaded| {
            loaded.calibration.gain = None;
            loaded.info.flatfield = None;
        })?;
        self.forget_results()
    }

    /// Takes the reference image out again; the frame the alignpoints are set on is the reference again.
    pub fn remove_reference_image(&self) -> Result<(), SessionError> {
        self.calibration.update(|loaded| {
            loaded.reference = None;
            loaded.info.reference = None;
        })?;
        self.forget_alignment()
    }

    /// The reference image for display.
    pub fn reference_image(&self) -> Result<RgbaImage, SessionError> {
        let image = self
            .calibration
            .reference()?
            .ok_or(SessionError::NoReferenceImage)?;
        Ok(RgbaImage::from_image(&image))
    }

    /// The picture the alignpoints are set on and the frames are registered against: the reference image if one is loaded,
    /// else frame `index` of the recording.
    pub(crate) fn reference_picture(&self, index: u32) -> Result<Image, SessionError> {
        match self.calibration.reference()? {
            Some(image) => Ok(image),
            None => self.read(index),
        }
    }

    /// Whether a reference image replaces the reference frame.
    pub(crate) fn has_reference_image(&self) -> Result<bool, SessionError> {
        Ok(self.calibration.reference()?.is_some())
    }
}
