//! One entry point for every supported recording format.

use crate::{
    avi::{AviError, AviReader},
    images::{self, ImageSeqError, ImageSequenceReader},
    ser::{SerError, SerReader},
};
use planets_core::Image;
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum RecordingError {
    #[error(transparent)]
    Ser(#[from] SerError),
    #[error(transparent)]
    Avi(#[from] AviError),
    #[error(transparent)]
    Images(#[from] ImageSeqError),
    #[error(
        "unsupported file type '{0}' (supported: .ser, .avi, .bmp, .png, .tif, .jpg, .fit, .fits)"
    )]
    UnknownFormat(String),
    #[error(
        "several files can only be opened together if all are videos (SER, AVI) or all are image or FITS files ('{0}' does not fit)"
    )]
    MixedFiles(String),
    #[error(
        "several videos can only be opened together if all have the size and color of the first ('{0}' does not)"
    )]
    VideoMismatch(String),
    #[error("frame {index} out of range ({count} frames)")]
    FrameOutOfRange { index: u32, count: u32 },
}

/// Format-independent summary of a recording.
#[derive(Debug, Clone, PartialEq)]
pub struct RecordingInfo {
    pub format: &'static str,
    /// Video codec of AVI files ("DIB" when uncompressed), shown next to the file name.
    pub codec: Option<String>,
    pub width: u32,
    pub height: u32,
    pub bit_depth: u8,
    pub frame_count: u32,
    pub color: String,
    pub fps: Option<f64>,
    pub observer: Option<String>,
    pub instrument: Option<String>,
    pub telescope: Option<String>,
    /// The file has a time for every frame (the trailer of a SER file).
    pub has_timestamps: bool,
    /// When the recording started, Unix seconds (UTC), if the file says so (SER); see [`start_time_from_file_date`] otherwise.
    pub start_time: Option<f64>,
}

/// A guess at the start of a recording from the modification time of its file: the file was last written when the recording
/// ended, so the start is that minus the length of the recording. `None` without a frame rate or a readable file date.
pub fn start_time_from_file_date(path: &Path, frame_count: u32, fps: Option<f64>) -> Option<f64> {
    let modified = std::fs::metadata(path).ok()?.modified().ok()?;
    let unix = modified
        .duration_since(std::time::UNIX_EPOCH)
        .ok()?
        .as_secs_f64();
    let fps = fps.filter(|&f| f > 0.0)?;
    Some(unix - f64::from(frame_count) / fps)
}

pub enum Recording {
    Ser(SerReader),
    Avi(AviReader),
    /// Still images or FITS files, one file per frame.
    Images(ImageSequenceReader),
    /// Several videos opened together, played one after the other.
    Videos(VideoSeries),
}

/// Whether the file is a video by its extension (SER or AVI, case-insensitive).
fn is_video(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("ser") || e.eq_ignore_ascii_case("avi"))
}

/// Several SER or AVI files as one recording: the frames of the first, then those of the second, and so on. All have the size
/// and color of the first.
pub struct VideoSeries {
    /// Each one a [`Recording::Ser`] or [`Recording::Avi`].
    parts: Vec<Recording>,
    /// The file of every part.
    paths: Vec<PathBuf>,
    /// The index of the first frame of every part in the joined recording.
    firsts: Vec<u32>,
    frame_count: u32,
    /// Seconds from the start of the first part to the start of every part.
    offsets: Vec<f64>,
    /// The time stamps of all parts joined, if every part has them.
    timestamps: Option<Vec<f64>>,
    /// The start of the first part guessed from its file date.
    start_from_file_date: Option<f64>,
}

/// Allowed lateness of one capture's file date against the end of the one before, seconds: file dates have whole seconds on
/// some file systems.
const FILE_DATE_SLACK: f64 = 1.0;

