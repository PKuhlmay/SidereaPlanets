//! Leaving the app with results that are not saved (PLANETS-30). The window tells the backend whether it holds results that
//! would be lost ([`set_unsaved_results`]); while it does, closing the main window (the close button, Alt+F4, Cmd+W) is held
//! back and the window is asked to show its confirmation instead (`leave-requested` event). When the user agrees, the window calls
//! [`leave_app`], which lets the close or the quit through.
//!
//! Cmd+Q on the Mac is not held here: macOS ends the process without asking the app, so the menu bar has its own Quit item that
//! goes through the window (`menu.rs`, command `quit`) and ends up in [`leave_app`] as well.

use serde::Deserialize;
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::{AppHandle, Manager, State};

/// The label of the main window; the help window is never held back.
pub const MAIN_WINDOW: &str = "main";

/// Whether the window holds results that are not saved yet.
#[derive(Default)]
pub struct UnsavedResults(AtomicBool);

/// What the user wants to do when the window asks.
#[derive(Debug, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Leave {
    /// Close the main window.
    Close,
    /// Quit the app.
    Quit,
}

/// Whether a request to close the window `label` is held back for the confirmation.
pub fn holds_close(label: &str, unsaved: bool) -> bool {
    unsaved && label == MAIN_WINDOW
}

impl UnsavedResults {
    pub fn get(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// The window reports whether it holds results that would be lost on closing.
#[tauri::command]
pub fn set_unsaved_results(unsaved: bool, state: State<'_, UnsavedResults>) {
    state.0.store(unsaved, Ordering::SeqCst);
}

/// The user confirmed: close the window or quit, without holding it back again.
#[tauri::command]
pub fn leave_app(leave: Leave, app: AppHandle, state: State<'_, UnsavedResults>) {
    state.0.store(false, Ordering::SeqCst);
    match leave {
        Leave::Quit => app.exit(0),
        Leave::Close => {
            if let Some(window) = app.get_webview_window(MAIN_WINDOW) {
                let _ = window.close();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Leave, MAIN_WINDOW, UnsavedResults, holds_close};

    #[test]
    fn the_main_window_is_held_back_only_while_results_are_unsaved() {
        assert!(holds_close(MAIN_WINDOW, true));
        assert!(!holds_close(MAIN_WINDOW, false));
    }

    #[test]
    fn the_help_window_always_closes() {
        assert!(!holds_close("help", true));
    }

    #[test]
    fn the_window_names_what_it_wants_by_a_lowercase_word() {
        assert_eq!(
            serde_json::from_str::<Leave>("\"close\"").unwrap(),
            Leave::Close
        );
        assert_eq!(
            serde_json::from_str::<Leave>("\"quit\"").unwrap(),
            Leave::Quit
        );
    }

    #[test]
    fn nothing_is_unsaved_at_the_start() {
        assert!(!UnsavedResults::default().get());
    }
}
