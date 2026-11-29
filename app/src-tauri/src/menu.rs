//! The native menu bar on macOS. The window stays the one place where actions live: a menu item only sends its id to
//! the frontend (`menu-action` event, ids in `app/src/logic/commands.ts`), and the frontend reports back which items are
//! enabled (`update_menu`). Windows and Linux keep the window without a menu bar; nothing here runs there.

use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::menu::{Menu, MenuItem, MenuItemKind, PredefinedMenuItem, Submenu, SubmenuBuilder};
use tauri::{App, AppHandle, Emitter, Manager, Wry};

/// The step ids and their names, in the order of the step bar (`viewSteps` in `app/src/logic/workflow.ts`).
const STEPS: [(&str, &str); 7] = [
    ("open", "Open"),
    ("alignpoints", "Alignpoints"),
    ("align", "Align"),
    ("limit", "Best Frames"),
    ("stack", "Stack"),
    ("wavelets", "Wavelets"),
    ("save", "Save"),
];

/// Zoom In shows as Cmd+plus. The main-keyboard plus is a different key on every layout (Shift+= on a US keyboard, the key
/// right of ü on a German one) and the string `Cmd+=` shows as another character there, so the menu names the plus of the number
/// pad; the window takes the keys of the main keyboard itself (`app/src/logic/keys.ts`: Cmd+plus and Cmd+=).
const ZOOM_IN_ACCELERATOR: &str = "Cmd+NumpadAdd";

/// Help: Cmd+Shift+/ is Cmd+Shift+ß on a German keyboard, so Help sits on a letter (`helpShortcut` in `app/src/logic/keys.ts`).
const HELP_ACCELERATOR: &str = "Cmd+Shift+H";

/// The items the frontend switches on and off, found by their id, and the open-recent list as it is shown now.
pub struct NativeMenu {
    items: HashMap<String, MenuItem<Wry>>,
    recent_menu: Submenu<Wry>,
    recent: Mutex<Vec<String>>,
}

/// What the frontend tells the menu: which ids are enabled, the name of the pause item and the recordings opened last.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuUpdate {
    enabled: HashMap<String, bool>,
    paused: bool,
    recent: Vec<String>,
}

/// Builds the menu bar and starts forwarding its clicks to the frontend. Called on macOS only.
pub fn install(app: &App) -> tauri::Result<()> {
    let handle = app.handle();
    let mut items: HashMap<String, MenuItem<Wry>> = HashMap::new();
    let mut item =
        |id: &str, text: &str, accelerator: Option<&str>| -> tauri::Result<MenuItem<Wry>> {
            let made = MenuItem::with_id(handle, id, text, true, accelerator)?;
            items.insert(id.to_owned(), made.clone());
            Ok(made)
        };

    let app_menu = SubmenuBuilder::new(handle, "Siderea Planets")
        // Opens the About dialog of the window (license, source code, third-party licenses), not the macOS about panel.
        .item(&item("about", "About Siderea Planets", None)?)
        .item(&item("checkForUpdates", "Check for Updates…", None)?)
        .separator()
        .item(&item("settings", "Settings…", Some("Cmd+,"))?)
        .separator()
        .services()
        .separator()
        .hide()
        .hide_others()
        .show_all()
        .separator()
        // Not the system Quit: macOS ends the process without asking, so the window could not confirm that results are lost. The
        // item goes through the window (command `quit`, leave.rs) like every other one.
        .item(&item("quit", "Quit Siderea Planets", Some("Cmd+Q"))?)
        .build()?;

    let recent_menu = SubmenuBuilder::new(handle, "Open Recent").build()?;
    let file_menu = SubmenuBuilder::new(handle, "File")
        .item(&item(
            "selectRecording",
            "Select Recording…",
            Some("Cmd+O"),
        )?)
        .item(&recent_menu)
        .item(&item("openProject", "Open Project…", None)?)
        .separator()
        .item(&item("saveImage", "Save Image…", Some("Cmd+S"))?)
        .item(&item("saveProject", "Save Project…", None)?)
        .separator()
        .close_window()
        .build()?;

    let edit_menu = SubmenuBuilder::new(handle, "Edit")
        .undo()
        .redo()
        .separator()
        .cut()
        .copy()
        .paste()
        .select_all()
        .build()?;

    let view_menu = SubmenuBuilder::new(handle, "View")
        .item(&item("zoomIn", "Zoom In", Some(ZOOM_IN_ACCELERATOR))?)
        .item(&item("zoomOut", "Zoom Out", Some("Cmd+-"))?)
        .item(&item("zoomFit", "Zoom to Fit", Some("Cmd+0"))?)
        .item(&item("zoomActual", "Actual Size", Some("Cmd+1"))?)
        .separator()
        .fullscreen()
        .build()?;

    let mut steps = SubmenuBuilder::new(handle, "Go to Step");
    for (number, (id, name)) in STEPS.iter().enumerate() {
        let accelerator = format!("Cmd+Alt+{}", number + 1);
        let entry = item(&format!("step:{id}"), name, Some(&accelerator))?;
        steps = steps.item(&entry);
    }
    let run_menu = SubmenuBuilder::new(handle, "Run")
        .item(&item("cancel", "Cancel", Some("Cmd+."))?)
        .item(&item("togglePause", "Pause", None)?)
        .separator()
        .item(&steps.build()?)
        .build()?;

    let window_menu = SubmenuBuilder::new(handle, "Window")
        .minimize()
        .maximize()
        .build()?;

    let help_menu = SubmenuBuilder::new(handle, "Help")
        .item(&item(
            "help",
            "Siderea Planets Help",
            Some(HELP_ACCELERATOR),
        )?)
        .build()?;

    let menu = Menu::with_items(
        handle,
        &[
            &app_menu,
            &file_menu,
            &edit_menu,
            &view_menu,
            &run_menu,
            &window_menu,
            &help_menu,
        ],
    )?;
    app.set_menu(menu)?;
    // macOS adds its window list and the help search to these two.
    #[cfg(target_os = "macos")]
    {
        window_menu.set_as_windows_menu_for_nsapp()?;
        help_menu.set_as_help_menu_for_nsapp()?;
    }

    app.on_menu_event(|app, event| {
        let _ = app.emit("menu-action", event.id().as_ref());
    });
    app.manage(NativeMenu {
        items,
        recent_menu,
        recent: Mutex::new(Vec::new()),
    });
    Ok(())
}

