//! Darkframe, flatfield and reference image in the session (`docs/stacking.md`): they change what every step reads from the
//! recording, and loading or removing one throws away the results that were made without it.

mod common;

use common::{FRAMES, align_settings, point_settings, session, stack_settings};
use planets_core::Image;
use planets_io::export::{ExportFormat, save_image};
use planets_session::{LimitSettings, NoProgress, Session, SessionError};
use std::path::PathBuf;

const SIZE: u32 = 96;

fn folder(name: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("planets-calibration-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// A gray picture of the size of the recording; `value` gets the pixel position, so a test can make a gradient.
fn picture(name: &str, file: &str, value: impl Fn(u32, u32) -> f32) -> PathBuf {
    let mut image = Image::new(SIZE, SIZE, 1);
    for y in 0..SIZE {
        for x in 0..SIZE {
            image.data[(y * SIZE + x) as usize] = value(x, y);
        }
    }
    save_image(&image, &folder(name).join(file), ExportFormat::Png16).unwrap()
}

/// The first sample (red) of a pixel of frame 0 as the window shows it, 0..=255.
fn shown(session: &Session, x: u32, y: u32) -> i32 {
    let frame = session.read_frame(0).unwrap();
    i32::from(frame.rgba()[((y * SIZE + x) * 4) as usize])
}

#[test]
fn a_darkframe_is_subtracted_from_every_frame_that_is_read() {
    let session = session("dark-read");
    // The background of the synthetic frames is 0.25 (64 of 255); a dark of 0.1 takes 25.5 off.
    let before = shown(&session, 0, 0);
    let dark = picture("dark-read", "dark.png", |_, _| 0.1);
    let file = session.load_darkframe(&[dark]).unwrap();
    assert_eq!(
        (file.name.as_str(), file.width, file.height),
        ("dark.png", SIZE, SIZE)
    );
    let after = shown(&session, 0, 0);
    assert!((before - after - 26).abs() <= 1, "{before} -> {after}");
    assert!(session.calibration_info().unwrap().darkframe.is_some());

    session.remove_darkframe().unwrap();
    assert_eq!(shown(&session, 0, 0), before);
    assert!(session.calibration_info().unwrap().darkframe.is_none());
}

#[test]
fn a_flatfield_divides_the_frames_by_its_normalised_light() {
    let session = session("flat-read");
    // Left half 0.5, right half 1.0: mean 0.75, gains 2/3 and 4/3.
    let flat = picture("flat-read", "flat.png", |x, _| {
        if x < SIZE / 2 { 0.5 } else { 1.0 }
    });
    let before_left = shown(&session, 0, 0);
    let before_right = shown(&session, SIZE - 1, 0);
    assert_eq!(before_left, before_right, "the background is even");
    session.load_flatfield(&[flat]).unwrap();
    let left = f64::from(shown(&session, 0, 0));
    let right = f64::from(shown(&session, SIZE - 1, 0));
    assert!((left - f64::from(before_left) * 1.5).abs() <= 1.5, "{left}");
    assert!(
        (right - f64::from(before_right) * 0.75).abs() <= 1.5,
        "{right}"
    );
}

#[test]
fn a_calibration_frame_of_another_size_is_refused_and_nothing_is_loaded() {
    let session = session("mismatch");
    let mut small = Image::new(48, 48, 1);
    small.data.fill(0.1);
    let path = save_image(
        &small,
        &folder("mismatch").join("small.png"),
        ExportFormat::Png16,
    )
    .unwrap();
    let error = session
        .load_darkframe(std::slice::from_ref(&path))
        .unwrap_err();
    assert_eq!(
        error,
        SessionError::Failed(
            "the darkframe is 48×48 with 1 channel (gray), the recording is 96×96 with 1 channel (gray)".into()
        )
    );
    assert!(session.load_flatfield(&[path]).is_err());
    assert_eq!(session.calibration_info().unwrap().darkframe, None);
}

#[test]
fn a_black_flatfield_is_refused() {
    let session = session("black-flat");
    let flat = picture("black-flat", "flat.png", |_, _| 0.0);
    let error = session.load_flatfield(&[flat]).unwrap_err();
    assert_eq!(
        error,
        SessionError::Failed("the flatfield is black, it has no light to divide by".into())
    );
}

#[test]
fn another_recording_keeps_only_what_fits() {
    let session = session("other-recording");
    let dark = picture("other-recording", "dark.png", |_, _| 0.1);
    session.load_darkframe(&[dark]).unwrap();
    // The same size again: the darkframe stays.
    let again = (0..2)
        .map(|i| picture("other-recording-b", &format!("frame{i}.png"), |_, _| 0.5))
        .collect::<Vec<_>>();
    session.open_recording(&again).unwrap();
    assert!(session.calibration_info().unwrap().darkframe.is_some());
    // A recording of another size: it does not belong to it any more.
    let mut small = Image::new(48, 48, 1);
    small.data.fill(0.5);
    let path = save_image(
        &small,
        &folder("other-recording-c").join("small.png"),
        ExportFormat::Png16,
    )
    .unwrap();
    session.open_recording(&[path]).unwrap();
    assert_eq!(session.calibration_info().unwrap().darkframe, None);
}

/// Everything built on an alignment is gone, the alignpoints are not.
fn assert_results_gone_points_kept(session: &Session) {
    assert_eq!(
        session.stacked_image().unwrap_err(),
        SessionError::NotStacked
    );
    assert_eq!(
        session.limit(&LimitSettings::BestCount(3)).err(),
        Some(SessionError::NotAligned)
    );
    assert!(session.set_alignpoint_threshold(0).unwrap().total > 0);
}

#[test]
fn loading_or_removing_a_darkframe_or_flatfield_discards_the_results_but_keeps_the_points() {
    let (session, _) = common::processed("dark-discards");
    let dark = picture("dark-discards", "dark.png", |_, _| 0.05);
    session.load_darkframe(&[dark]).unwrap();
    assert_results_gone_points_kept(&session);

    let (session, _) = common::processed("flat-discards");
    let flat = picture("flat-discards", "flat.png", |x, _| 0.5 + x as f32 / 200.0);
    session.load_flatfield(&[flat]).unwrap();
    assert_results_gone_points_kept(&session);

    let (session, _) = common::processed("remove-dark-discards");
    session.remove_darkframe().unwrap();
    assert_results_gone_points_kept(&session);

    let (session, _) = common::processed("remove-flat-discards");
    session.remove_flatfield().unwrap();
    assert_results_gone_points_kept(&session);
}

#[test]
fn the_stack_is_made_of_calibrated_frames() {
    let session = session("dark-stack");
    let points = session.set_alignpoints(0, &point_settings()).unwrap();
    session.align(&align_settings(), &NoProgress).unwrap();
    let plain = session
        .stack(&stack_settings(&points), &NoProgress)
        .unwrap();
    let before = i32::from(session.stacked_image().unwrap().rgba()[0]);
    assert_eq!(plain.frames, FRAMES);

    let dark = picture("dark-stack", "dark.png", |_, _| 0.1);
    session.load_darkframe(&[dark]).unwrap();
    session.align(&align_settings(), &NoProgress).unwrap();
    session
        .stack(&stack_settings(&points), &NoProgress)
        .unwrap();
    let after = i32::from(session.stacked_image().unwrap().rgba()[0]);
    assert!((before - after - 26).abs() <= 1, "{before} -> {after}");
}

#[test]
fn a_reference_image_is_what_the_alignpoints_are_set_on_and_the_frames_are_aligned_to() {
    // The last frame is shifted by FRAMES - 1 pixels against the first.
    let last = FRAMES - 1;
    let recording = session("reference-frame");
    let frame = recording.read_frame(last).unwrap();
    let reference = picture("reference", "reference.png", |x, y| {
        f32::from(frame.rgba()[((y * SIZE + x) * 4) as usize]) / 255.0
    });
    // Without the image the frame the points are set on is the reference.
    recording.set_alignpoints(last, &point_settings()).unwrap();
    let aligned = recording.align(&align_settings(), &NoProgress).unwrap();
    assert!(aligned.frames[last as usize].shift_x.abs() < 0.3);
    assert!(aligned.frames[0].shift_x.abs() > 3.0);

    // With the image loaded, the frame number given to Set Alignpoints does not matter: the last frame is the one that fits.
    let loaded = common::session("reference-image");
    loaded.load_reference_image(&reference).unwrap();
    let on_image = loaded.set_alignpoints(0, &point_settings()).unwrap();
    assert!(!on_image.points.is_empty());
    let aligned = loaded.align(&align_settings(), &NoProgress).unwrap();
    let rated = &aligned.frames[last as usize];
    assert!(rated.shift_x.abs() < 0.3, "{rated:?}");
    assert!(aligned.frames[0].shift_x.abs() > 3.0);
    assert_eq!(loaded.reference_image().unwrap().width(), SIZE);
}

#[test]
fn loading_or_removing_a_reference_image_takes_the_alignpoints_and_all_results_with_it() {
    let (session, _) = common::processed("reference-discards");
    let reference = picture("reference-discards", "reference.png", |_, _| 0.3);
    session.load_reference_image(&reference).unwrap();
    assert_eq!(
        session.stacked_image().unwrap_err(),
        SessionError::NotStacked
    );
    assert_eq!(session.set_alignpoint_threshold(0).unwrap().total, 0);
    assert!(session.calibration_info().unwrap().reference.is_some());

    session.set_alignpoints(0, &point_settings()).unwrap();
    session.remove_reference_image().unwrap();
    assert_eq!(session.set_alignpoint_threshold(0).unwrap().total, 0);
    assert!(session.calibration_info().unwrap().reference.is_none());
    assert_eq!(
        session.reference_image().unwrap_err(),
        SessionError::NoReferenceImage
    );
}

#[test]
fn a_reference_image_must_be_the_size_of_the_recording() {
    let session = session("reference-size");
    let mut small = Image::new(48, 48, 1);
    small.data.fill(0.3);
    let path = save_image(
        &small,
        &folder("reference-size").join("small.png"),
        ExportFormat::Png16,
    )
    .unwrap();
    let error = session.load_reference_image(&path).unwrap_err();
    assert_eq!(
        error,
        SessionError::Failed(
            "the reference image is 48×48 with 1 channel (gray), the recording is 96×96 with 1 channel (gray)".into()
        )
    );
}

#[test]
fn a_reference_image_is_used_as_it_is_and_not_calibrated() {
    let session = session("reference-raw");
    let reference = picture("reference-raw", "reference.png", |_, _| 0.5);
    session.load_reference_image(&reference).unwrap();
    let dark = picture("reference-raw", "dark.png", |_, _| 0.2);
    session.load_darkframe(&[dark]).unwrap();
    let shown = session.reference_image().unwrap();
    assert_eq!(shown.rgba()[0], 128);
}

#[test]
fn the_stack_can_be_stretched_to_the_full_range() {
    let session = session("stretch");
    let points = session.set_alignpoints(0, &point_settings()).unwrap();
    session.align(&align_settings(), &NoProgress).unwrap();
    session
        .stack(&stack_settings(&points), &NoProgress)
        .unwrap();
    let range = |session: &Session| {
        let rgba = session.stacked_image().unwrap().into_rgba();
        let reds: Vec<u8> = rgba.iter().step_by(4).copied().collect();
        (*reds.iter().min().unwrap(), *reds.iter().max().unwrap())
    };
    let (low, high) = range(&session);
    assert!(
        high < 255,
        "the plain stack does not reach white: {low}..{high}"
    );

    let mut stretched = stack_settings(&points);
    stretched.stretch_histogram = true;
    session.stack(&stretched, &NoProgress).unwrap();
    assert_eq!(range(&session), (0, 255));
}

#[test]
fn closing_the_recording_drops_the_darkframe_and_the_reference_image() {
    let session = session("close-calibration");
    let dark = picture("close-calibration", "dark.png", |_, _| 0.1);
    let reference = picture("close-calibration", "reference.png", |_, _| 0.5);
    session.load_darkframe(&[dark]).unwrap();
    session.load_reference_image(&reference).unwrap();
    session.close_recording().unwrap();
    assert_eq!(session.calibration_info().unwrap(), Default::default());
    assert!(session.reference_image().is_err());
}
