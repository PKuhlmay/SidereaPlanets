//! The language of the shell (PLANETS-28): the texts the Rust side shows itself, which are the native menu bar and the titles of the
//! file dialogs. They are not kept here: the tables are the JSON files of the window (`app/src/locales/<language>/menu.json`,
//! `shell.json` and the step names of `steps.json`), read at build time, so there is one source for the texts and the translators
//! work in one place. The window tells the language with the command [`set_language`]; it is kept in a file of the app's
//! configuration folder, so the menu bar is in the right language from the first moment of the next start.

use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};
use tauri::{AppHandle, Manager, State};

/// The languages of the interface, as the window names them (`LANGUAGES` in `app/src/i18n/index.ts`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Language {
    En,
    De,
    Fr,
    It,
    Es,
}

impl Language {
    pub const ALL: [Language; 5] = [
        Language::En,
        Language::De,
        Language::Fr,
        Language::It,
        Language::Es,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Language::En => "en",
            Language::De => "de",
            Language::Fr => "fr",
            Language::It => "it",
            Language::Es => "es",
        }
    }

    /// The language of a code such as `de`; `None` for one the app does not have.
    pub fn from_code(code: &str) -> Option<Language> {
        Language::ALL.into_iter().find(|l| l.code() == code.trim())
    }
}

/// The files of one language that the shell reads: the menu bar, its own texts and the names of the steps.
macro_rules! tables {
    ($language:literal) => {
        [
            include_str!(concat!("../../src/locales/", $language, "/menu.json")),
            include_str!(concat!("../../src/locales/", $language, "/shell.json")),
            include_str!(concat!("../../src/locales/", $language, "/steps.json")),
        ]
    };
}

fn sources(language: Language) -> [&'static str; 3] {
    match language {
        Language::En => tables!("en"),
        Language::De => tables!("de"),
        Language::Fr => tables!("fr"),
        Language::It => tables!("it"),
        Language::Es => tables!("es"),
    }
}

/// All text messages of a language by key. Messages with several forms (plurals) are not texts and are left out.
fn parse(language: Language) -> HashMap<String, String> {
    let mut table = HashMap::new();
    for source in sources(language) {
        let parsed: HashMap<String, Value> =
            serde_json::from_str(source).expect("a language file is not valid JSON");
        for (key, value) in parsed {
            if let Value::String(text) = value {
                table.insert(key, text);
            }
        }
    }
    table
}

static TABLES: LazyLock<HashMap<Language, HashMap<String, String>>> =
    LazyLock::new(|| Language::ALL.into_iter().map(|l| (l, parse(l))).collect());

/// The text of a key in a language; English where the language has none, the key itself where nothing has.
pub fn text(language: Language, key: &str) -> String {
    TABLES
        .get(&language)
        .and_then(|table| table.get(key))
        .or_else(|| TABLES.get(&Language::En).and_then(|table| table.get(key)))
        .map_or_else(|| key.to_owned(), Clone::clone)
}

/// The keys of a language (for the test that every language has the same ones).
#[cfg(test)]
pub fn keys(language: Language) -> std::collections::BTreeSet<String> {
    TABLES[&language].keys().cloned().collect()
}

/// The language the shell speaks now.
pub struct CurrentLanguage(Mutex<Language>);

impl CurrentLanguage {
    pub fn new(language: Language) -> Self {
        CurrentLanguage(Mutex::new(language))
    }

    pub fn get(&self) -> Language {
        self.0.lock().map(|l| *l).unwrap_or(Language::En)
    }
}

const FILE: &str = "language";

fn file(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|dir| dir.join(FILE))
}

/// The language kept by the last run; English before the window has told one.
pub fn saved(app: &AppHandle) -> Language {
    file(app)
        .and_then(|path| std::fs::read_to_string(path).ok())
        .and_then(|code| Language::from_code(&code))
        .unwrap_or(Language::En)
}

fn remember(app: &AppHandle, language: Language) {
    if let Some(path) = file(app) {
        if let Some(dir) = path.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(path, language.code());
    }
}

/// The window changed the language (or tells the one it starts with): the menu bar follows, and the choice is kept for the next start.
#[tauri::command]
pub fn set_language(
    language: String,
    app: AppHandle,
    current: State<'_, CurrentLanguage>,
) -> Result<(), String> {
    let language =
        Language::from_code(&language).ok_or_else(|| format!("unknown language {language}"))?;
    {
        let mut shown = current.0.lock().map_err(|e| e.to_string())?;
        if *shown == language {
            return Ok(());
        }
        *shown = language;
    }
    remember(&app, language);
    crate::menu::relabel(&app, language).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::{Language, keys, text};

    #[test]
    fn every_language_has_the_same_keys_as_english() {
        let english = keys(Language::En);
        assert!(!english.is_empty());
        for language in Language::ALL {
            assert_eq!(keys(language), english, "{}", language.code());
        }
    }

    #[test]
    fn codes_round_trip_and_unknown_ones_are_refused() {
        for language in Language::ALL {
            assert_eq!(Language::from_code(language.code()), Some(language));
        }
        assert_eq!(Language::from_code("de\n"), Some(Language::De));
        assert_eq!(Language::from_code("xx"), None);
    }

    #[test]
    fn a_text_comes_from_its_language() {
        assert_eq!(text(Language::En, "menu.file"), "File");
        assert_ne!(text(Language::De, "menu.file"), "File");
    }

    #[test]
    fn a_missing_key_gives_the_key() {
        assert_eq!(text(Language::De, "menu.noSuchKey"), "menu.noSuchKey");
    }
}
