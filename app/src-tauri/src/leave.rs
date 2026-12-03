//! Leaving a window or the app with results that are not saved (PLANETS-30, per window since PLANETS-33). Each work window tells the
//! backend whether it holds results that would be lost ([`set_unsaved_results`]); while it does, closing it (the close button,
//! Alt+F4, Cmd+W) is held back and the window is asked to show its confirmation instead (`leave-requested` event, sent to that window
//! only). When the user agrees, the window calls [`leave_app`], which lets the close or the quit through.
//!
//! Quit asks in every window that holds unsaved results, one after the other: the window that started the quit asks first, and when
//! the user agrees there, [`leave_app`] brings the next such window to the front and asks it (`leave-requested`, `quit`); when none
//! is left, the app exits. A *Cancel* anywhere stops the quit ([`quit_cancelled`]): the windows that already agreed keep their results.
//! So does closing the window that is being asked without an answer ([`UnsavedResults::forget`]).
//!
//! Cmd+Q on the Mac is not held here: macOS ends the process without asking the app, so the menu bar has its own Quit item that
//! goes through the window (`menu.rs`, command `quit`) and ends up in [`leave_app`] as well.

use crate::windows::{is_work_label, work_windows};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, PoisonError};
use tauri::{AppHandle, Emitter, Manager, State, Window};

/// Which windows hold results that are not saved yet, by window label.
#[derive(Default)]
pub struct UnsavedResults {
    unsaved: Mutex<HashMap<String, bool>>,
    /// The windows whose user already agreed to lose the results in a quit that is going on.
    quit_agreed: Mutex<HashSet<String>>,
    /// The window the backend asked in a quit, while it has not answered (the first window is asked by the window itself, not by the
    /// backend, and is not tracked).
    quit_asking: Mutex<Option<String>>,
}

/// What the user wants to do when the window asks.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub enum Leave {
    /// Close this window.
    Close,
    /// Quit the app.
    Quit,
}

/// Whether a request to close the window `label` is held back for the confirmation.
pub fn holds_close(label: &str, unsaved: bool) -> bool {
    unsaved && is_work_label(label)
}

impl UnsavedResults {
    pub fn get(&self, label: &str) -> bool {
        self.map().get(label).copied().unwrap_or(false)
    }

    fn set(&self, label: &str, unsaved: bool) {
        self.map().insert(label.to_owned(), unsaved);
    }

    /// The window is gone. When it was the one a quit was asking and it closed without an answer, nobody continues that quit: it is
    /// called off like after a *Cancel* (the user did not agree to lose anything, so the app does not exit on its own), and the windows
    /// that had agreed are asked again by the next quit.
    pub fn forget(&self, label: &str) {
        self.map().remove(label);
        self.agreed().remove(label);
        let mut asking = self.asking();
        if asking.as_deref() == Some(label) {
            *asking = None;
            self.agreed().clear();
        }
    }

    /// The user of window `label` agreed to lose the results in a quit: it is not asked again. Returns the window to ask next (the first
    /// of `labels` with unsaved results that has not agreed), or none when the app can exit.
    fn agree_to_quit(&self, label: &str, labels: &[String]) -> Option<String> {
        self.agreed().insert(label.to_owned());
        let next = self.next_to_ask(labels);
        *self.asking() = next.clone();
        next
    }

    /// The window of the labels that hold unsaved results and have not yet agreed to a quit, the first of `labels` first.
    fn next_to_ask(&self, labels: &[String]) -> Option<String> {
        let agreed = self.agreed();
        labels
            .iter()
            .find(|label| self.get(label) && !agreed.contains(*label))
            .cloned()
    }