impl VideoSeries {
    /// Joins the videos in the order given.
    fn new(paths: &[PathBuf]) -> Result<Self, RecordingError> {
        let parts = paths
            .iter()
            .map(|p| Recording::open(p))
            .collect::<Result<Vec<_>, _>>()?;
        let infos: Vec<RecordingInfo> = parts.iter().map(Recording::info).collect();
        let first = &infos[0];
        for (info, path) in infos.iter().zip(paths).skip(1) {
            if (info.width, info.height, &info.color) != (first.width, first.height, &first.color) {
                return Err(RecordingError::VideoMismatch(path.display().to_string()));
            }
        }

        let mut firsts = Vec::with_capacity(parts.len());
        let mut frame_count = 0u32;
        for info in &infos {
            firsts.push(frame_count);
            frame_count += info.frame_count;
        }

        let timestamps = parts
            .iter()
            .map(|p| p.frame_timestamps().map(<[f64]>::to_vec))
            .collect::<Option<Vec<_>>>()
            .map(|t| t.concat());

        // Captures of one night have pauses between them, which de-rotation must count. The file dates say how long they
        // were; if a date is missing or the dates overlap (a copy may give every file the same date), the videos follow each
        // other without a pause.
        let lengths: Vec<f64> = infos
            .iter()
            .map(|i| i.fps.map_or(0.0, |fps| f64::from(i.frame_count) / fps))
            .collect();
        let starts: Option<Vec<f64>> = infos
            .iter()
            .zip(paths)
            .map(|(i, path)| {
                i.start_time
                    .or_else(|| start_time_from_file_date(path, i.frame_count, i.fps))
            })
            .collect();
        let dates_fit = starts.as_ref().is_some_and(|s| {
            s.windows(2)
                .zip(&lengths)
                .all(|(pair, length)| pair[1] >= pair[0] + length - FILE_DATE_SLACK)
        });
        let offsets = match starts {
            Some(s) if dates_fit => s.iter().map(|t| t - s[0]).collect(),
            _ => lengths
                .iter()
                .scan(0.0, |end, length| {
                    let start = *end;
                    *end += length;
                    Some(start)
                })
                .collect(),
        };

        Ok(Self {
            start_from_file_date: start_time_from_file_date(
                &paths[0],
                first.frame_count,
                first.fps,
            ),
            parts,
            paths: paths.to_vec(),
            firsts,
            frame_count,
            offsets,
            timestamps,
        })
    }

    /// The part that holds frame `index` and the frame's index in it.
    fn locate(&self, index: u32) -> Option<(usize, u32)> {
        if index >= self.frame_count {
            return None;
        }
        let part = self.firsts.partition_point(|&f| f <= index) - 1;
        Some((part, index - self.firsts[part]))
    }
}

