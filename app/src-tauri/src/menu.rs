//! The native menu bar on macOS. The window stays the one place where actions live: a menu item only sends its id to
//! the frontend (`menu-action` event, ids in `app/src/logic/commands.ts`), and the frontend reports back which items are
//! enabled (`update_menu`). Windows and Linux keep the window without a menu bar; nothing here runs there.
//!
//! The texts come from the language files of the window (`lang.rs`). When the language changes the whole menu is built again
//! ([`relabel`]) and the last state the frontend reported is applied to it.
//!
//! With several work windows (PLANETS-33) there is still one menu bar. It shows the state of the *active* window, the work window that
//! had the focus last (`windows.rs`): every window reports its state, the backend keeps the last one of each, and applies the one of
//! the active window whenever it changes hands or that window reports. A click on a menu item goes to the active window only.

use crate::lang::{CurrentLanguage, Language, text};
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Mutex;
use tauri::menu::{
    CheckMenuItem, Menu, MenuItem, MenuItemKind, PredefinedMenuItem, Submenu, SubmenuBuilder,
};
use tauri::{App, AppHandle, Emitter, Manager, Window, Wry};

/// New Window: Cmd+Shift+N (Ctrl+Shift+N on Windows and Linux, `app/src/logic/keys.ts`).
const NEW_WINDOW_ACCELERATOR: &str = "Cmd+Shift+N";

/// The step ids in the order of the step bar (`viewSteps` in `app/src/logic/workflow.ts`); the names are the messages
/// `steps.label.<id>` of the language files.
const STEPS: [&str; 7] = [
    "open",
    "alignpoints",
    "align",
    "limit",
    "stack",
    "wavelets",
    "save",
];

/// Zoom In shows as Cmd+plus. The main-keyboard plus is a different key on every layout (Shift+= on a US keyboard, the key
/// right of ü on a German one) and the string `Cmd+=` shows as another character there, so the menu names the plus of the number
/// pad; the window takes the keys of the main keyboard itself (`app/src/logic/keys.ts`: Cmd+plus and Cmd+=).
const ZOOM_IN_ACCELERATOR: &str = "Cmd+NumpadAdd";

/// Help: Cmd+Shift+/ is Cmd+Shift+ß on a German keyboard, so Help sits on a letter (`helpShortcut` in `app/src/logic/keys.ts`).
const HELP_ACCELERATOR: &str = "Cmd+Shift+H";

/// Pause and Resume: Cmd+P (the app has nothing to print, so the key is free).
const PAUSE_ACCELERATOR: &str = "Cmd+P";

/// Previous Frame and Next Frame: Option+Cmd and the arrow keys. Cmd+[ and Cmd+] are the obvious keys, but a German keyboard types
/// "[" as Option+5, so Cmd+[ there is Option+Cmd+5, which is Go to Step 5; the arrow keys sit in the same place on every layout.
const PREVIOUS_FRAME_ACCELERATOR: &str = "Cmd+Alt+Left";
const NEXT_FRAME_ACCELERATOR: &str = "Cmd+Alt+Right";

/// The menu bar as it is built now: the items the frontend switches on and off, found by their id, and the lists that are rebuilt as
/// they are shown now: Open Recent and View > Show Image. `states` is the last state each work window reported.
struct Built {
    items: HashMap<String, MenuItem<Wry>>,
    recent_menu: Submenu<Wry>,
    show_menu: Submenu<Wry>,
    shown_recent: Vec<String>,
    shown_show: Vec<ShowEntry>,
    states: MenuStates,
}

/// The menu bar in the state of the app.
pub struct NativeMenu(Mutex<Built>);

/// One check mark of View > Show Image: the id comes back as `menu-action` (`show:<setting>`).
#[derive(Clone, Debug, Deserialize, PartialEq)]
pub struct ShowEntry {
    id: String,
    title: String,
    checked: bool,
    enabled: bool,
}

/// What the frontend tells the menu: which ids are enabled, the name of the pause item, the recordings opened last (each already
/// with its folder, a native menu has no tooltip) and the check marks of Show Image for the image on screen.
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MenuUpdate {
    enabled: HashMap<String, bool>,
    paused: bool,
    recent: Vec<String>,
    show: Vec<ShowEntry>,
}

