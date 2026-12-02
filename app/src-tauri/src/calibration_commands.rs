//! Commands for the darkframe, the flatfield and the reference image (`docs/stacking.md`, "Darkframe und Flatfield" and
//! "Referenzbild").

use crate::windows::WindowSession;
use crate::{CommandResult, pack};
use planets_session::{CalibrationFile, CalibrationInfo};
use std::path::PathBuf;
use tauri::ipc::Response;

fn to_paths(paths: Vec<String>) -> Vec<PathBuf> {
    paths.into_iter().map(PathBuf::from).collect()
}

/// What is loaded now.
#[tauri::command]
pub fn calibration_info(session: WindowSession) -> CommandResult<CalibrationInfo> {
    Ok(session.calibration_info()?)
}

/// Loads the darkframe: one image, or the mean of a video or a series of images.
#[tauri::command]
pub async fn load_darkframe(
    paths: Vec<String>,
    session: WindowSession,
) -> CommandResult<CalibrationFile> {
    Ok(session.load_darkframe(&to_paths(paths))?)
}

/// Loads the flatfield: one image, or the mean of a video or a series of images.
#[tauri::command]
pub async fn load_flatfield(
    paths: Vec<String>,
    session: WindowSession,
) -> CommandResult<CalibrationFile> {
    Ok(session.load_flatfield(&to_paths(paths))?)
}

/// Loads the reference image: one still image of the size of the recording.
#[tauri::command]
pub async fn load_reference_image(
    path: String,
    session: WindowSession,
) -> CommandResult<CalibrationFile> {
    Ok(session.load_reference_image(&PathBuf::from(path))?)
}

#[tauri::command]
pub fn remove_darkframe(session: WindowSession) -> CommandResult<()> {
    Ok(session.remove_darkframe()?)
}

#[tauri::command]
pub fn remove_flatfield(session: WindowSession) -> CommandResult<()> {
    Ok(session.remove_flatfield()?)
}

#[tauri::command]
pub fn remove_reference_image(session: WindowSession) -> CommandResult<()> {
    Ok(session.remove_reference_image()?)
}

/// The loaded reference image as binary, like `read_frame`.
#[tauri::command]
pub fn reference_image(session: WindowSession) -> CommandResult<Response> {
    Ok(pack(session.reference_image()?))
}
