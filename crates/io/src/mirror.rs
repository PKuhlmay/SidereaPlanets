//! The mirror folder: results that *Save image* sends on to Siderea (PLANETS-36, `docs/formats.md`, section "Siderea").
//!
//! Siderea Stack mirrors its results into one folder per project below the iCloud folder "Siderea"; Siderea Viewer reads the manifest
//! `project.json` of every project folder. This module writes the same manifest (version 1) for the pictures of Siderea Planets. The
//! root folder is a parameter: where it lives is the business of the platform (the shell), not of this crate.
//!
//! The write is not coordinated with the viewer (no file coordination): a deletion on the phone that iCloud has not delivered yet can
//! be overwritten by the next send.

use crate::export::{ExportError, ExportFormat, save_image, write_atomic};
use planets_core::Image;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::{
    borrow::Cow,
    fs::{self, File},
    io,
    path::{Path, PathBuf},
};

/// The manifest version this code reads and writes; a higher one is refused.
pub const MANIFEST_VERSION: u32 = 1;
/// The manifest of a project folder.
pub const MANIFEST_FILE: &str = "project.json";
/// Appended to the name of the recording, so that a project of Siderea Planets never shares a folder with one of Siderea Stack.
pub const PROJECT_SUFFIX: &str = " · Planets";
/// The longest side of the preview picture, in pixels.
pub const PREVIEW_LONG_EDGE: u32 = 2048;
/// Folder names are kept within this many UTF-8 bytes (the file system limit is 255).
const MAX_FOLDER_NAME_BYTES: usize = 200;

#[derive(Debug, thiserror::Error)]
pub enum MirrorError {
    /// The root folder does not exist (iCloud Drive is off, or Siderea Stack never ran).
    #[error("the Siderea folder does not exist")]
    RootMissing,
    #[error("i/o error: {0}")]
    Io(#[from] io::Error),
    #[error(transparent)]
    Export(#[from] ExportError),
    #[error("the manifest {0} cannot be read: {1}")]
    Manifest(PathBuf, serde_json::Error),
    #[error("the manifest is of version {0}, newer than this version of the app understands")]
    NewerVersion(u32),
    #[error("the saved file has no name")]
    NoFileName,
}

/// `project.json`. Only what this code needs is typed; every other key (`objectName`, `field`, `totalExposure` ...) is kept as it is, so
/// that a manifest of Siderea Stack or of a newer version survives a read-modify-write.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    #[serde(default = "current_version")]
    pub version: u32,
    pub name: String,
    /// The newest `created_at` of the results.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Newest first.
    #[serde(default)]
    pub results: Vec<Entry>,
    /// Files the user removed in the viewer; they stay out of the list.
    #[serde(default)]
    pub hidden_file_names: Vec<String>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

/// One result in the manifest.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub file_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub preview_file_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// ISO 8601, UTC, whole seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
    #[serde(flatten)]
    pub extra: Map<String, Value>,
}

fn current_version() -> u32 {
    MANIFEST_VERSION
}

impl Manifest {
    fn new(name: String) -> Self {
        Manifest {
            version: MANIFEST_VERSION,
            name,
            date: None,
            results: Vec::new(),
            hidden_file_names: Vec::new(),
            extra: Map::new(),
        }
    }

    /// The text of the file: pretty printed, keys sorted at every level.
    fn to_json(&self) -> Result<String, serde_json::Error> {
        let value = serde_json::to_value(self)?;
        serde_json::to_string_pretty(&sorted(value))
    }
}

/// The value with the keys of every object in alphabetical order, whatever order the map keeps.
fn sorted(value: Value) -> Value {
    match value {
        Value::Object(map) => {
            let mut entries: Vec<(String, Value)> = map.into_iter().collect();
            entries.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(entries.into_iter().map(|(k, v)| (k, sorted(v))).collect())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(sorted).collect()),
        other => other,
    }
}

/// Reads the manifest at `path`; `None` if there is none. A manifest of a newer version is an error.
pub fn read_manifest(path: &Path) -> Result<Option<Manifest>, MirrorError> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e.into()),
    };
    let manifest: Manifest =
        serde_json::from_str(&text).map_err(|e| MirrorError::Manifest(path.to_path_buf(), e))?;
    if manifest.version > MANIFEST_VERSION {
        return Err(MirrorError::NewerVersion(manifest.version));
    }
    Ok(Some(manifest))
}