    fn map(&self) -> std::sync::MutexGuard<'_, HashMap<String, bool>> {
        self.unsaved.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn agreed(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        self.quit_agreed
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    fn asking(&self) -> std::sync::MutexGuard<'_, Option<String>> {
        self.quit_asking
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// The window reports whether it holds results that would be lost on closing.
#[tauri::command]
pub fn set_unsaved_results(unsaved: bool, window: Window, state: State<'_, UnsavedResults>) {
    state.set(window.label(), unsaved);
}

/// The user confirmed: close the window, or go on with the quit without holding it back again.
#[tauri::command]
pub fn leave_app(leave: Leave, window: Window, app: AppHandle, state: State<'_, UnsavedResults>) {
    match leave {
        Leave::Close => {
            state.set(window.label(), false);
            let _ = window.close();
        }
        Leave::Quit => match state.agree_to_quit(window.label(), &work_windows(&app)) {
            Some(next) => {
                if let Some(other) = app.get_webview_window(&next) {
                    let _ = other.unminimize();
                    let _ = other.set_focus();
                }
                let _ = app.emit_to(next.as_str(), "leave-requested", Leave::Quit);
            }
            None => app.exit(0),
        },
    }
}

/// The user kept the results when a window asked in a quit: the quit is off, and the next one asks everybody again.
#[tauri::command]
pub fn quit_cancelled(state: State<'_, UnsavedResults>) {
    state.agreed().clear();
    *state.asking() = None;
}

#[cfg(test)]
mod tests {
    use super::{Leave, UnsavedResults, holds_close};
    use crate::windows::MAIN_WINDOW;

    #[test]
    fn a_work_window_is_held_back_only_while_its_results_are_unsaved() {
        assert!(holds_close(MAIN_WINDOW, true));
        assert!(holds_close("work-2", true));
        assert!(!holds_close(MAIN_WINDOW, false));
        assert!(!holds_close("work-2", false));
    }

    #[test]
    fn the_help_window_always_closes() {
        assert!(!holds_close("help", true));
        assert!(!holds_close("settings", true));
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
        assert_eq!(serde_json::to_string(&Leave::Quit).unwrap(), "\"quit\"");
    }

    #[test]
    fn nothing_is_unsaved_at_the_start() {
        assert!(!UnsavedResults::default().get(MAIN_WINDOW));
    }

    #[test]
    fn every_window_has_its_own_flag() {
        let state = UnsavedResults::default();
        state.set("main", true);
        assert!(state.get("main"));
        assert!(!state.get("work-2"));
        state.forget("main");
        assert!(!state.get("main"));
    }

    fn labels(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn a_quit_asks_each_window_with_unsaved_results_once_and_skips_the_others() {
        let state = UnsavedResults::default();
        let windows = labels(&["main", "work-2", "work-3"]);
        state.set("main", true);
        state.set("work-3", true);
        assert_eq!(state.next_to_ask(&windows).as_deref(), Some("main"));
        state.agreed().insert("main".to_owned());
        assert_eq!(state.next_to_ask(&windows).as_deref(), Some("work-3"));
        state.agreed().insert("work-3".to_owned());
        assert_eq!(state.next_to_ask(&windows), None);
    }

    #[test]
    fn closing_the_window_that_is_asked_in_a_quit_calls_the_quit_off() {
        let state = UnsavedResults::default();
        let windows = labels(&["main", "work-2", "work-3"]);
        state.set("main", true);
        state.set("work-2", true);
        state.set("work-3", true);
        // main agreed, work-2 is asked, and its window is closed without an answer.
        assert_eq!(
            state.agree_to_quit("main", &windows).as_deref(),
            Some("work-2")
        );
        state.forget("work-2");
        // The quit is off: the next one asks main again, as after a Cancel.
        let after = labels(&["main", "work-3"]);
        assert_eq!(state.next_to_ask(&after).as_deref(), Some("main"));
    }

    #[test]
    fn closing_a_window_that_is_not_asked_leaves_a_quit_going() {
        let state = UnsavedResults::default();
        let windows = labels(&["main", "work-2", "work-3"]);
        state.set("main", true);
        state.set("work-2", true);
        state.set("work-3", true);
        assert_eq!(
            state.agree_to_quit("main", &windows).as_deref(),
            Some("work-2")
        );
        // work-3 is closed while work-2 is asked: main stays agreed, work-2 is still asked.
        state.forget("work-3");
        let after = labels(&["main", "work-2"]);
        assert_eq!(state.next_to_ask(&after).as_deref(), Some("work-2"));
    }

    #[test]
    fn the_last_agreement_leaves_nobody_to_ask() {
        let state = UnsavedResults::default();
        let windows = labels(&["main", "work-2"]);
        state.set("main", true);
        state.set("work-2", true);
        assert_eq!(
            state.agree_to_quit("main", &windows).as_deref(),
            Some("work-2")
        );
        assert_eq!(state.agree_to_quit("work-2", &windows), None);
        // Nobody is asked any more, so closing a window later does not touch the agreements.
        assert!(state.asking().is_none());
    }

    #[test]
    fn a_cancel_makes_the_next_quit_ask_everybody_again() {
        let state = UnsavedResults::default();
        let windows = labels(&["main", "work-2"]);
        state.set("main", true);
        state.set("work-2", true);
        state.agreed().insert("main".to_owned());
        assert_eq!(state.next_to_ask(&windows).as_deref(), Some("work-2"));
        state.agreed().clear();
        assert_eq!(state.next_to_ask(&windows).as_deref(), Some("main"));
        // The window that agreed keeps its results flagged: closing it later still asks.
        assert!(state.get("main"));
    }
}
