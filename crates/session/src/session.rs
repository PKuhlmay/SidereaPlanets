//! The [`Session`]: everything one open recording and the work built on it consist of.

use crate::{
    SessionError,
    align::AlignState,
    calibration::CalibrationState,
    color::ColorState,
    compute::{ComputeState, logical_cores},
    export::ExportState,
    image::RgbaImage,
    progress::Operation,
    stack::StackState,
    wavelet::WaveletState,
};
use planets_core::Image;
use planets_io::recording::{Recording, RecordingInfo as IoInfo, start_time_from_file_date};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
};

/// Summary of an opened recording, as shown in the UI.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingInfo {
    pub format: &'static str,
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
    /// The file has a time for every frame (SER trailer), which De-rotate images uses.
    pub has_timestamps: bool,
    /// When the recording started, Unix seconds (UTC): from the SER file, else guessed from the file date (see
    /// `start_time_from_file_date`).
    pub start_time: Option<f64>,
    /// `start_time` is a guess from the date of the file, not a time the file records.
    pub start_time_from_file_date: bool,
    /// How long playing all frames takes at the speed they were taken, in seconds (frame bar, Play): from the frame rate or the
    /// time stamps; `None` for still frames.
    pub duration: Option<f64>,
    /// Several videos opened together: each file in the order they play, with its frames. Empty for one file or still frames.
    pub parts: Vec<RecordingPart>,
}

/// One of several videos opened together as one recording.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordingPart {
    /// The file name, without the folder.
    pub name: String,
    pub frame_count: u32,
}

impl From<IoInfo> for RecordingInfo {
    fn from(i: IoInfo) -> Self {
        Self {
            format: i.format,
            codec: i.codec,
            width: i.width,
            height: i.height,
            bit_depth: i.bit_depth,
            frame_count: i.frame_count,
            color: i.color,
            fps: i.fps,
            observer: i.observer,
            instrument: i.instrument,
            telescope: i.telescope,
            has_timestamps: i.has_timestamps,
            start_time: i.start_time,
            start_time_from_file_date: false,
            duration: None,
            parts: Vec::new(),
        }
    }
}

/// The state behind the workflow steps (Open, Alignpoints, Align, Limit, Stack, Wavelets, Save):
/// the open recording, the results of every step, the thread pool of the *CPUs* field and the Cancel
/// and Pause flags of the long operations. A user interface owns one session and calls the step
/// methods, which live next to the step they belong to (`align.rs`, `stack.rs`, ...).
///
/// All methods take `&self`: the session can be shared between threads, and Cancel and Pause can
/// be called while another thread runs an operation.
pub struct Session {
    pub(crate) recording: Mutex<Option<Recording>>,
    pub(crate) compute: Arc<ComputeState>,
    pub(crate) align: AlignState,
    pub(crate) calibration: CalibrationState,
    pub(crate) stack: StackState,
    pub(crate) wavelet: WaveletState,
    pub(crate) color: ColorState,
    pub(crate) export: ExportState,
}

impl Session {
    /// A session without a recording that calculates on all logical cores.
    pub fn new() -> Result<Self, SessionError> {
        Ok(Self::with_compute(Arc::new(ComputeState::with_threads(
            logical_cores(),
        )?)))
    }

    /// A session without a recording that calculates in a pool it shares with others (see [`crate::Sessions`]).
    pub(crate) fn with_compute(compute: Arc<ComputeState>) -> Self {
        Self {
            recording: Mutex::default(),
            compute,
            align: AlignState::default(),
            calibration: CalibrationState::default(),
            stack: StackState::default(),
            wavelet: WaveletState::default(),
            color: ColorState::default(),
            export: ExportState::default(),
        }
    }

    /// Whether a recording is open.
    pub fn has_recording(&self) -> bool {
        self.recording
            .lock()
            .is_ok_and(|recording| recording.is_some())
    }

    /// Opens the files picked in the dialog: one or more videos (several play one after the other), or one or more still
    /// frames as a sequence.
    /// The recording replaces the open one; results built on the old one stay until the next
    /// Set Alignpoints (the window starts over at Open).
    pub fn open_recording(&self, paths: &[PathBuf]) -> Result<RecordingInfo, SessionError> {
        let mut recording = Recording::open_files(paths).map_err(SessionError::failed)?;
        let mut info: RecordingInfo = recording.info().into();
        info.duration = recording.play_duration();
        info.parts = recording
            .video_parts()
            .into_iter()
            .map(|(path, frame_count)| RecordingPart {
                name: path.file_name().map_or_else(
                    || path.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                ),
                frame_count,
            })
            .collect();
        if info.start_time.is_none() {
            info.start_time = match paths {
                [path] => start_time_from_file_date(path, info.frame_count, info.fps),
                _ => recording.start_time_from_file_dates(),
            };
            info.start_time_from_file_date = info.start_time.is_some();
        }
        // A darkframe, flatfield or reference image of another size or color does not belong to this recording.
        let first = recording.read_frame(0).map_err(SessionError::failed)?;
        self.calibration
            .keep_only_fitting(planets_core::calibration::layout(&first))?;
        *crate::error::lock(&self.recording)? = Some(recording);
        Ok(info)
    }