/// The name of the project as the viewer shows it: the recording and [`PROJECT_SUFFIX`].
pub fn display_name(recording_name: &str) -> String {
    let recording = recording_name.trim();
    let recording = if recording.is_empty() {
        "Project"
    } else {
        recording
    };
    format!("{recording}{PROJECT_SUFFIX}")
}

/// 32 bit FNV-1a.
fn fnv1a32(bytes: &[u8]) -> u32 {
    bytes.iter().fold(2_166_136_261u32, |hash, &byte| {
        (hash ^ u32::from(byte)).wrapping_mul(16_777_619)
    })
}

/// The folder name of a project: `/` and `:` become `-`, the name is trimmed and kept within [`MAX_FOLDER_NAME_BYTES`]. A name that
/// this changed (or that is empty) gets the hash of the name as given in brackets, so that two names never end up in one folder.
pub fn folder_name(display_name: &str) -> String {
    let replaced: String = display_name
        .chars()
        .map(|c| if c == '/' || c == ':' { '-' } else { c })
        .collect();
    let trimmed = replaced.trim();
    let mut end = trimmed.len().min(MAX_FOLDER_NAME_BYTES);
    while !trimmed.is_char_boundary(end) {
        end -= 1;
    }
    let name = trimmed[..end].trim();
    let name = if name.is_empty() { "Project" } else { name };
    if name == display_name {
        name.to_owned()
    } else {
        format!("{name} ({:08x})", fnv1a32(display_name.as_bytes()))
    }
}

/// `1970-01-01T00:00:00Z` style text of `unix` seconds (UTC, no fractions).
pub fn iso_utc(unix: i64) -> String {
    let (days, seconds) = (unix.div_euclid(86_400), unix.rem_euclid(86_400));
    // Days since 1970-01-01 to the civil date (proleptic Gregorian, after H. Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_shifted = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_shifted + 2) / 5 + 1;
    let month = if month_shifted < 10 {
        month_shifted + 3
    } else {
        month_shifted - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        seconds / 3600,
        seconds % 3600 / 60,
        seconds % 60
    )
}

/// For every output position along one axis: which input positions it covers and how much of each (the shares add up to 1).
fn coverage(input: usize, output: usize) -> Vec<Vec<(usize, f32)>> {
    let step = input as f64 / output as f64;
    (0..output)
        .map(|o| {
            let (from, to) = (o as f64 * step, (o + 1) as f64 * step);
            (from.floor() as usize..(to.ceil() as usize).min(input))
                .map(|i| {
                    let overlap = to.min((i + 1) as f64) - from.max(i as f64);
                    (i, (overlap / step) as f32)
                })
                .collect()
        })
        .collect()
}