/// Enables and disables the items, names the pause item and rebuilds the Open Recent list when it changed. Does nothing
/// where there is no menu bar.
#[tauri::command]
pub fn update_menu(app: AppHandle, update: MenuUpdate) -> Result<(), String> {
    let Some(menu) = app.try_state::<NativeMenu>() else {
        return Ok(());
    };
    for (id, enabled) in &update.enabled {
        if let Some(item) = menu.items.get(id) {
            item.set_enabled(*enabled).map_err(|e| e.to_string())?;
        }
    }
    if let Some(pause) = menu.items.get("togglePause") {
        let text = if update.paused { "Resume" } else { "Pause" };
        pause.set_text(text).map_err(|e| e.to_string())?;
    }
    let mut shown = menu.recent.lock().map_err(|e| e.to_string())?;
    if *shown != update.recent {
        rebuild_recent(&app, &menu.recent_menu, &update.recent, &update.enabled)
            .map_err(|e| e.to_string())?;
        *shown = update.recent.clone();
    } else {
        // The list is the same, but a calculation may have started or ended: the entries are not in `items`.
        for (index, entry) in menu
            .recent_menu
            .items()
            .map_err(|e| e.to_string())?
            .iter()
            .enumerate()
        {
            if let MenuItemKind::MenuItem(item) = entry
                && item.id().as_ref().starts_with("recent:")
            {
                item.set_enabled(recent_enabled(&update.enabled, index))
                    .map_err(|e| e.to_string())?;
            }
        }
    }
    Ok(())
}

/// Whether the entry `recent:<index>` of Open Recent is enabled. The frontend sends every id; one it does not name stays enabled.
fn recent_enabled(enabled: &HashMap<String, bool>, index: usize) -> bool {
    enabled
        .get(&format!("recent:{index}"))
        .copied()
        .unwrap_or(true)
}

/// The id of the item at the end of Open Recent that empties the list (command `clearRecent`, `app/src/logic/commands.ts`).
const CLEAR_RECENT_ID: &str = "clearRecent";

