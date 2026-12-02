//! Several work windows (PLANETS-33): each project lives in a window of its own with its own [`Session`]. The first window has the label
//! `main`, the ones opened with File > New Window `work-2`, `work-3`, and so on; the Help and Settings windows are not work windows.
//!
//! - A command finds the session of the window it came from by the window's label ([`WindowSession`]); the sessions share one
//!   thread pool (`planets_session::Sessions`).
//! - The one window the app speaks to when no window is meant (a click on the menu bar of the Mac, a file the system asks the app to
//!   open) is the *active* work window: the one that had the focus last ([`ActiveWindow`]).
//! - A file the system asks the app to open goes to the active window when that has no recording yet, else to a new window
//!   ([`deliver_opened_paths`]); each window takes its own files ([`take_opened_files`]).

use crate::{CommandError, CommandResult, Events, leave, menu};
use planets_session::{Session, Sessions};
use std::collections::HashMap;
use std::ops::Deref;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use tauri::ipc::{CommandArg, CommandItem, InvokeError};
use tauri::{
    AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindow, WebviewWindowBuilder, Window,
    Wry,
};

/// The label of the first window.
pub const MAIN_WINDOW: &str = "main";

const WORK_PREFIX: &str = "work-";

/// Whether a window label belongs to a work window: `main` or `work-<number>`.
pub fn is_work_label(label: &str) -> bool {
    label == MAIN_WINDOW
        || label
            .strip_prefix(WORK_PREFIX)
            .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()))
}

/// The label of the `n`-th work window opened; the first one is `main`.
fn work_label(n: u32) -> String {
    format!("{WORK_PREFIX}{n}")
}

/// Counts the windows opened, so that no label is used twice in a run (a closed window's label can still be known to the system for
/// a moment).
pub struct WindowCounter(AtomicU32);

impl Default for WindowCounter {
    fn default() -> Self {
        // `main` is the first window.
        Self(AtomicU32::new(2))
    }
}

impl WindowCounter {
    fn next(&self) -> u32 {
        self.0.fetch_add(1, Ordering::SeqCst)
    }
}

/// The work window that had the focus last.
#[derive(Default)]
pub struct ActiveWindow(Mutex<Option<String>>);

impl ActiveWindow {
    pub fn get(&self) -> Option<String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    pub fn set(&self, label: &str) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(label.to_owned());
    }

    /// Forgets the window when it is the active one.
    fn clear_if(&self, label: &str) {
        let mut active = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if active.as_deref() == Some(label) {
            *active = None;
        }
    }
}

/// The labels of the open work windows, the first one first.
pub fn work_windows(app: &AppHandle) -> Vec<String> {
    let mut labels: Vec<String> = app
        .webview_windows()
        .into_keys()
        .filter(|label| is_work_label(label))
        .collect();
    labels.sort_by_key(|label| (label.len(), label.clone()));
    labels
}

/// The work window that menu clicks and open requests go to: the one that had the focus last, else the first one that is open.
pub fn active_work_window(app: &AppHandle) -> Option<String> {
    let open = work_windows(app);
    app.state::<ActiveWindow>()
        .get()
        .filter(|label| open.contains(label))
        .or_else(|| open.into_iter().next())
}

/// The session of the window a command came from. Dereferences to the [`Session`]; a window that has none yet gets an empty one.
pub(crate) struct WindowSession {
    session: Arc<Session>,
    app: AppHandle,
    label: String,
}

impl Deref for WindowSession {
    type Target = Session;

    fn deref(&self) -> &Session {
        &self.session
    }
}

impl WindowSession {
    /// The sink for the progress of this window's calculations: the events go to this window only.
    pub(crate) fn events(&self) -> Events {
        Events::new(self.app.clone(), self.label.clone())
    }
}

impl<'de> CommandArg<'de, Wry> for WindowSession {
    fn from_command(command: CommandItem<'de, Wry>) -> Result<Self, InvokeError> {
        let webview = command.message.webview();
        let label = webview.window().label().to_owned();
        let app = webview.app_handle().clone();
        let session = app
            .try_state::<Sessions>()
            .ok_or_else(|| InvokeError::from("the sessions are not managed"))?
            .get_or_create(&label);
        Ok(WindowSession {
            session,
            app,
            label,
        })
    }
}

/// Files the system asked the app to open (double click or "Open with" in the file manager) that the window they are for has not
/// taken yet, by window label. The window may not exist when the request comes (the app was started by it), so it asks for them with
/// [`take_opened_files`] once it listens, and again whenever the `files-opened` event says there are new ones.
#[derive(Default)]
pub struct OpenedFiles(Mutex<HashMap<String, Vec<String>>>);

impl OpenedFiles {
    fn push(&self, label: &str, paths: Vec<String>) {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .entry(label.to_owned())
            .or_default()
            .extend(paths);
    }

    /// The files waiting for the window, oldest first; none are left afterwards.
    fn take(&self, label: &str) -> Vec<String> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(label)
            .unwrap_or_default()
    }
}

/// The files waiting to be opened in this window, oldest first; the list is empty afterwards.
#[tauri::command]
pub fn take_opened_files(window: Window, opened: State<'_, OpenedFiles>) -> Vec<String> {
    opened.take(window.label())
}

/// Opens a new work window in the empty start state and returns its label. `anchor` is the window it is opened from: the new one
/// sits a little below and to the right of it.
pub fn open_work_window(app: &AppHandle, anchor: Option<&WebviewWindow>) -> tauri::Result<String> {
    let label = work_label(app.state::<WindowCounter>().next());
    open_window_labelled(app, &label, anchor)?;
    Ok(label)
}

