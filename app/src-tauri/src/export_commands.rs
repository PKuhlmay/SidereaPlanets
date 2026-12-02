//! Commands for saving: *Save image* (Stack and Wavelet tabs), the project file and the file
//! pickers of *Load Scheme* and *Save Scheme* (`docs/formats.md`, sections "Ausgabe" and
//! "Projektdatei").
//!
//! The file dialogs are the ones of the operating system and are opened from here, so the
//! frontend only decides *what* to save; writing is the session's job.

use crate::CommandResult;
use crate::geometry_commands::GeometryArea;
use crate::lang::{CurrentLanguage, Language, text};
use crate::siderea;
use crate::windows::WindowSession;
use planets_io::{
    export::ExportFormat,
    project::{PROJECT_EXTENSION, Project, with_project_extension},
};
use planets_session::Geometry;
use planets_session::{
    ColorSettings, CropRect, FormatInfo, ImageSource, LoadedProject, SavedImage,
    project_load as load_project, project_save as write_project,
};
use serde::Deserialize;
use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::{DialogExt, FileDialogBuilder};

/// The file types offered by *Save image* in the given tab, in the order of the save dialog's file type list.
#[tauri::command]
pub fn export_formats(source: ImageSource) -> Vec<FormatInfo> {
    planets_session::export_formats(source)
}

/// The crop rectangle of the crop tool as the window sends it, in pixels of the stack (`CropRect` of the core has no serde).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub struct CropArea {
    x: u32,
    y: u32,
    width: u32,
    height: u32,
}

impl From<CropArea> for CropRect {
    fn from(c: CropArea) -> Self {
        CropRect {
            x: c.x,
            y: c.y,
            width: c.width,
            height: c.height,
        }
    }
}

/// Writes the image of `source` to `path` in `format`. The extension is corrected to match the
/// format; the result is the path that was written. `send_to_siderea` is the name of the recording
/// when the picture is to be sent to Siderea as well; the result then says what became of that, and
/// a failed send does not fail the save.
// A Tauri command takes its arguments by name from the window; grouping them would only move the list into a struct.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn save_image(
    source: ImageSource,
    format: ExportFormat,
    path: String,
    adjustments: Option<ColorSettings>,
    crop: Option<CropArea>,
    geometry: Option<GeometryArea>,
    send_to_siderea: Option<String>,
    session: WindowSession,
) -> CommandResult<SavedImage> {
    let geometry = geometry.map(Geometry::from);
    let mirror = send_to_siderea.map(siderea::target);
    Ok(session.save_image_and_send(
        source,
        format,
        Path::new(&path),
        adjustments.as_ref(),
        crop.map(Into::into),
        geometry.as_ref(),
        mirror.as_ref(),
    )?)
}

/// Opens the save dialog for `format` and writes the image there. `None` if the user cancels.
/// `suggested_name` is the proposed file name (by default the name of the recording) and
/// `directory` the folder the dialog starts in (the folder of the recording). `send_to_siderea`
/// as in [`save_image`].
// A Tauri command takes its arguments by name from the window; grouping them would only move the list into a struct.
#[allow(clippy::too_many_arguments)]
#[tauri::command]
pub async fn save_image_as(
    app: AppHandle,
    source: ImageSource,
    format: ExportFormat,
    suggested_name: Option<String>,
    directory: Option<String>,
    adjustments: Option<ColorSettings>,
    crop: Option<CropArea>,
    geometry: Option<GeometryArea>,
    send_to_siderea: Option<String>,
    session: WindowSession,
) -> CommandResult<Option<SavedImage>> {
    let geometry = geometry.map(Geometry::from);
    let mirror = send_to_siderea.map(siderea::target);
    // Fail before the dialog if there is nothing to save.
    session.require_image(source)?;
    let name = suggested_name.map(|n| format.with_extension(Path::new(&n)));
    let dialog = start_dialog(&app, name.as_deref(), directory.as_deref())
        .set_title(shell_text(&app, "shell.dialog.saveImage"))
        .add_filter(format.label(), format.extensions());
    match pick_save(dialog)? {
        Some(path) => Ok(Some(session.save_image_and_send(
            source,
            format,
            &path,
            adjustments.as_ref(),
            crop.map(Into::into),
            geometry.as_ref(),
            mirror.as_ref(),
        )?)),
        None => Ok(None),
    }
}

/// Writes the project. The extension `.sidereaplanets` is added when missing; the result is the path
/// that was written.
#[tauri::command]
pub async fn project_save(project: Project, path: String) -> CommandResult<String> {
    Ok(write_project(&project, Path::new(&path))?)
}

/// Opens the save dialog and writes the project there. `None` if the user cancels.
#[tauri::command]
pub async fn project_save_as(
    app: AppHandle,
    project: Project,
    suggested_name: Option<String>,
    directory: Option<String>,
) -> CommandResult<Option<String>> {
    let name = suggested_name.map(|n| with_project_extension(Path::new(&n)));
    let dialog = start_dialog(&app, name.as_deref(), directory.as_deref())
        .set_title(shell_text(&app, "shell.dialog.saveProject"))
        .add_filter(
            shell_text(&app, "shell.filter.project"),
            &[PROJECT_EXTENSION],
        );
    match pick_save(dialog)? {
        Some(path) => Ok(Some(write_project(&project, &path)?)),
        None => Ok(None),
    }
}

/// Reads the project at `path`.
#[tauri::command]
pub async fn project_load(path: String) -> CommandResult<LoadedProject> {
    Ok(load_project(Path::new(&path))?)
}

/// Opens the open dialog and reads the chosen project. `None` if the user cancels.
#[tauri::command]
pub async fn project_open(
    app: AppHandle,
    directory: Option<String>,
) -> CommandResult<Option<LoadedProject>> {
    let dialog = start_dialog(&app, None, directory.as_deref())
        .set_title(shell_text(&app, "shell.dialog.openProject"))
        .add_filter(
            shell_text(&app, "shell.filter.project"),
            &[PROJECT_EXTENSION],
        );
    let picked = dialog
        .blocking_pick_file()
        .map(|p| p.into_path().map_err(|e| e.to_string()))
        .transpose()?;
    Ok(picked.map(|p| load_project(&p)).transpose()?)
}

/// A text of the shell in the language of the window (`lang.rs`).
pub(crate) fn shell_text(app: &AppHandle, key: &str) -> String {
    let language = app
        .try_state::<CurrentLanguage>()
        .map_or(Language::En, |current| current.get());
    text(language, key)
}

/// A dialog that starts in `directory` with `file_name` filled in.
pub(crate) fn start_dialog(
    app: &AppHandle,
    file_name: Option<&Path>,
    directory: Option<&str>,
) -> FileDialogBuilder<tauri::Wry> {
    let mut dialog = app.dialog().file();
    if let Some(name) = file_name.and_then(Path::file_name) {
        dialog = dialog.set_file_name(name.to_string_lossy());
    }
    if let Some(dir) = directory.map(PathBuf::from).filter(|d| d.is_dir()) {
        dialog = dialog.set_directory(dir);
    }
    dialog
}

pub(crate) fn pick_save(dialog: FileDialogBuilder<tauri::Wry>) -> CommandResult<Option<PathBuf>> {
    Ok(dialog
        .blocking_save_file()
        .map(|p| p.into_path().map_err(|e| e.to_string()))
        .transpose()?)
}