impl Recording {
    /// Picks the reader by file extension (case-insensitive).
    pub fn open(path: &Path) -> Result<Self, RecordingError> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        match ext.as_str() {
            "ser" => Ok(Self::Ser(SerReader::open(path)?)),
            "avi" => Ok(Self::Avi(AviReader::open(path)?)),
            _ if images::is_image_file(path) => Ok(Self::Images(ImageSequenceReader::open(vec![
                path.to_path_buf(),
            ])?)),
            _ => Err(RecordingError::UnknownFormat(ext)),
        }
    }

    /// Opens a selection from a file dialog. A single path behaves like [`Recording::open`].
    /// Several paths are sorted in natural order (`frame2` before `frame10`) and must be all
    /// videos or all image or FITS files: videos (SER and AVI may be mixed) are joined one after
    /// the other and must all have the size and color of the first; still frames become one
    /// series, and may mix formats as long as every frame has the size and channel count of the
    /// first one (checked per frame by `read_frame`).
    pub fn open_files(paths: &[PathBuf]) -> Result<Self, RecordingError> {
        match paths {
            [] => Err(ImageSeqError::NoFiles.into()),
            [single] => Self::open(single),
            many => {
                // The first file decides whether the selection is a series of videos or of still frames.
                let fits: fn(&Path) -> bool = if is_video(&many[0]) {
                    is_video
                } else {
                    images::is_image_file
                };
                if let Some(bad) = many.iter().find(|p| !fits(p)) {
                    return Err(RecordingError::MixedFiles(bad.display().to_string()));
                }
                let mut sorted = many.to_vec();
                images::natural_sort(&mut sorted);
                if is_video(&many[0]) {
                    Ok(Self::Videos(VideoSeries::new(&sorted)?))
                } else {
                    Ok(Self::Images(ImageSequenceReader::open(sorted)?))
                }
            }
        }
    }

    pub fn info(&self) -> RecordingInfo {
        match self {
            Self::Ser(r) => {
                let h = r.header();
                let text = |s: &str| (!s.is_empty()).then(|| s.to_owned());
                RecordingInfo {
                    format: "SER",
                    codec: None,
                    width: h.width,
                    height: h.height,
                    bit_depth: h.bit_depth,
                    frame_count: h.frame_count,
                    color: format!("{:?}", h.color),
                    fps: None,
                    observer: text(&h.observer),
                    instrument: text(&h.instrument),
                    telescope: text(&h.telescope),
                    has_timestamps: r.timestamps().is_some(),
                    start_time: r.start_time(),
                }
            }
            Self::Avi(r) => {
                let i = r.info();
                RecordingInfo {
                    format: "AVI",
                    codec: Some(i.codec.clone()),
                    width: i.width,
                    height: i.height,
                    bit_depth: 8,
                    frame_count: i.frame_count,
                    color: if i.mono { "Mono" } else { "Rgb" }.to_owned(),
                    fps: (i.fps > 0.0).then_some(i.fps),
                    observer: None,
                    instrument: None,
                    telescope: None,
                    has_timestamps: false,
                    start_time: None,
                }
            }
            Self::Images(r) => {
                let i = r.info();
                RecordingInfo {
                    format: i.format,
                    codec: None,
                    width: i.width,
                    height: i.height,
                    bit_depth: i.bit_depth,
                    frame_count: i.frame_count,
                    color: if i.mono { "Mono" } else { "Rgb" }.to_owned(),
                    fps: None,
                    observer: None,
                    instrument: None,
                    telescope: None,
                    has_timestamps: false,
                    start_time: None,
                }
            }
            Self::Videos(v) => {
                let first = v.parts[0].info();
                RecordingInfo {
                    frame_count: v.frame_count,
                    has_timestamps: v.timestamps.is_some(),
                    ..first
                }
            }
        }
    }

    /// The time of every frame in Unix seconds (UTC), if the file holds them (SER trailer).
    pub fn frame_timestamps(&self) -> Option<&[f64]> {
        match self {
            Self::Ser(r) => r.timestamps(),
            Self::Videos(v) => v.timestamps.as_deref(),
            _ => None,
        }
    }

    /// How long the recording ran in seconds, which is how long playing all frames takes at the speed they were taken: a SER
    /// file by its time stamps (last minus first), a video by its frame rate. Several videos play one after the other, so their
    /// lengths add up and the pauses between them do not count. `None` for still frames and where the file gives no usable time.
    pub fn play_duration(&self) -> Option<f64> {
        match self {
            Self::Ser(r) => {
                let times = r.timestamps()?;
                let span = times.last()? - times.first()?;
                (span > 0.0).then_some(span)
            }
            Self::Avi(r) => {
                let i = r.info();
                (i.fps > 0.0 && i.frame_count > 0).then(|| f64::from(i.frame_count) / i.fps)
            }
            Self::Videos(v) => v.parts.iter().map(Self::play_duration).sum::<Option<f64>>(),
            Self::Images(_) => None,
        }
    }

    /// When frame `index` was taken, seconds after the first frame, from the frame rate: for several videos the pauses
    /// between them count too (see [`VideoSeries`]). `None` without a frame rate.
    pub fn seconds_after_start(&self, index: u32) -> Option<f64> {
        let at_rate = |count: u32, fps: Option<f64>| fps.map(|fps| f64::from(count) / fps);
        match self {
            Self::Videos(v) => {
                let (part, local) = v.locate(index)?;
                at_rate(local, v.parts[part].info().fps).map(|s| v.offsets[part] + s)
            }
            other => at_rate(index, other.info().fps),
        }
    }

    /// For several videos, every file in the order they play and its number of frames; empty for anything else.
    pub fn video_parts(&self) -> Vec<(PathBuf, u32)> {
        match self {
            Self::Videos(v) => v
                .paths
                .iter()
                .zip(&v.parts)
                .map(|(path, part)| (path.clone(), part.info().frame_count))
                .collect(),
            _ => Vec::new(),
        }
    }

    /// For several videos, the start of the first one guessed from its file date (see [`start_time_from_file_date`]); `None`
    /// for anything else, where the caller knows the one path.
    pub fn start_time_from_file_dates(&self) -> Option<f64> {
        match self {
            Self::Videos(v) => v.start_from_file_date,
            _ => None,
        }
    }

    pub fn read_frame(&mut self, index: u32) -> Result<Image, RecordingError> {
        Ok(match self {
            Self::Ser(r) => r.read_frame(index)?,
            Self::Avi(r) => r.read_frame(index)?,
            Self::Images(r) => r.read_frame(index)?,
            Self::Videos(v) => {
                let (part, local) = v.locate(index).ok_or(RecordingError::FrameOutOfRange {
                    index,
                    count: v.frame_count,
                })?;
                v.parts[part].read_frame(local)?
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_extension_is_rejected() {
        let err = Recording::open(Path::new("capture.mov")).err().unwrap();
        assert!(matches!(err, RecordingError::UnknownFormat(ext) if ext == "mov"));
    }

    #[test]
    fn extension_is_matched_case_insensitively() {
        // Capture tools often write upper-case names such as JUPITER.AVI; the file does not exist,
        // so the error must come from opening it, not from format detection.
        let err = Recording::open(Path::new("does-not-exist.AVI"))
            .err()
            .unwrap();
        assert!(matches!(err, RecordingError::Avi(AviError::Io(_))));
    }

    fn temp_png(name: &str, value: u8) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("planets-rec-test-{}-{name}", std::process::id()));
        image::GrayImage::from_pixel(2, 2, image::Luma([value]))
            .save(&path)
            .unwrap();
        path
    }

    #[test]
    fn single_image_opens_as_sequence_of_one() {
        let rec = Recording::open(&temp_png("single.png", 255)).unwrap();
        let info = rec.info();
        assert_eq!(
            (info.format, info.frame_count, info.fps, info.bit_depth),
            ("PNG", 1, None, 8)
        );
        assert_eq!(
            (info.width, info.height, info.color.as_str()),
            (2, 2, "Mono")
        );
    }

    #[test]
    fn selection_is_sorted_naturally() {
        let paths = [
            temp_png("f10.png", 100),
            temp_png("f2.png", 20),
            temp_png("f1.png", 10),
        ];
        let mut rec = Recording::open_files(&paths).unwrap();
        assert_eq!(rec.info().frame_count, 3);
        let firsts: Vec<f32> = (0..3)
            .map(|i| rec.read_frame(i).unwrap().data[0] * 255.0)
            .map(f32::round)
            .collect();
        assert_eq!(firsts, vec![10.0, 20.0, 100.0]);
    }

    #[test]
    fn empty_selection_is_rejected() {
        let err = Recording::open_files(&[]).err().unwrap();
        assert!(matches!(
            err,
            RecordingError::Images(ImageSeqError::NoFiles)
        ));
    }

    #[test]
    fn single_video_path_goes_through_open() {
        let err = Recording::open_files(&[PathBuf::from("does-not-exist.ser")])
            .err()
            .unwrap();
        assert!(matches!(err, RecordingError::Ser(SerError::Io(_))));
    }

    #[test]
    fn videos_cannot_be_mixed_with_images() {
        let paths = [temp_png("mix.png", 1), PathBuf::from("video.ser")];
        let err = Recording::open_files(&paths).err().unwrap();
        assert!(matches!(err, RecordingError::MixedFiles(p) if p == "video.ser"));
        // The other way round as well: the first file decides what the selection is.
        let paths = [PathBuf::from("a.avi"), temp_png("mix2.png", 1)];
        let err = Recording::open_files(&paths).err().unwrap();
        assert!(matches!(err, RecordingError::MixedFiles(p) if p.ends_with("mix2.png")));
    }

    /// An AVI of `values.len()` gray frames of 2 x 2 pixels at `fps`, last written at `written` (Unix seconds).
    fn temp_avi(name: &str, size: u32, fps: u32, values: &[u8], written: u64) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("planets-rec-test-{}-{name}", std::process::id()));
        let mut writer = crate::avi_write::AviWriter::create(&path, size, size, fps).unwrap();
        for &v in values {
            let mut frame = Image::new(size, size, 3);
            frame.data.fill(f32::from(v) / 255.0);
            writer.write_frame(&frame).unwrap();
        }
        writer.finish().unwrap();
        let date = std::time::UNIX_EPOCH + std::time::Duration::from_secs(written);
        std::fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(date)
            .unwrap();
        path
    }

    fn first_values(rec: &mut Recording) -> Vec<f32> {
        (0..rec.info().frame_count)
            .map(|i| (rec.read_frame(i).unwrap().data[0] * 255.0).round())
            .collect()
    }

    #[test]
    fn several_videos_play_one_after_the_other_in_natural_order() {
        let paths = [
            temp_avi("v10.avi", 2, 2, &[30, 40, 50], 1_700_000_100),
            temp_avi("v2.avi", 2, 2, &[10, 20], 1_700_000_000),
        ];
        let mut rec = Recording::open_files(&paths).unwrap();
        let info = rec.info();
        assert_eq!(
            (info.format, info.frame_count, info.width, info.fps),
            ("AVI", 5, 2, Some(2.0))
        );
        assert_eq!(first_values(&mut rec), vec![10.0, 20.0, 30.0, 40.0, 50.0]);
        assert!(rec.read_frame(5).is_err());
        assert_eq!(
            rec.video_parts(),
            vec![(paths[1].clone(), 2), (paths[0].clone(), 3)]
        );
        // One video is not a series of parts.
        assert_eq!(Recording::open(&paths[0]).unwrap().video_parts(), vec![]);
    }

    #[test]
    fn the_pause_between_two_videos_comes_from_their_file_dates() {
        // v2: 2 frames at 2 per second, written at 1000, so it started at 999. v10: 3 frames, written at 1012 → started at 1010.5.
        let paths = [
            temp_avi("gap-v2.avi", 2, 2, &[1, 2], 1_700_001_000),
            temp_avi("gap-v10.avi", 2, 2, &[3, 4, 5], 1_700_001_012),
        ];
        let rec = Recording::open_files(&paths).unwrap();
        let after: Vec<f64> = (0..5)
            .map(|i| rec.seconds_after_start(i).unwrap())
            .collect();
        assert_eq!(after, vec![0.0, 0.5, 11.5, 12.0, 12.5]);
        assert_eq!(rec.start_time_from_file_dates(), Some(1_700_000_999.0));
    }

    #[test]
    fn videos_whose_file_dates_overlap_follow_each_other_without_a_pause() {
        // A copy gives both files the same date: the dates say nothing about the pause.
        let paths = [
            temp_avi("same-v2.avi", 2, 2, &[1, 2], 1_700_002_000),
            temp_avi("same-v10.avi", 2, 2, &[3, 4, 5], 1_700_002_000),
        ];
        let rec = Recording::open_files(&paths).unwrap();
        let after: Vec<f64> = (0..5)
            .map(|i| rec.seconds_after_start(i).unwrap())
            .collect();
        assert_eq!(after, vec![0.0, 0.5, 1.0, 1.5, 2.0]);
    }

    #[test]
    fn a_single_video_counts_frames_over_the_frame_rate() {
        let rec = Recording::open(&temp_avi("one.avi", 2, 4, &[1, 2, 3], 1_700_003_000)).unwrap();
        assert_eq!(rec.seconds_after_start(2), Some(0.5));
    }

    #[test]
    fn videos_of_another_size_are_rejected() {
        let paths = [
            temp_avi("size-a.avi", 2, 2, &[1], 1_700_004_000),
            temp_avi("size-b.avi", 4, 2, &[1], 1_700_004_010),
        ];
        let err = Recording::open_files(&paths).err().unwrap();
        assert!(matches!(err, RecordingError::VideoMismatch(p) if p.ends_with("size-b.avi")));
    }

    /// A SER file (8 bit mono, 2 x 2) whose trailer gives every frame the time in `times`.
    fn temp_ser(name: &str, values: &[u8], times: &[f64]) -> PathBuf {
        let mut bytes = vec![0u8; 178];
        bytes[..14].copy_from_slice(b"LUCAM-RECORDER");
        bytes[22..26].copy_from_slice(&1i32.to_le_bytes());
        bytes[26..30].copy_from_slice(&2i32.to_le_bytes());
        bytes[30..34].copy_from_slice(&2i32.to_le_bytes());
        bytes[34..38].copy_from_slice(&8i32.to_le_bytes());
        bytes[38..42].copy_from_slice(&(values.len() as i32).to_le_bytes());
        for &v in values {
            bytes.extend_from_slice(&[v; 4]);
        }
        for unix in times {
            let ticks = (unix * 1e7) as i64 + 621_355_968_000_000_000;
            bytes.extend_from_slice(&ticks.to_le_bytes());
        }
        let path =
            std::env::temp_dir().join(format!("planets-rec-test-{}-{name}", std::process::id()));
        std::fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn the_time_stamps_of_several_ser_files_are_joined() {
        let paths = [
            temp_ser("b.ser", &[30], &[1_700_000_100.0]),
            temp_ser("a.ser", &[10, 20], &[1_700_000_000.0, 1_700_000_001.0]),
        ];
        let mut rec = Recording::open_files(&paths).unwrap();
        assert_eq!(first_values(&mut rec), vec![10.0, 20.0, 30.0]);
        let info = rec.info();
        assert!(info.has_timestamps);
        assert_eq!(info.start_time, Some(1_700_000_000.0));
        assert_eq!(
            rec.frame_timestamps(),
            Some(&[1_700_000_000.0, 1_700_000_001.0, 1_700_000_100.0][..])
        );
    }

    #[test]
    fn the_start_is_guessed_from_the_file_date_minus_the_length() {
        let path = temp_png("dated.png", 1);
        let end = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        std::fs::File::options()
            .write(true)
            .open(&path)
            .unwrap()
            .set_modified(end)
            .unwrap();
        // 500 frames at 25 per second is 20 seconds.
        let start = start_time_from_file_date(&path, 500, Some(25.0)).unwrap();
        assert!((start - 1_699_999_980.0).abs() < 1e-6, "{start}");
        // Without a frame rate there is no length to take off.
        assert_eq!(start_time_from_file_date(&path, 500, None), None);
        assert_eq!(
            start_time_from_file_date(Path::new("missing.avi"), 5, Some(25.0)),
            None
        );
    }

    #[test]
    fn the_play_duration_comes_from_the_frame_rate_or_the_time_stamps() {
        // 50 frames at 25 per second last 2 seconds.
        let avi = temp_avi("play.avi", 2, 25, &[1; 50], 1_700_000_000);
        assert_eq!(Recording::open(&avi).unwrap().play_duration(), Some(2.0));
        // Several videos play one after the other: the lengths add up.
        let first = temp_avi("play-a.avi", 2, 25, &[1; 25], 1_700_000_000);
        let second = temp_avi("play-b.avi", 2, 25, &[1; 50], 1_700_000_900);
        assert_eq!(
            Recording::open_files(&[first, second])
                .unwrap()
                .play_duration(),
            Some(3.0)
        );
        // A SER file has its times: last minus first.
        let ser = temp_ser(
            "play.ser",
            &[1, 2, 3],
            &[1_700_000_000.0, 1_700_000_001.0, 1_700_000_004.0],
        );
        assert_eq!(Recording::open(&ser).unwrap().play_duration(), Some(4.0));
        // Still frames carry no time.
        assert_eq!(
            Recording::open(&temp_png("play.png", 1))
                .unwrap()
                .play_duration(),
            None
        );
    }
}