/// One row of Open Recent.
#[derive(Debug, PartialEq, Eq)]
enum RecentRow {
    /// The dimmed note that stands in for an empty list.
    Note(&'static str),
    /// A recording, `recent:<index>`.
    Entry {
        id: String,
        text: String,
        enabled: bool,
    },
    Separator,
    /// Clear Menu: dimmed while there is nothing to clear.
    Clear {
        enabled: bool,
    },
}

/// The rows of Open Recent: one per recording or the note, then a separator and Clear Menu (as the macOS Open Recent menus have it).
fn recent_rows(labels: &[String], enabled: &HashMap<String, bool>) -> Vec<RecentRow> {
    let mut rows = Vec::new();
    if labels.is_empty() {
        rows.push(RecentRow::Note("No Recent Recordings"));
    }
    for (index, label) in labels.iter().enumerate() {
        rows.push(RecentRow::Entry {
            id: format!("recent:{index}"),
            text: label.clone(),
            enabled: recent_enabled(enabled, index),
        });
    }
    rows.push(RecentRow::Separator);
    rows.push(RecentRow::Clear {
        enabled: !labels.is_empty(),
    });
    rows
}

/// Replaces the entries of Open Recent with [`recent_rows`].
fn rebuild_recent(
    app: &AppHandle,
    submenu: &Submenu<Wry>,
    labels: &[String],
    enabled: &HashMap<String, bool>,
) -> tauri::Result<()> {
    for entry in submenu.items()? {
        match entry {
            MenuItemKind::MenuItem(item) => submenu.remove(&item)?,
            MenuItemKind::Submenu(item) => submenu.remove(&item)?,
            MenuItemKind::Predefined(item) => submenu.remove(&item)?,
            MenuItemKind::Check(item) => submenu.remove(&item)?,
            MenuItemKind::Icon(item) => submenu.remove(&item)?,
        }
    }
    for row in recent_rows(labels, enabled) {
        match row {
            RecentRow::Note(text) => {
                submenu.append(&MenuItem::new(app, text, false, None::<&str>)?)?
            }
            RecentRow::Entry { id, text, enabled } => {
                submenu.append(&MenuItem::with_id(app, id, text, enabled, None::<&str>)?)?
            }
            RecentRow::Separator => submenu.append(&PredefinedMenuItem::separator(app)?)?,
            RecentRow::Clear { enabled } => submenu.append(&MenuItem::with_id(
                app,
                CLEAR_RECENT_ID,
                "Clear Menu",
                enabled,
                None::<&str>,
            )?)?,
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        HELP_ACCELERATOR, RecentRow, STEPS, ZOOM_IN_ACCELERATOR, recent_enabled, recent_rows,
    };
    use muda::accelerator::{Accelerator, Code, Modifiers};
    use std::collections::HashMap;

    fn parse(text: &str) -> Accelerator {
        text.parse()
            .unwrap_or_else(|e| panic!("{text} does not parse: {e}"))
    }

    #[test]
    fn zoom_in_is_shown_as_cmd_plus_and_not_as_the_equals_key() {
        let zoom_in = parse(ZOOM_IN_ACCELERATOR);
        assert_eq!(zoom_in.key(), Code::NumpadAdd);
        assert_eq!(zoom_in.modifiers(), Modifiers::META);
    }

    #[test]
    fn help_sits_on_a_letter_so_that_it_is_the_same_key_on_a_us_and_a_german_keyboard() {
        let help = parse(HELP_ACCELERATOR);
        assert_eq!(help.key(), Code::KeyH);
        assert_eq!(help.modifiers(), Modifiers::META | Modifiers::SHIFT);
    }

    #[test]
    fn open_recent_follows_the_enabled_flags_of_the_frontend() {
        let enabled = HashMap::from([
            ("recent:0".to_owned(), false),
            ("recent:1".to_owned(), true),
        ]);
        assert!(!recent_enabled(&enabled, 0));
        assert!(recent_enabled(&enabled, 1));
        assert!(recent_enabled(&enabled, 2));
    }

    fn labels(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    #[test]
    fn open_recent_ends_with_clear_menu_after_the_recordings() {
        let rows = recent_rows(&labels(&["a.ser", "b.ser"]), &HashMap::new());
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[2], RecentRow::Separator);
        assert_eq!(rows[3], RecentRow::Clear { enabled: true });
    }

    #[test]
    fn clear_menu_is_dimmed_while_the_list_is_empty() {
        let rows = recent_rows(&[], &HashMap::new());
        assert_eq!(rows[0], RecentRow::Note("No Recent Recordings"));
        assert_eq!(rows[2], RecentRow::Clear { enabled: false });
    }

    #[test]
    fn the_quit_item_has_cmd_q() {
        assert_eq!(parse("Cmd+Q").key(), Code::KeyQ);
    }

    #[test]
    fn go_to_step_names_the_steps_as_the_step_bar_does() {
        let names: Vec<&str> = STEPS.iter().map(|(_, name)| *name).collect();
        assert_eq!(
            names,
            [
                "Open",
                "Alignpoints",
                "Align",
                "Best Frames",
                "Stack",
                "Wavelets",
                "Save"
            ]
        );
    }
}
