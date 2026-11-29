//! Files that the system passes on the command line (PLANETS-30). On Windows the installer registers `"app.exe" "%1"` for
//! `.sidereaplanets`, on Linux the desktop entry passes the file as a path or a `file://` address; a second start of the app
//! (double click on another project while the app runs) hands its arguments to the running one. The macOS app gets its
//! files from the system instead (`RunEvent::Opened`, `lib.rs`), so nothing here runs there.

use std::path::Path;

/// The files among the arguments of a start, without the program name: a path as it is, a `file://` address as a path, a
/// relative path made absolute against `cwd` (the folder the second start was made in). Options (`-x`, `--x`) are skipped.
#[cfg_attr(not(any(windows, target_os = "linux", test)), allow(dead_code))]
pub fn paths_from_args<I>(args: I, cwd: Option<&Path>) -> Vec<String>
where
    I: IntoIterator<Item = String>,
{
    args.into_iter()
        .filter(|arg| !arg.is_empty() && !arg.starts_with('-'))
        .filter_map(|arg| {
            let path = if arg.starts_with("file://") {
                tauri::Url::parse(&arg).ok()?.to_file_path().ok()?
            } else {
                Path::new(&arg).to_path_buf()
            };
            let path = match cwd {
                Some(cwd) if path.is_relative() => cwd.join(path),
                _ => path,
            };
            Some(path.to_string_lossy().into_owned())
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::paths_from_args;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn a_path_stays_as_it_is() {
        let given = if cfg!(windows) {
            r"C:\data\jupiter.sidereaplanets"
        } else {
            "/data/jupiter.sidereaplanets"
        };
        assert_eq!(paths_from_args(args(&[given]), None), [given]);
    }

    #[test]
    fn options_are_not_files() {
        assert!(paths_from_args(args(&["--flag", "-x", ""]), None).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn a_file_address_becomes_a_path() {
        let found = paths_from_args(args(&["file:///data/my%20moon.sidereaplanets"]), None);
        assert_eq!(found, ["/data/my moon.sidereaplanets"]);
    }

    #[cfg(unix)]
    #[test]
    fn a_relative_path_is_made_absolute_against_the_folder_of_the_start() {
        use std::path::Path;
        let found = paths_from_args(args(&["moon.sidereaplanets"]), Some(Path::new("/data")));
        assert_eq!(found, ["/data/moon.sidereaplanets"]);
    }

    #[cfg(unix)]
    #[test]
    fn several_files_keep_their_order() {
        use std::path::Path;
        let found = paths_from_args(args(&["/a/1.ser", "/a/2.ser"]), Some(Path::new("/x")));
        assert_eq!(found, ["/a/1.ser", "/a/2.ser"]);
    }
}