/// The image reduced so that its longer side is at most `long_edge`, every output pixel the mean over the area it covers. An image
/// that is small enough is not touched: nothing is enlarged.
pub fn area_downscaled(image: &Image, long_edge: u32) -> Cow<'_, Image> {
    let longest = image.width.max(image.height);
    if longest <= long_edge || image.width == 0 || image.height == 0 {
        return Cow::Borrowed(image);
    }
    let scale = f64::from(long_edge) / f64::from(longest);
    let width = ((f64::from(image.width) * scale).round() as usize).max(1);
    let height = ((f64::from(image.height) * scale).round() as usize).max(1);
    let (in_width, in_height) = (image.width as usize, image.height as usize);
    let channels = usize::from(image.channels).max(1);

    let across = coverage(in_width, width);
    let mut wide = vec![0.0f32; width * in_height * channels];
    for y in 0..in_height {
        let source = &image.data[y * in_width * channels..(y + 1) * in_width * channels];
        for (x, taps) in across.iter().enumerate() {
            for ch in 0..channels {
                wide[(y * width + x) * channels + ch] = taps
                    .iter()
                    .map(|&(i, share)| share * source[i * channels + ch])
                    .sum();
            }
        }
    }
    let down = coverage(in_height, height);
    let row = width * channels;
    let mut data = vec![0.0f32; row * height];
    for (y, taps) in down.iter().enumerate() {
        let target = &mut data[y * row..(y + 1) * row];
        for &(i, share) in taps {
            for (t, s) in target.iter_mut().zip(&wide[i * row..(i + 1) * row]) {
                *t += share * s;
            }
        }
    }
    Cow::Owned(Image {
        width: width as u32,
        height: height as u32,
        channels: image.channels,
        data,
    })
}

/// Copies `from` to `to` through a temporary file, so that `to` is never half written.
fn copy_atomic(from: &Path, to: &Path) -> Result<(), MirrorError> {
    write_atomic(to, |out| {
        io::copy(&mut File::open(from)?, out)?;
        Ok::<(), MirrorError>(())
    })
}

