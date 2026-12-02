//! The Tauri shell of the app: thin commands over [`planets_session::Session`] (one per work window, `windows.rs`), which holds all state
//! and logic. A command translates its arguments, calls the session, packs images into binary
//! responses and maps progress to events. Command names, argument names, return shapes and event
//! payloads are the contract with the Vue frontend (`app/src`).

mod align_commands;
mod bench_commands;
mod calibration_commands;
mod color_commands;
mod export_commands;
mod geometry_commands;
mod lang;
mod launch;
mod leave;
mod menu;
mod sequence_commands;
mod siderea;
mod stack_commands;
mod update_commands;
mod usage_commands;
mod wavelet_commands;
mod windows;

use planets_session::{
    Operation, ProgressSink, RecordingInfo, RgbaImage, SessionError, Sessions, logical_cores,
};
use serde::{Serialize, Serializer};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager, State, ipc::Response};
use windows::WindowSession;

/// The error of a command: the text the window shows. It reaches the frontend as a plain string.
pub(crate) struct CommandError(String);

impl From<SessionError> for CommandError {
    fn from(error: SessionError) -> Self {
        Self(error.to_string())
    }
}

impl From<String> for CommandError {
    fn from(message: String) -> Self {
        Self(message)
    }
}

impl Serialize for CommandError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

pub(crate) type CommandResult<T> = Result<T, CommandError>;

/// Progress of the long operations as the events the frontend listens to: `align-progress`,
/// `stack-progress` and `sequence-progress` carry `{ done, total, elapsedMs }`, `wavelet-progress`
/// carries `{ done, total }`. The events go to the window the calculation runs for, not to the others.
pub(crate) struct Events {
    app: AppHandle,
    label: String,
}

impl Events {
    pub(crate) fn new(app: AppHandle, label: String) -> Self {
        Self { app, label }
    }
}

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct TimedProgress {
    done: u32,
    total: u32,
    elapsed_ms: u64,
}

#[derive(Serialize, Clone)]
struct LayerProgress {
    done: u32,
    total: u32,
}

impl ProgressSink for Events {
    fn progress(&self, operation: Operation, done: u32, total: u32, elapsed_ms: u64) {
        let timed = TimedProgress {
            done,
            total,
            elapsed_ms,
        };
        let window = self.label.as_str();
        let _ = match operation {
            Operation::Align => self.app.emit_to(window, "align-progress", timed),
            Operation::Stack => self.app.emit_to(window, "stack-progress", timed),
            Operation::Sequence => self.app.emit_to(window, "sequence-progress", timed),
            Operation::Wavelet => {
                self.app
                    .emit_to(window, "wavelet-progress", LayerProgress { done, total })
            }
        };
    }
}

/// Packs an image as binary: width (u32 LE), height (u32 LE), then width * height * 4 bytes RGBA.
pub(crate) fn pack(image: RgbaImage) -> Response {
    let (width, height) = (image.width(), image.height());
    let mut out = Vec::with_capacity(8 + image.rgba().len());
    out.extend(width.to_le_bytes());
    out.extend(height.to_le_bytes());
    out.extend(image.into_rgba());
    Response::new(out)
}

/// Opens the files picked in the dialog: one video, or one or more still frames as a sequence.
#[tauri::command]
async fn open_recording(
    paths: Vec<String>,
    session: WindowSession,
) -> CommandResult<RecordingInfo> {
    let paths: Vec<PathBuf> = paths.into_iter().map(PathBuf::from).collect();
    Ok(session.open_recording(&paths)?)
}

/// New project: closes the open recording and drops every result, so the next recording starts from nothing.
#[tauri::command]
fn close_recording(session: WindowSession) -> CommandResult<()> {
    Ok(session.close_recording()?)
}

/// Returns one frame as binary, see [`pack`].
#[tauri::command]
async fn read_frame(index: u32, session: WindowSession) -> CommandResult<Response> {
    Ok(pack(session.read_frame(index)?))
}

/// The number of logical cores, for the default and the maximum of the *CPUs* field.
#[tauri::command]
fn cpu_count() -> usize {
    logical_cores()
}

/// The number of threads the calculations of all windows use now: a window that opens later starts its *CPUs* field there.
#[tauri::command]
fn cpus_in_use(sessions: State<'_, Sessions>) -> usize {
    sessions.cpus()
}

/// *CPUs*: from now on the calculations of every window use this many threads (one pool is shared). Returns the number in use,
/// which differs from `count` when that was outside 1 to the number of logical cores. The other windows are told (`cpus-changed`)
/// so that their field shows it too.
#[tauri::command]
fn set_cpus(count: u32, sessions: State<'_, Sessions>, app: AppHandle) -> CommandResult<usize> {
    let before = sessions.cpus();
    let now = sessions.set_cpus(count)?;
    if now != before {
        let _ = app.emit("cpus-changed", now);
    }
    Ok(now)
}