/// The last state each work window reported, by window label. Kept apart from the menu items so that which state reaches the menu bar
/// can be decided (and tested) without an app.
#[derive(Default)]
struct MenuStates {
    by_window: HashMap<String, MenuUpdate>,
}

impl MenuStates {
    /// A window reports its state. It is kept; the result is the state to put on the menu bar now, which is the reported one when the
    /// window is the active one, else nothing (the menu bar keeps showing the active window).
    fn report(
        &mut self,
        label: &str,
        update: MenuUpdate,
        active: Option<&str>,
    ) -> Option<MenuUpdate> {
        self.by_window.insert(label.to_owned(), update.clone());
        (active == Some(label)).then_some(update)
    }

    /// The state the window reported last; none when it has not reported yet.
    fn of(&self, label: &str) -> Option<&MenuUpdate> {
        self.by_window.get(label)
    }

    /// The window is gone.
    fn forget(&mut self, label: &str) {
        self.by_window.remove(label);
    }
}

/// The window a click on a menu item goes to: the active work window, else the first one.
fn click_target(active: Option<String>) -> String {
    active.unwrap_or_else(|| crate::windows::MAIN_WINDOW.to_owned())
}

/// Builds the menu bar in a language. The menu is not set yet.
fn build(handle: &AppHandle, language: Language) -> tauri::Result<(Menu<Wry>, Built)> {
    let tr = |key: &str| text(language, key);
    let mut items: HashMap<String, MenuItem<Wry>> = HashMap::new();
    let mut item =
        |id: &str, label: &str, accelerator: Option<&str>| -> tauri::Result<MenuItem<Wry>> {
            let made = MenuItem::with_id(handle, id, label, true, accelerator)?;
            items.insert(id.to_owned(), made.clone());
            Ok(made)
        };

    let app_menu = SubmenuBuilder::new(handle, "Siderea Planets")
        // Opens the About dialog of the window (license, source code, third-party licenses), not the macOS about panel.
        .item(&item("about", &tr("menu.about"), None)?)
        .item(&item("checkForUpdates", &tr("menu.checkForUpdates"), None)?)
        .separator()
        .item(&item("settings", &tr("menu.settings"), Some("Cmd+,"))?)
        .separator()
        .services_with_text(tr("menu.services"))
        .separator()
        .hide_with_text(tr("menu.hide"))
        .hide_others_with_text(tr("menu.hideOthers"))
        .show_all_with_text(tr("menu.showAll"))
        .separator()
        // Not the system Quit: macOS ends the process without asking, so the window could not confirm that results are lost. The
        // item goes through the window (command `quit`, leave.rs) like every other one.
        .item(&item("quit", &tr("menu.quit"), Some("Cmd+Q"))?)
        .build()?;

    let recent_menu = SubmenuBuilder::new(handle, tr("menu.openRecent")).build()?;
    let show_menu = SubmenuBuilder::new(handle, tr("menu.showImage")).build()?;
    rebuild_show(handle, language, &show_menu, &[])?;
    let file_menu = SubmenuBuilder::new(handle, tr("menu.file"))
        .item(&item("newProject", &tr("menu.newProject"), Some("Cmd+N"))?)
        .item(&item(
            "newWindow",
            &tr("menu.newWindow"),
            Some(NEW_WINDOW_ACCELERATOR),
        )?)
        .separator()
        .item(&item(
            "selectRecording",
            &tr("menu.selectRecording"),
            Some("Cmd+O"),
        )?)
        .item(&recent_menu)
        .item(&item("openProject", &tr("menu.openProject"), None)?)
        .separator()
        .item(&item("saveImage", &tr("menu.saveImage"), Some("Cmd+S"))?)
        .item(&item("saveProject", &tr("menu.saveProject"), None)?)
        .separator()
        .close_window_with_text(tr("menu.closeWindow"))
        .build()?;

    let edit_menu = SubmenuBuilder::new(handle, tr("menu.edit"))
        .undo_with_text(tr("menu.undo"))
        .redo_with_text(tr("menu.redo"))
        .separator()
        .cut_with_text(tr("menu.cut"))
        .copy_with_text(tr("menu.copy"))
        .paste_with_text(tr("menu.paste"))
        .select_all_with_text(tr("menu.selectAll"))
        .build()?;

    let view_menu = SubmenuBuilder::new(handle, tr("menu.view"))
        .item(&item(
            "zoomIn",
            &tr("menu.zoomIn"),
            Some(ZOOM_IN_ACCELERATOR),
        )?)
        .item(&item("zoomOut", &tr("menu.zoomOut"), Some("Cmd+-"))?)
        .item(&item("zoomFit", &tr("menu.zoomFit"), Some("Cmd+0"))?)
        .item(&item("zoomActual", &tr("menu.zoomActual"), Some("Cmd+1"))?)
        .separator()
        .item(&item(
            "prevFrame",
            &tr("menu.prevFrame"),
            Some(PREVIOUS_FRAME_ACCELERATOR),
        )?)
        .item(&item(
            "nextFrame",
            &tr("menu.nextFrame"),
            Some(NEXT_FRAME_ACCELERATOR),
        )?)
        .separator()
        .item(&show_menu)
        .separator()
        .fullscreen_with_text(tr("menu.fullscreen"))
        .build()?;

    let mut steps = SubmenuBuilder::new(handle, tr("menu.goToStep"));
    for (number, id) in STEPS.iter().enumerate() {
        let accelerator = format!("Cmd+Alt+{}", number + 1);
        let entry = item(
            &format!("step:{id}"),
            &tr(&format!("steps.label.{id}")),
            Some(&accelerator),
        )?;
        steps = steps.item(&entry);
    }
    let run_menu = SubmenuBuilder::new(handle, tr("menu.run"))
        .item(&item("cancel", &tr("menu.cancel"), Some("Cmd+."))?)
        .item(&item(
            "togglePause",
            &tr("menu.pause"),
            Some(PAUSE_ACCELERATOR),
        )?)
        .separator()
        .item(&steps.build()?)
        .build()?;

    let window_menu = SubmenuBuilder::new(handle, tr("menu.window"))
        .minimize_with_text(tr("menu.minimize"))
        .maximize_with_text(tr("menu.zoom"))
        .build()?;

    let help_menu = SubmenuBuilder::new(handle, tr("menu.help"))
        .item(&item("help", &tr("menu.helpItem"), Some(HELP_ACCELERATOR))?)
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
    // macOS adds its window list and the help search to these two.
    #[cfg(target_os = "macos")]
    {
        window_menu.set_as_windows_menu_for_nsapp()?;
        help_menu.set_as_help_menu_for_nsapp()?;
    }
    Ok((
        menu,
        Built {
            items,
            recent_menu,
            show_menu,
            shown_recent: Vec::new(),
            shown_show: Vec::new(),
            states: MenuStates::default(),
        },
    ))
}