/// Sends a saved picture to the project folder of `recording_name` below `root`.
///
/// `image` is the finished picture, as it was saved; `saved_file` is the file that was written for it (`fits`: a FITS file). The folder
/// gets `<stem>.jpg` (the preview, at most [`PREVIEW_LONG_EDGE`] on the long side) and, for FITS, a copy `<stem>.fits`; then the manifest
/// is updated: an entry of the same stem is replaced, the entry is no longer hidden, the newest result comes first. The pictures are
/// written before the manifest, every file through a temporary file. Returns the project folder.
pub fn send_to_mirror(
    root: &Path,
    recording_name: &str,
    image: &Image,
    saved_file: &Path,
    fits: bool,
    now_unix: i64,
) -> Result<PathBuf, MirrorError> {
    if !root.is_dir() {
        return Err(MirrorError::RootMissing);
    }
    let stem = saved_file
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty())
        .ok_or(MirrorError::NoFileName)?;
    let name = display_name(recording_name);
    let folder = root.join(folder_name(&name));
    let manifest_path = folder.join(MANIFEST_FILE);
    // A manifest this code cannot read is found out before anything is written.
    let mut manifest =
        read_manifest(&manifest_path)?.unwrap_or_else(|| Manifest::new(name.clone()));
    manifest.name = name;
    fs::create_dir_all(&folder)?;

    let preview_name = format!("{stem}.jpg");
    save_image(
        &area_downscaled(image, PREVIEW_LONG_EDGE),
        &folder.join(&preview_name),
        ExportFormat::Jpeg,
    )?;
    let fits_name = format!("{stem}.fits");
    let file_name = if fits {
        copy_atomic(saved_file, &folder.join(&fits_name))?;
        fits_name.clone()
    } else {
        preview_name.clone()
    };
    let size = i64::try_from(fs::metadata(folder.join(&file_name))?.len()).ok();

    // The same picture saved again replaces its entry. A FITS file of an earlier save of the same stem that is no longer part of the
    // result is removed with its entry.
    let had_fits = manifest.results.iter().any(|e| e.file_name == fits_name);
    manifest
        .results
        .retain(|e| e.file_name != fits_name && e.file_name != preview_name);
    if had_fits && !fits {
        let _ = fs::remove_file(folder.join(&fits_name));
    }
    manifest.hidden_file_names.retain(|h| *h != file_name);
    manifest.results.push(Entry {
        file_name,
        preview_file_name: Some(preview_name),
        title: Some(stem),
        created_at: Some(iso_utc(now_unix)),
        size,
        extra: Map::new(),
    });
    // Newest first; the ISO text sorts like the time, an entry without a time goes last.
    manifest
        .results
        .sort_by(|a, b| b.created_at.cmp(&a.created_at));
    manifest.date = manifest
        .results
        .iter()
        .filter_map(|e| e.created_at.clone())
        .max();

    let json = manifest
        .to_json()
        .map_err(|e| MirrorError::Manifest(manifest_path.clone(), e))?;
    write_atomic(&manifest_path, |out| {
        use std::io::Write;
        out.write_all(json.as_bytes())?;
        out.write_all(b"\n")?;
        Ok::<(), MirrorError>(())
    })?;
    Ok(folder)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("planets-mirror-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn picture(width: u32, height: u32) -> Image {
        Image {
            width,
            height,
            channels: 3,
            data: (0..width * height * 3)
                .map(|i| (i % 251) as f32 / 251.0)
                .collect(),
        }
    }

    /// Writes a stand-in for the file Save image wrote, so its name and size are known.
    fn saved(dir: &Path, name: &str, bytes: usize) -> PathBuf {
        let path = dir.join(name);
        fs::write(&path, vec![7u8; bytes]).unwrap();
        path
    }

    fn manifest_of(folder: &Path) -> Manifest {
        read_manifest(&folder.join(MANIFEST_FILE)).unwrap().unwrap()
    }

    #[test]
    fn fnv1a_matches_the_published_values() {
        assert_eq!(fnv1a32(b""), 0x811c_9dc5);
        assert_eq!(fnv1a32(b"a"), 0xe40c_292c);
        assert_eq!(fnv1a32(b"foobar"), 0xbf9c_f968);
    }

    #[test]
    fn the_time_is_written_as_iso_8601_in_utc() {
        assert_eq!(iso_utc(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso_utc(951_782_400), "2000-02-29T00:00:00Z");
        assert_eq!(iso_utc(1_700_000_000), "2023-11-14T22:13:20Z");
        assert_eq!(iso_utc(1_795_789_041), "2026-11-27T14:17:21Z");
        assert_eq!(iso_utc(-1), "1969-12-31T23:59:59Z");
    }

    #[test]
    fn the_project_is_named_after_the_recording_with_the_suffix() {
        assert_eq!(display_name("JUPITER"), "JUPITER · Planets");
        assert_eq!(display_name("  Saturn 2026 "), "Saturn 2026 · Planets");
        assert_eq!(display_name(""), "Project · Planets");
    }

    #[test]
    fn a_plain_name_is_the_folder_name() {
        assert_eq!(folder_name("JUPITER · Planets"), "JUPITER · Planets");
    }

    #[test]
    fn a_name_that_had_to_change_gets_the_hash_of_the_given_name() {
        let given = "2026/11/27: Jupiter · Planets";
        let name = folder_name(given);
        assert_eq!(
            name,
            format!(
                "2026-11-27- Jupiter · Planets ({:08x})",
                fnv1a32(given.as_bytes())
            )
        );
        assert!(!name.contains('/') && !name.contains(':'));
        // A name that already has the changed form lands in another folder.
        assert_ne!(name, folder_name("2026-11-27- Jupiter · Planets"));
    }

    #[test]
    fn an_empty_name_becomes_project_with_a_hash() {
        assert_eq!(folder_name(""), "Project (811c9dc5)");
        assert_eq!(
            folder_name("  "),
            format!("Project ({:08x})", fnv1a32(b"  "))
        );
    }

    #[test]
    fn a_long_name_is_cut_at_a_character_boundary() {
        let given = format!("{} · Planets", "é".repeat(150));
        let name = folder_name(&given);
        let (cut, hash) = name.rsplit_once(" (").unwrap();
        assert!(cut.len() <= MAX_FOLDER_NAME_BYTES, "{}", cut.len());
        assert!(cut.chars().all(|c| c == 'é'));
        assert_eq!(hash, format!("{:08x})", fnv1a32(given.as_bytes())));
    }

    #[test]
    fn a_big_picture_is_reduced_by_the_mean_of_the_area() {
        // Alternating columns of 0 and 1: every 2 x 1 block of a 4096 x 2 picture averages to 0.5.
        let (width, height) = (4096u32, 2u32);
        let data = (0..width * height)
            .map(|i| if i % 2 == 0 { 0.0 } else { 1.0 })
            .collect();
        let image = Image {
            width,
            height,
            channels: 1,
            data,
        };
        let small = area_downscaled(&image, 2048);
        assert_eq!((small.width, small.height), (2048, 1));
        assert!(small.data.iter().all(|v| (v - 0.5).abs() < 1e-6));
    }

    #[test]
    fn the_shape_is_kept_and_nothing_is_enlarged() {
        let wide = picture(3000, 1000);
        let small = area_downscaled(&wide, 2048);
        assert_eq!((small.width, small.height, small.channels), (2048, 683, 3));
        assert_eq!(small.data.len(), 2048 * 683 * 3);
        let tall = picture(10, 4000);
        assert_eq!(area_downscaled(&tall, 2048).height, 2048);
        let fits = picture(2048, 100);
        assert!(matches!(area_downscaled(&fits, 2048), Cow::Borrowed(_)));
        let tiny = picture(5, 5);
        assert_eq!(area_downscaled(&tiny, 2048).width, 5);
    }

    #[test]
    fn the_total_brightness_survives_the_reduction() {
        let image = picture(2500, 700);
        let small = area_downscaled(&image, 2048);
        let mean =
            |i: &Image| i.data.iter().map(|&v| f64::from(v)).sum::<f64>() / i.data.len() as f64;
        assert!((mean(&image) - mean(&small)).abs() < 1e-3);
    }

    #[test]
    fn a_picture_is_sent_with_its_preview_and_a_manifest() {
        let root = temp_dir("send");
        let saved_file = saved(&root, "Jupiter-final.tif", 10);
        let folder = send_to_mirror(
            &root,
            "JUPITER",
            &picture(3000, 1500),
            &saved_file,
            false,
            1_795_789_041,
        )
        .unwrap();
        assert_eq!(folder, root.join("JUPITER · Planets"));
        let preview = image::open(folder.join("Jupiter-final.jpg")).unwrap();
        assert_eq!((preview.width(), preview.height()), (2048, 1024));

        let manifest = manifest_of(&folder);
        assert_eq!(manifest.version, 1);
        assert_eq!(manifest.name, "JUPITER · Planets");
        assert_eq!(manifest.date.as_deref(), Some("2026-11-27T14:17:21Z"));
        assert!(manifest.hidden_file_names.is_empty());
        assert_eq!(manifest.results.len(), 1);
        let entry = &manifest.results[0];
        assert_eq!(entry.file_name, "Jupiter-final.jpg");
        assert_eq!(
            entry.preview_file_name.as_deref(),
            Some("Jupiter-final.jpg")
        );
        assert_eq!(entry.title.as_deref(), Some("Jupiter-final"));
        assert_eq!(entry.created_at.as_deref(), Some("2026-11-27T14:17:21Z"));
        let on_disk = fs::metadata(folder.join("Jupiter-final.jpg"))
            .unwrap()
            .len();
        assert_eq!(entry.size, Some(on_disk as i64));
        // No file is left over from the temporary names.
        let names: Vec<_> = fs::read_dir(&folder)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(names.len(), 2, "{names:?}");
    }

    #[test]
    fn the_manifest_is_pretty_with_sorted_keys_and_without_empty_optionals() {
        let root = temp_dir("json");
        let saved_file = saved(&root, "a.png", 1);
        let folder = send_to_mirror(&root, "M42", &picture(8, 8), &saved_file, false, 0).unwrap();
        let text = fs::read_to_string(folder.join(MANIFEST_FILE)).unwrap();
        let keys: Vec<&str> = text
            .lines()
            .filter(|l| l.starts_with("  \""))
            .map(|l| l.trim().split('"').nth(1).unwrap())
            .collect();
        assert_eq!(
            keys,
            ["date", "hiddenFileNames", "name", "results", "version"]
        );
        assert!(text.contains("\n    {\n      \"createdAt\": \"1970-01-01T00:00:00Z\","));
        assert!(!text.contains("null"), "{text}");
        assert!(!text.contains("reportFileName") && !text.contains("filter"));
    }

    #[test]
    fn a_fits_file_is_copied_along_and_is_the_file_of_the_entry() {
        let root = temp_dir("fits");
        let saved_file = saved(&root, "sat.fit", 5760);
        let folder = send_to_mirror(&root, "Sat", &picture(8, 8), &saved_file, true, 100).unwrap();
        // The copy has the extension .fits whatever the saved file was called.
        assert_eq!(fs::read(folder.join("sat.fits")).unwrap(), vec![7u8; 5760]);
        assert!(folder.join("sat.jpg").is_file());
        let entry = &manifest_of(&folder).results[0];
        assert_eq!(entry.file_name, "sat.fits");
        assert_eq!(entry.preview_file_name.as_deref(), Some("sat.jpg"));
        assert_eq!(entry.size, Some(5760));
    }

    #[test]
    fn the_newest_result_comes_first_and_the_same_name_replaces_its_entry() {
        let root = temp_dir("order");
        let a = saved(&root, "a.tif", 1);
        let b = saved(&root, "b.tif", 1);
        let image = picture(8, 8);
        send_to_mirror(&root, "R", &image, &a, false, 1000).unwrap();
        let folder = send_to_mirror(&root, "R", &image, &b, false, 2000).unwrap();
        let names = |m: &Manifest| {
            m.results
                .iter()
                .map(|e| e.file_name.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(names(&manifest_of(&folder)), ["b.jpg", "a.jpg"]);

        send_to_mirror(&root, "R", &image, &a, false, 3000).unwrap();
        let manifest = manifest_of(&folder);
        assert_eq!(names(&manifest), ["a.jpg", "b.jpg"]);
        assert_eq!(
            manifest.results[0].created_at.as_deref(),
            Some("1970-01-01T00:50:00Z")
        );
        assert_eq!(manifest.date.as_deref(), Some("1970-01-01T00:50:00Z"));
    }

    #[test]
    fn saving_again_shows_a_picture_the_viewer_had_hidden() {
        let root = temp_dir("hidden");
        let a = saved(&root, "a.tif", 1);
        let folder = send_to_mirror(&root, "R", &picture(8, 8), &a, false, 1).unwrap();
        let mut manifest = manifest_of(&folder);
        manifest.hidden_file_names = vec!["a.jpg".into(), "old.fits".into()];
        fs::write(folder.join(MANIFEST_FILE), manifest.to_json().unwrap()).unwrap();

        send_to_mirror(&root, "R", &picture(8, 8), &a, false, 2).unwrap();
        assert_eq!(manifest_of(&folder).hidden_file_names, ["old.fits"]);
    }

    #[test]
    fn a_fits_of_an_earlier_save_goes_when_the_same_name_is_saved_without_it() {
        let root = temp_dir("stale");
        let fits_file = saved(&root, "x.fit", 4);
        let tif = saved(&root, "x.tif", 4);
        let folder = send_to_mirror(&root, "R", &picture(8, 8), &fits_file, true, 1).unwrap();
        assert!(folder.join("x.fits").is_file());
        send_to_mirror(&root, "R", &picture(8, 8), &tif, false, 2).unwrap();
        assert!(!folder.join("x.fits").exists());
        let manifest = manifest_of(&folder);
        assert_eq!(manifest.results.len(), 1);
        assert_eq!(manifest.results[0].file_name, "x.jpg");
    }

    #[test]
    fn keys_this_code_does_not_know_are_kept() {
        let root = temp_dir("extra");
        let folder = root.join("R · Planets");
        fs::create_dir_all(&folder).unwrap();
        fs::write(
            folder.join(MANIFEST_FILE),
            r#"{
              "name": "R · Planets", "version": 1, "objectName": "M 58", "totalExposure": 21300, "frameCount": 71,
              "field": { "fileName": "field.jpg", "size": 974964, "source": "01621cb6" },
              "hiddenFileNames": ["gone.fits"],
              "results": [ { "fileName": "old.fits", "filter": "L", "sessions": [1, 2], "createdAt": "2026-01-01T00:00:00Z", "reportFileName": "old.txt" } ]
            }"#,
        )
        .unwrap();
        let a = saved(&root, "a.tif", 1);
        send_to_mirror(&root, "R", &picture(8, 8), &a, false, 1_795_789_041).unwrap();

        let text = fs::read_to_string(folder.join(MANIFEST_FILE)).unwrap();
        let json: Value = serde_json::from_str(&text).unwrap();
        assert_eq!(json["objectName"], "M 58");
        assert_eq!(json["totalExposure"], 21300);
        assert_eq!(json["frameCount"], 71);
        assert_eq!(json["field"]["source"], "01621cb6");
        assert_eq!(json["field"]["size"], 974_964);
        assert_eq!(json["hiddenFileNames"][0], "gone.fits");
        let old = &json["results"][1];
        assert_eq!(old["fileName"], "old.fits");
        assert_eq!(old["filter"], "L");
        assert_eq!(old["sessions"][1], 2);
        assert_eq!(old["reportFileName"], "old.txt");
        assert_eq!(json["results"][0]["fileName"], "a.jpg");
        assert_eq!(json["date"], "2026-11-27T14:17:21Z");
    }

    #[test]
    fn only_the_name_is_required_and_missing_lists_are_empty() {
        let root = temp_dir("minimal");
        let path = root.join(MANIFEST_FILE);
        fs::write(&path, r#"{"name": "X"}"#).unwrap();
        let manifest = read_manifest(&path).unwrap().unwrap();
        assert_eq!(manifest.version, 1);
        assert!(manifest.results.is_empty() && manifest.hidden_file_names.is_empty());
        assert!(read_manifest(&root.join("none.json")).unwrap().is_none());
        fs::write(&path, r#"{"version": 1}"#).unwrap();
        assert!(matches!(
            read_manifest(&path),
            Err(MirrorError::Manifest(..))
        ));
    }

    #[test]
    fn a_newer_manifest_is_refused_and_nothing_is_written() {
        let root = temp_dir("newer");
        let folder = root.join("R · Planets");
        fs::create_dir_all(&folder).unwrap();
        let text = r#"{"name": "R · Planets", "version": 2}"#;
        fs::write(folder.join(MANIFEST_FILE), text).unwrap();
        let a = saved(&root, "a.tif", 1);
        let err = send_to_mirror(&root, "R", &picture(8, 8), &a, false, 1).unwrap_err();
        assert!(matches!(err, MirrorError::NewerVersion(2)), "{err}");
        assert_eq!(
            fs::read_to_string(folder.join(MANIFEST_FILE)).unwrap(),
            text
        );
        assert!(!folder.join("a.jpg").exists());
    }

    #[test]
    fn a_missing_root_is_reported_and_not_created() {
        let root = temp_dir("rootless").join("not-there");
        let a = saved(&temp_dir("rootless-src"), "a.tif", 1);
        let err = send_to_mirror(&root, "R", &picture(8, 8), &a, false, 1).unwrap_err();
        assert!(matches!(err, MirrorError::RootMissing), "{err}");
        assert!(!root.exists());
    }

    #[test]
    fn a_name_with_a_colon_goes_to_a_folder_with_the_hash() {
        let root = temp_dir("colon");
        let a = saved(&root, "a.tif", 1);
        let folder = send_to_mirror(&root, "M31: Andromeda", &picture(8, 8), &a, false, 1).unwrap();
        let name = folder.file_name().unwrap().to_string_lossy().into_owned();
        assert!(name.starts_with("M31- Andromeda · Planets ("), "{name}");
        // The manifest keeps the name as it is.
        assert_eq!(manifest_of(&folder).name, "M31: Andromeda · Planets");
    }
}