/// The files of an open request of the Mac (double click in Finder, "Open With", drop on the Dock icon).
#[cfg(target_os = "macos")]
fn open_requested_files(app: &AppHandle, urls: &[tauri::Url]) {
    let paths: Vec<String> = urls
        .iter()
        .filter_map(|url| url.to_file_path().ok())
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    windows::deliver_opened_paths(app, paths);
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default();
    // A second start (double click on a project while the app runs) hands its files to the running app and brings its window
    // to the front instead of opening a second window (PLANETS-30). The Mac does that through the system itself.
    #[cfg(any(windows, target_os = "linux"))]
    let builder = builder.plugin(tauri_plugin_single_instance::init(|app, args, cwd| {
        let paths =
            launch::paths_from_args(args.into_iter().skip(1), Some(std::path::Path::new(&cwd)));
        if paths.is_empty() {
            // Started again without a file: the app only comes to the front.
            if let Some(window) = windows::active_work_window(app)
                .and_then(|label| tauri::Manager::get_webview_window(app, &label))
            {
                let _ = window.unminimize();
                let _ = window.set_focus();
            }
        } else {
            windows::deliver_opened_paths(app, paths);
        }
    }));
    let builder = builder
        .plugin(tauri_plugin_dialog::init())
        // Opens the source code link of About in the browser.
        .plugin(tauri_plugin_opener::init());
    // The updater checks GitHub Releases and installs the new version; the process plugin relaunches the app after it (PLANETS-13).
    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init());
    let app = builder
        .setup(|app| {
            // The language of the last run, until the window tells the one it starts with (lang.rs).
            let language = lang::saved(app.handle());
            tauri::Manager::manage(app, lang::CurrentLanguage::new(language));
            // The Mac has a menu bar; Windows and Linux keep the window without one.
            if cfg!(target_os = "macos") {
                menu::install(app, language)?;
            }
            // Windows and Linux start the app with the file to open as an argument (double click on a project).
            #[cfg(not(target_os = "macos"))]
            windows::deliver_opened_paths(
                app.handle(),
                launch::paths_from_args(std::env::args().skip(1), None),
            );
            Ok(())
        })
        .on_window_event(|window, event| match event {
            // Closing a work window with results that are not saved asks that window first (leave.rs).
            tauri::WindowEvent::CloseRequested { api, .. } => {
                let unsaved = window.state::<leave::UnsavedResults>().get(window.label());
                if leave::holds_close(window.label(), unsaved) {
                    api.prevent_close();
                    let _ = window.emit_to(window.label(), "leave-requested", leave::Leave::Close);
                }
            }
            // The menu bar and the files to open follow the window that has the focus (windows.rs).
            tauri::WindowEvent::Focused(true) if windows::is_work_label(window.label()) => {
                windows::on_focus(window.app_handle(), window.label());
            }
            // A closed window takes its session and everything kept for it with it.
            tauri::WindowEvent::Destroyed => {
                windows::on_destroyed(window.app_handle(), window.label())
            }
            _ => {}
        })
        .manage(windows::OpenedFiles::default())
        .manage(windows::ActiveWindow::default())
        .manage(windows::WindowCounter::default())
        .manage(leave::UnsavedResults::default())
        .manage(Sessions::new().expect("cannot start the calculation threads"))
        .manage(usage_commands::UsageState::default())
        .invoke_handler(tauri::generate_handler![
            open_recording,
            close_recording,
            read_frame,
            cpu_count,
            cpus_in_use,
            set_cpus,
            windows::take_opened_files,
            windows::new_window,
            leave::set_unsaved_results,
            leave::leave_app,
            leave::quit_cancelled,
            menu::update_menu,
            lang::set_language,
            update_commands::update_install_supported,
            usage_commands::process_usage,
            align_commands::set_alignpoints,
            align_commands::set_alignpoint_threshold,
            align_commands::set_alignpoint_region,
            align_commands::align,
            align_commands::cancel_processing,
            align_commands::pause_processing,
            align_commands::limit,
            calibration_commands::calibration_info,
            calibration_commands::load_darkframe,
            calibration_commands::load_flatfield,
            calibration_commands::load_reference_image,
            calibration_commands::remove_darkframe,
            calibration_commands::remove_flatfield,
            calibration_commands::remove_reference_image,
            calibration_commands::reference_image,
            stack_commands::stack,
            stack_commands::derotation_info,
            stack_commands::stacked_image,
            stack_commands::cancel_stacking,
            stack_commands::pause_stacking,
            bench_commands::preview_bench_config,
            bench_commands::preview_bench_report,
            wavelet_commands::wavelet_default_settings,
            wavelet_commands::wavelet_set_source_frame,
            wavelet_commands::wavelet_preview,
            wavelet_commands::wavelet_do_all,
            wavelet_commands::cancel_wavelet,
            wavelet_commands::pause_wavelet,
            wavelet_commands::save_wavelet_scheme,
            wavelet_commands::load_wavelet_scheme,
            color_commands::set_color_source,
            color_commands::estimate_rgb_align,
            color_commands::apply_colors,
            color_commands::color_histogram,
            color_commands::auto_histogram_points,
            color_commands::auto_rgb_balance,
            color_commands::refine_mask_overlay,
            geometry_commands::orient_preview,
            export_commands::export_formats,
            export_commands::save_image,
            export_commands::save_image_as,
            siderea::siderea_available,
            export_commands::project_save,
            export_commands::project_save_as,
            export_commands::project_load,
            export_commands::project_open,
            sequence_commands::choose_video_path,
            sequence_commands::save_aligned,
            sequence_commands::save_integrated,
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");
    app.run(|handle, event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Opened { urls } = &event {
            open_requested_files(handle, urls);
        }
        #[cfg(not(target_os = "macos"))]
        let _ = (handle, event);
    });
}