/// Builds the menu bar in a language and starts forwarding its clicks to the frontend. Called on macOS only.
pub fn install(app: &App, language: Language) -> tauri::Result<()> {
    let handle = app.handle();
    let (menu, built) = build(handle, language)?;
    app.set_menu(menu)?;
    // A click goes to the active work window, also while the Help or Settings window has the focus.
    app.on_menu_event(|app, event| {
        let target = click_target(crate::windows::active_work_window(app));
        let _ = app.emit_to(target.as_str(), "menu-action", event.id().as_ref());
    });
    app.manage(NativeMenu(Mutex::new(built)));
    Ok(())
}

/// The language changed: the menu bar is built again in it and gets the state the frontend reported last. Does nothing where there is
/// no menu bar.
pub fn relabel(app: &AppHandle, language: Language) -> tauri::Result<()> {
    let Some(menu) = app.try_state::<NativeMenu>() else {
        return Ok(());
    };
    let (new_menu, mut built) = build(app, language)?;
    // A lock that another thread poisoned still holds a menu that can be replaced.
    let mut current = menu
        .0
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    built.states = std::mem::take(&mut current.states);
    app.set_menu(new_menu)?;
    let update =
        crate::windows::active_work_window(app).and_then(|label| built.states.of(&label).cloned());
    if let Some(update) = update {
        apply(app, language, &mut built, &update)?;
    }
    *current = built;
    Ok(())
}