fn open_window_labelled(
    app: &AppHandle,
    label: &str,
    anchor: Option<&WebviewWindow>,
) -> tauri::Result<()> {
    // The same size as the first window (`tauri.conf.json`); the page sets its own title.
    let mut builder = WebviewWindowBuilder::new(app, label, WebviewUrl::App("index.html".into()))
        .title("Siderea Planets")
        .inner_size(1280.0, 800.0)
        .min_inner_size(1120.0, 600.0);
    if let Some((x, y)) = anchor.and_then(cascade_position) {
        builder = builder.position(x, y);
    }
    builder.build()?;
    Ok(())
}

/// How far a new window sits from the one it was opened from, in logical pixels.
const CASCADE: f64 = 28.0;

/// The top left corner for a window opened from `anchor`, in logical pixels.
fn cascade_position(anchor: &WebviewWindow) -> Option<(f64, f64)> {
    let scale = anchor.scale_factor().ok()?;
    let at = anchor.outer_position().ok()?.to_logical::<f64>(scale);
    Some((at.x + CASCADE, at.y + CASCADE))
}

/// File > New Window: another work window in the empty start state. Async, because a window made in a synchronous command
/// can block on Windows.
#[tauri::command]
pub async fn new_window(app: AppHandle, window: WebviewWindow) -> CommandResult<()> {
    open_work_window(&app, Some(&window))
        .map(|_| ())
        .map_err(|error| CommandError::from(error.to_string()))
}

/// Brings a window to the front.
fn raise(app: &AppHandle, label: &str) {
    if let Some(window) = app.get_webview_window(label) {
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Hands the files of an open request (double click on a project or recording, "Open with") to a window: the active one when it has
/// no recording yet, else a new one. Before the first window exists the files wait for it.
pub fn deliver_opened_paths(app: &AppHandle, paths: Vec<String>) {
    if paths.is_empty() {
        return;
    }
    let target = active_work_window(app).unwrap_or_else(|| MAIN_WINDOW.to_owned());
    let empty = app
        .state::<Sessions>()
        .get(&target)
        .is_none_or(|session| !session.has_recording());
    let opened = app.state::<OpenedFiles>();
    if empty {
        opened.push(&target, paths);
        let _ = app.emit_to(target.as_str(), "files-opened", ());
        raise(app, &target);
        return;
    }
    let label = work_label(app.state::<WindowCounter>().next());
    // The files are queued first: the window asks for them as soon as it is up.
    opened.push(&label, paths);
    if open_window_labelled(app, &label, app.get_webview_window(&target).as_ref()).is_err() {
        // The window could not be made: the active one gets the files after all (it asks before it replaces its recording).
        let paths = opened.take(&label);
        opened.push(&target, paths);
        let _ = app.emit_to(target.as_str(), "files-opened", ());
    }
}

/// A work window got the focus: it is the active one now, and the menu bar shows its state.
pub fn on_focus(app: &AppHandle, label: &str) {
    app.state::<ActiveWindow>().set(label);
    menu::show_state_of(app, label);
}

/// A window is gone: its session is dropped (what it was calculating stops, its recording and results leave the memory), and so is
/// everything else that was kept for it.
pub fn on_destroyed(app: &AppHandle, label: &str) {
    if !is_work_label(label) {
        return;
    }
    app.state::<Sessions>().remove(label);
    app.state::<leave::UnsavedResults>().forget(label);
    app.state::<OpenedFiles>().take(label);
    app.state::<ActiveWindow>().clear_if(label);
    menu::forget_state_of(app, label);
    // The window that is in front now takes over the menu bar.
    if let Some(next) = active_work_window(app) {
        menu::show_state_of(app, &next);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn work_windows_are_main_and_the_numbered_ones() {
        assert!(is_work_label("main"));
        assert!(is_work_label("work-2"));
        assert!(is_work_label("work-17"));
        assert!(!is_work_label("help"));
        assert!(!is_work_label("settings"));
        assert!(!is_work_label("work-"));
        assert!(!is_work_label("work-x"));
        assert!(!is_work_label("workshop-2"));
    }

    #[test]
    fn every_new_window_gets_a_label_that_was_not_used() {
        let counter = WindowCounter::default();
        let labels: Vec<String> = (0..3).map(|_| work_label(counter.next())).collect();
        assert_eq!(labels, ["work-2", "work-3", "work-4"]);
        assert!(labels.iter().all(|label| is_work_label(label)));
    }

    #[test]
    fn each_window_takes_only_its_own_files() {
        let opened = OpenedFiles::default();
        opened.push("main", vec!["a.ser".into()]);
        opened.push("work-2", vec!["b.ser".into(), "c.ser".into()]);
        opened.push("main", vec!["d.ser".into()]);
        assert_eq!(opened.take("main"), ["a.ser", "d.ser"]);
        assert!(opened.take("main").is_empty());
        assert_eq!(opened.take("work-2"), ["b.ser", "c.ser"]);
        assert!(opened.take("work-3").is_empty());
    }

    #[test]
    fn the_active_window_is_the_last_one_that_had_the_focus_until_it_closes() {
        let active = ActiveWindow::default();
        assert_eq!(active.get(), None);
        active.set("main");
        active.set("work-2");
        assert_eq!(active.get().as_deref(), Some("work-2"));
        // Another window closing does not change it.
        active.clear_if("main");
        assert_eq!(active.get().as_deref(), Some("work-2"));
        active.clear_if("work-2");
        assert_eq!(active.get(), None);
    }
}
