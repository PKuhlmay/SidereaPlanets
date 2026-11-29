//! *Keep Alignpoints inside ScanFrame* and *Estimate rotation* in the session.

mod common;

use common::{FRAMES, align_settings, point_settings, session};
use planets_session::{AlignSettings, LimitSettings, NoProgress, PointSettings, RoiSettings};

const LEFT_HALF: RoiSettings = RoiSettings {
    x: 0,
    y: 0,
    width: 48,
    height: 96,
};

#[test]
fn only_the_points_inside_the_scan_frame_stay_in_use() {
    let session = session("scan-frame-points");
    let all = session.set_alignpoints(0, &point_settings()).unwrap();
    assert!(
        all.points.iter().any(|p| p.x >= 48),
        "points on both halves"
    );

    let left = session.set_alignpoint_region(Some(LEFT_HALF)).unwrap();
    assert!(!left.points.is_empty());
    assert!(left.points.len() < all.points.len());
    assert!(left.points.iter().all(|p| p.x < 48), "{:?}", left.points);
    // The slider keeps its range; the points that stay are the strongest ones, in the same order.
    assert_eq!((left.total, left.threshold), (all.total, all.threshold));
    let expected: Vec<_> = all.points.iter().filter(|p| p.x < 48).collect();
    assert_eq!(left.points.iter().collect::<Vec<_>>(), expected);

    // Align uses exactly these points: it tracks them and no others.
    let aligned = session.align(&align_settings(), &NoProgress).unwrap();
    assert_eq!(aligned.frames.len(), FRAMES as usize);
    let limited = session.limit(&LimitSettings::LowestQuality(0.0)).unwrap();
    assert_eq!(limited.point_shifts.len(), left.points.len());

    // Without the scan frame every point is back.
    let again = session.set_alignpoint_region(None).unwrap();
    assert_eq!(again.points, all.points);
}

#[test]
fn set_alignpoints_takes_the_scan_frame_along() {
    let session = session("scan-frame-set");
    let settings = PointSettings {
        keep_inside: Some(LEFT_HALF),
        ..point_settings()
    };
    let points = session.set_alignpoints(0, &settings).unwrap();
    assert!(!points.points.is_empty());
    assert!(
        points.points.iter().all(|p| p.x < 48),
        "{:?}",
        points.points
    );
    // The next Set Alignpoints without the option starts over with all points.
    let all = session.set_alignpoints(0, &point_settings()).unwrap();
    assert!(all.points.len() > points.points.len());
}

#[test]
fn each_frame_reports_its_rotation_only_with_estimate_rotation() {
    let session = session("estimate-rotation");
    session.set_alignpoints(0, &point_settings()).unwrap();
    let off = session.align(&align_settings(), &NoProgress).unwrap();
    assert!(off.frames.iter().all(|f| f.rotation.is_none()));

    let settings = AlignSettings {
        estimate_rotation: true,
        ..align_settings()
    };
    let on = session.align(&settings, &NoProgress).unwrap();
    assert_eq!(on.frames.len(), FRAMES as usize);
    for frame in &on.frames {
        // The frames only move sideways: no turn, and the shift is the one of the recording (one pixel per frame).
        let degrees = frame.rotation.expect("every frame has a rotation");
        assert!(degrees.abs() < 0.3, "frame {}: {degrees}", frame.index);
        assert!(
            (frame.shift_x - frame.index as f32).abs() < 0.5,
            "{frame:?}"
        );
    }
}
