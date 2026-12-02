//! The folder Siderea Stack and Siderea Viewer share through iCloud Drive (PLANETS-36, `docs/formats.md`, section "Siderea").
//!
//! Siderea Stack creates it; Siderea Planets writes straight into it, so no entitlement and no bridge to the system is needed. It
//! exists on the Mac only; elsewhere there is no folder and *Save image* has nothing to send to.

use planets_session::MirrorTarget;
use std::path::{Path, PathBuf};

/// The folder of Siderea inside iCloud Drive, relative to the home folder.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
const ICLOUD_FOLDER: &str = "Library/Mobile Documents/iCloud~de~kuhlmay~siderea/Documents";

/// The root of the mirror folders below `home`.
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn root_in(home: &Path) -> PathBuf {
    home.join(ICLOUD_FOLDER)
}

/// The root of the mirror folders, whether or not it exists yet; `None` where the platform has none.
#[cfg(target_os = "macos")]
fn root() -> Option<PathBuf> {
    std::env::var_os("HOME").map(|home| root_in(Path::new(&home)))
}

#[cfg(not(target_os = "macos"))]
fn root() -> Option<PathBuf> {
    None
}

/// The target of a send for the recording called `recording_name`.
pub(crate) fn target(recording_name: String) -> MirrorTarget {
    MirrorTarget {
        root: root(),
        recording_name,
    }
}

/// Whether Save Image can send to Siderea: the folder exists (Siderea Stack made it once, iCloud Drive is on).
#[tauri::command]
pub fn siderea_available() -> bool {
    root().is_some_and(|root| root.is_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_root_is_the_documents_folder_of_the_siderea_container() {
        assert_eq!(
            root_in(Path::new("/Users/a")),
            Path::new("/Users/a/Library/Mobile Documents/iCloud~de~kuhlmay~siderea/Documents")
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_target_has_a_root_on_the_mac() {
        let target = target("JUPITER".into());
        assert_eq!(target.recording_name, "JUPITER");
        assert!(target.root.is_some());
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn there_is_no_root_elsewhere() {
        assert_eq!(target("JUPITER".into()).root, None);
        assert!(!siderea_available());
    }
}
