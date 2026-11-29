//! Reading the files of the calibration frames and of the reference image (`docs/stacking.md`, "Darkframe und Flatfield" and
//! "Referenzbild").

use crate::{
    images,
    recording::{Recording, RecordingError},
};
use planets_core::{
    Image,
    calibration::{CalibrationError, Mean},
};
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum CalibrationFileError {
    #[error(transparent)]
    Recording(#[from] RecordingError),
    #[error("{0}")]
    Read(String),
    #[error(transparent)]
    Frames(#[from] CalibrationError),
    #[error(
        "the reference image must be one still image (BMP, JPEG, TIFF, PNG or FITS), not a video or a series"
    )]
    NotOneImage,
}

/// A master darkframe or flatfield from the files picked in the dialog: one still image as it is, or the mean of all frames of a
/// video or of a series of images (all of the same size). Streams the frames, so a long video costs time but not memory.
pub fn load_master(paths: &[PathBuf]) -> Result<Image, CalibrationFileError> {
    let mut recording = Recording::open_files(paths)?;
    let frames = recording.info().frame_count;
    let mut mean = Mean::new();
    for index in 0..frames {
        let frame = recording
            .read_frame(index)
            .map_err(|e| CalibrationFileError::Read(e.to_string()))?;
        mean.add(&frame)?;
    }
    mean.finish()
        .ok_or_else(|| CalibrationFileError::Read("the file has no frames".to_owned()))
}

/// The reference image: one still image file, read as it is.
pub fn load_reference(path: &Path) -> Result<Image, CalibrationFileError> {
    if !images::is_image_file(path) {
        return Err(CalibrationFileError::NotOneImage);
    }
    let mut recording = Recording::open(path)?;
    recording
        .read_frame(0)
        .map_err(|e| CalibrationFileError::Read(e.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::export::{ExportFormat, save_image};

    fn gray(value: f32) -> Image {
        Image {
            width: 2,
            height: 2,
            channels: 1,
            data: vec![value; 4],
        }
    }

    fn folder(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("planets-calibration-{}-{name}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_series_of_images_gives_their_mean() {
        let dir = folder("series");
        let paths: Vec<PathBuf> = [0.2, 0.4]
            .into_iter()
            .enumerate()
            .map(|(i, v)| {
                save_image(
                    &gray(v),
                    &dir.join(format!("dark{i}.png")),
                    ExportFormat::Png16,
                )
                .unwrap()
            })
            .collect();
        let master = load_master(&paths).unwrap();
        assert!((master.data[0] - 0.3).abs() < 1e-3, "{:?}", master.data);
    }

    #[test]
    fn one_image_is_the_master_itself() {
        let dir = folder("single");
        let path = save_image(&gray(0.5), &dir.join("flat.png"), ExportFormat::Png16).unwrap();
        let master = load_master(&[path]).unwrap();
        assert_eq!((master.width, master.height, master.channels), (2, 2, 1));
        assert!((master.data[3] - 0.5).abs() < 1e-3);
    }

    #[test]
    fn the_reference_is_one_still_image() {
        let dir = folder("reference");
        let path = save_image(&gray(0.5), &dir.join("reference.png"), ExportFormat::Png16).unwrap();
        let image = load_reference(&path).unwrap();
        assert_eq!((image.width, image.height), (2, 2));
        assert!(matches!(
            load_reference(Path::new("movie.avi")),
            Err(CalibrationFileError::NotOneImage)
        ));
    }
}