/// A work window reports its state: it is kept, and put on the menu bar when the window is the active one (a window that reports
/// before any window has the focus becomes the active one). Does nothing where there is no menu bar.
#[tauri::command]
pub fn update_menu(app: AppHandle, window: Window, update: MenuUpdate) -> Result<(), String> {
    let Some(menu) = app.try_state::<NativeMenu>() else {
        return Ok(());
    };
    let label = window.label().to_owned();
    app.state::<crate::windows::ActiveWindow>()
        .claim_if_none(&label);
    let language = app
        .try_state::<CurrentLanguage>()
        .map_or(Language::En, |l| l.get());
    let mut built = menu.0.lock().map_err(|e| e.to_string())?;
    let active = crate::windows::active_work_window(&app);
    if let Some(update) = built.states.report(&label, update, active.as_deref()) {
        apply(&app, language, &mut built, &update).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// A window became the active one: the menu bar shows the state it reported last (nothing changes until it reports, when it has not).
pub fn show_state_of(app: &AppHandle, label: &str) {
    let Some(menu) = app.try_state::<NativeMenu>() else {
        return;
    };
    let language = app
        .try_state::<CurrentLanguage>()
        .map_or(Language::En, |l| l.get());
    let mut built = menu
        .0
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(update) = built.states.of(label).cloned() {
        let _ = apply(app, language, &mut built, &update);
    }
}

/// A window is gone: its state is not kept.
pub fn forget_state_of(app: &AppHandle, label: &str) {
    if let Some(menu) = app.try_state::<NativeMenu>() {
        menu.0
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .states
            .forget(label);
    }
}

/// Puts a state of the frontend on the menu bar.
fn apply(
    app: &AppHandle,
    language: Language,
    built: &mut Built,
    update: &MenuUpdate,
) -> tauri::Result<()> {
    for (id, enabled) in &update.enabled {
        if let Some(item) = built.items.get(id) {
            item.set_enabled(*enabled)?;
        }
    }
    if let Some(pause) = built.items.get("togglePause") {
        let key = if update.paused {
            "menu.resume"
        } else {
            "menu.pause"
        };
        pause.set_text(text(language, key))?;
    }
    if built.shown_show != update.show {
        rebuild_show(app, language, &built.show_menu, &update.show)?;
        built.shown_show = update.show.clone();
    }
    if built.shown_recent != update.recent {
        rebuild_recent(
            app,
            language,
            &built.recent_menu,
            &update.recent,
            &update.enabled,
        )?;
        built.shown_recent = update.recent.clone();
    } else {
        // The list is the same, but a calculation may have started or ended: the entries are not in `items`.
        for (index, entry) in built.recent_menu.items()?.iter().enumerate() {
            if let MenuItemKind::MenuItem(item) = entry
                && item.id().as_ref().starts_with("recent:")
            {
                item.set_enabled(recent_enabled(&update.enabled, index))?;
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
    Note,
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
        rows.push(RecentRow::Note);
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
    language: Language,
    submenu: &Submenu<Wry>,
    labels: &[String],
    enabled: &HashMap<String, bool>,
) -> tauri::Result<()> {
    clear(submenu)?;
    for row in recent_rows(labels, enabled) {
        match row {
            RecentRow::Note => submenu.append(&MenuItem::new(
                app,
                text(language, "menu.noRecent"),
                false,
                None::<&str>,
            )?)?,
            RecentRow::Entry { id, text, enabled } => {
                submenu.append(&MenuItem::with_id(app, id, text, enabled, None::<&str>)?)?
            }
            RecentRow::Separator => submenu.append(&PredefinedMenuItem::separator(app)?)?,
            RecentRow::Clear { enabled } => submenu.append(&MenuItem::with_id(
                app,
                CLEAR_RECENT_ID,
                text(language, "menu.clearMenu"),
                enabled,
                None::<&str>,
            )?)?,
        }
    }
    Ok(())
}

/// Removes every entry of a submenu.
fn clear(submenu: &Submenu<Wry>) -> tauri::Result<()> {
    for entry in submenu.items()? {
        match entry {
            MenuItemKind::MenuItem(item) => submenu.remove(&item)?,
            MenuItemKind::Submenu(item) => submenu.remove(&item)?,
            MenuItemKind::Predefined(item) => submenu.remove(&item)?,
            MenuItemKind::Check(item) => submenu.remove(&item)?,
            MenuItemKind::Icon(item) => submenu.remove(&item)?,
        }
    }
    Ok(())
}

/// Replaces the entries of View > Show Image: one check mark per entry, or a dimmed note while the image area has no Show menu.
fn rebuild_show(
    app: &AppHandle,
    language: Language,
    submenu: &Submenu<Wry>,
    entries: &[ShowEntry],
) -> tauri::Result<()> {
    clear(submenu)?;
    if entries.is_empty() {
        submenu.append(&MenuItem::new(
            app,
            text(language, "menu.nothingToShow"),
            false,
            None::<&str>,
        )?)?;
    }
    for entry in entries {
        submenu.append(&CheckMenuItem::with_id(
            app,
            &entry.id,
            &entry.title,
            entry.enabled,
            entry.checked,
            None::<&str>,
        )?)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        HELP_ACCELERATOR, MenuStates, MenuUpdate, NEW_WINDOW_ACCELERATOR, NEXT_FRAME_ACCELERATOR,
        PAUSE_ACCELERATOR, PREVIOUS_FRAME_ACCELERATOR, RecentRow, STEPS, ZOOM_IN_ACCELERATOR,
        click_target, recent_enabled, recent_rows,
    };
    use crate::lang::{Language, text};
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
    fn pause_sits_on_cmd_p() {
        let pause = parse(PAUSE_ACCELERATOR);
        assert_eq!(pause.key(), Code::KeyP);
        assert_eq!(pause.modifiers(), Modifiers::META);
    }

    #[test]
    fn the_frame_keys_are_option_cmd_and_the_arrows_because_cmd_bracket_is_option_cmd_5_on_a_german_keyboard()
     {
        let previous = parse(PREVIOUS_FRAME_ACCELERATOR);
        let next = parse(NEXT_FRAME_ACCELERATOR);
        assert_eq!(previous.key(), Code::ArrowLeft);
        assert_eq!(next.key(), Code::ArrowRight);
        assert_eq!(previous.modifiers(), Modifiers::META | Modifiers::ALT);
        assert_eq!(next.modifiers(), Modifiers::META | Modifiers::ALT);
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
        assert_eq!(rows[0], RecentRow::Note);
        assert_eq!(rows[2], RecentRow::Clear { enabled: false });
    }

    #[test]
    fn new_window_sits_on_cmd_shift_n() {
        let accelerator = parse(NEW_WINDOW_ACCELERATOR);
        assert_eq!(accelerator.key(), Code::KeyN);
        assert_eq!(accelerator.modifiers(), Modifiers::META | Modifiers::SHIFT);
    }

    #[test]
    fn the_quit_item_has_cmd_q() {
        assert_eq!(parse("Cmd+Q").key(), Code::KeyQ);
    }

    #[test]
    fn go_to_step_names_the_steps_as_the_step_bar_does_in_every_language() {
        // The names are the messages of the step bar (`steps.label.<id>`), in the language of the menu.
        for language in Language::ALL {
            let names: Vec<String> = STEPS
                .iter()
                .map(|id| text(language, &format!("steps.label.{id}")))
                .collect();
            assert!(
                names.iter().all(|name| !name.starts_with("steps.label.")),
                "{}: {names:?}",
                language.code()
            );
        }
        let english: Vec<String> = STEPS
            .iter()
            .map(|id| text(Language::En, &format!("steps.label.{id}")))
            .collect();
        assert_eq!(
            english,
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

    #[test]
    fn every_text_the_menu_asks_for_exists_in_every_language() {
        for language in Language::ALL {
            for key in [
                "menu.about",
                "menu.checkForUpdates",
                "menu.settings",
                "menu.services",
                "menu.hide",
                "menu.hideOthers",
                "menu.showAll",
                "menu.quit",
                "menu.file",
                "menu.newProject",
                "menu.newWindow",
                "menu.selectRecording",
                "menu.openRecent",
                "menu.openProject",
                "menu.saveImage",
                "menu.saveProject",
                "menu.closeWindow",
                "menu.noRecent",
                "menu.clearMenu",
                "menu.edit",
                "menu.undo",
                "menu.redo",
                "menu.cut",
                "menu.copy",
                "menu.paste",
                "menu.selectAll",
                "menu.view",
                "menu.zoomIn",
                "menu.zoomOut",
                "menu.zoomFit",
                "menu.zoomActual",
                "menu.prevFrame",
                "menu.nextFrame",
                "menu.showImage",
                "menu.nothingToShow",
                "menu.fullscreen",
                "menu.run",
                "menu.cancel",
                "menu.pause",
                "menu.resume",
                "menu.goToStep",
                "menu.window",
                "menu.minimize",
                "menu.zoom",
                "menu.help",
                "menu.helpItem",
            ] {
                assert_ne!(text(language, key), key, "{} {key}", language.code());
            }
        }
    }

    /// A state that is told apart from another by its `paused` flag and its recent list.
    fn state(paused: bool, recent: &str) -> MenuUpdate {
        MenuUpdate {
            enabled: HashMap::new(),
            paused,
            recent: vec![recent.to_owned()],
            show: Vec::new(),
        }
    }

    #[test]
    fn only_the_state_of_the_active_window_reaches_the_menu_bar() {
        let mut states = MenuStates::default();
        let shown = states.report("main", state(false, "a.ser"), Some("main"));
        assert_eq!(shown.map(|s| s.recent), Some(vec!["a.ser".to_owned()]));
        // A second window reports while the first one is active: it is kept, not shown.
        assert!(
            states
                .report("work-2", state(true, "b.ser"), Some("main"))
                .is_none()
        );
        assert_eq!(states.of("work-2").map(|s| s.paused), Some(true));
        // The first window is still as it reported.
        assert_eq!(states.of("main").map(|s| s.paused), Some(false));
    }

    #[test]
    fn a_report_is_not_shown_while_no_window_is_active() {
        let mut states = MenuStates::default();
        assert!(states.report("main", state(false, "a.ser"), None).is_none());
        assert!(states.of("main").is_some());
    }

    #[test]
    fn a_focus_change_shows_the_state_the_new_window_reported_last() {
        let mut states = MenuStates::default();
        states.report("main", state(false, "a.ser"), Some("main"));
        states.report("work-2", state(true, "b.ser"), Some("main"));
        states.report("work-2", state(true, "c.ser"), Some("main"));
        // work-2 gets the focus: its last report is the one to show.
        let shown = states.of("work-2").expect("work-2 reported");
        assert_eq!(shown.recent, ["c.ser"]);
        assert!(shown.paused);
        // A window that never reported has nothing to show.
        assert!(states.of("work-3").is_none());
    }

    #[test]
    fn a_closed_window_leaves_no_state_and_the_next_one_shows_its_own() {
        let mut states = MenuStates::default();
        states.report("main", state(false, "a.ser"), Some("main"));
        states.report("work-2", state(true, "b.ser"), Some("main"));
        states.forget("work-2");
        assert!(states.of("work-2").is_none());
        assert_eq!(
            states.of("main").map(|s| s.recent.clone()),
            Some(vec!["a.ser".to_owned()])
        );
        // Forgetting a window that never reported is harmless.
        states.forget("work-9");
    }

    #[test]
    fn a_menu_click_goes_to_the_active_window_else_to_main() {
        assert_eq!(click_target(Some("work-3".to_owned())), "work-3");
        assert_eq!(click_target(None), "main");
    }
}