    /// Closes the open recording and forgets everything built on it: the alignpoints and the registration, the stack, the
    /// sharpened image, the colour adjustment, the images *Save image* writes, and the darkframe, flatfield and reference image.
    /// The session is then as after [`Session::new`], except for the number of CPUs (the window starts a new project).
    pub fn close_recording(&self) -> Result<(), SessionError> {
        *crate::error::lock(&self.recording)? = None;
        self.align.clear()?;
        self.calibration.clear()?;
        self.discard_results();
        Ok(())
    }

    /// One frame of the open recording.
    pub fn read_frame(&self, index: u32) -> Result<RgbaImage, SessionError> {
        Ok(RgbaImage::from_image(&self.read(index)?))
    }

    /// One frame at full precision, for the calculations: the darkframe is subtracted and the flatfield divided out when
    /// they are loaded.
    pub(crate) fn read(&self, index: u32) -> Result<Image, SessionError> {
        let frame = self.read_raw(index)?;
        self.calibration.apply(frame)
    }

    /// One frame as the recording holds it.
    pub(crate) fn read_raw(&self, index: u32) -> Result<Image, SessionError> {
        let mut guard = crate::error::lock(&self.recording)?;
        let recording = guard.as_mut().ok_or(SessionError::NoRecording)?;
        recording.read_frame(index).map_err(SessionError::failed)
    }

    /// The number of frames of the open recording.
    pub(crate) fn frame_count(&self) -> Result<u32, SessionError> {
        let guard = crate::error::lock(&self.recording)?;
        Ok(guard
            .as_ref()
            .ok_or(SessionError::NoRecording)?
            .info()
            .frame_count)
    }

    /// Forgets everything that was built on the current alignment: the stack, the sharpened image, the colour
    /// adjustment and the two images *Save image* writes. Called when Set Alignpoints, Align or Limit run again, so
    /// that no old image stays around and *Save image* cannot write one.
    pub(crate) fn discard_results(&self) {
        self.stack.clear();
        self.wavelet.clear();
        self.color.clear();
        self.export.clear();
    }

    /// The darkframe, the flatfield or the reference image changed: the registration and everything built on it was made
    /// without them. The alignpoints stay.
    pub(crate) fn forget_results(&self) -> Result<(), SessionError> {
        crate::error::lock(&self.align.results)?.clear();
        self.discard_results();
        Ok(())
    }

    /// The reference changed: the alignpoints belonged to the old one, so they go too.
    pub(crate) fn forget_alignment(&self) -> Result<(), SessionError> {
        crate::error::lock(&self.align.candidates)?.clear();
        *crate::error::lock(&self.align.threshold)? = 0;
        self.forget_results()
    }

    /// Stops a running operation; it then returns [`SessionError::Cancelled`]. Without a running operation the
    /// Cancel is forgotten when the next one starts.
    pub fn cancel(&self, operation: Operation) {
        self.job_control(operation).cancel();
    }

    /// Stops every running operation, for a session that is about to be dropped (its window closed).
    pub fn cancel_all(&self) {
        for operation in [Operation::Align, Operation::Stack, Operation::Wavelet] {
            self.cancel(operation);
        }
    }

    /// Pauses or resumes a running operation (between two frames, for the wavelets between two layers).
    pub fn pause(&self, operation: Operation, paused: bool) {
        self.job_control(operation).pause(paused);
    }

    pub(crate) fn job_control(&self, operation: Operation) -> &crate::progress::JobControl {
        match operation {
            Operation::Align => &self.align.control,
            Operation::Stack | Operation::Sequence => &self.stack.control,
            Operation::Wavelet => &self.wavelet.control,
        }
    }

    /// The number of logical cores: the default and the upper end of the *CPUs* field.
    pub fn cpu_count(&self) -> usize {
        logical_cores()
    }

    /// *CPUs*: from now on the calculations use this many threads, in every session that shares the pool. Returns the number in use,
    /// which differs from `count` when that was outside 1 to the number of logical cores.
    pub fn set_cpus(&self, count: u32) -> Result<usize, SessionError> {
        self.compute.set_threads(count)
    }

    /// The number of threads the calculations use now.
    pub fn cpus(&self) -> usize {
        self.compute.threads()
    }
}
