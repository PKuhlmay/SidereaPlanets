//! Commands for the Align tab: Set Alignpoints, Align and Limit (`docs/workflow.md`, section 2).

use crate::CommandResult;
use crate::windows::WindowSession;
use planets_session::{
    AlignSettings, Aligned, Alignpoints, LimitSettings, Limited, Operation, PointSettings,
    RoiSettings,
};

/// Sets alignpoints on one frame, with the default threshold.
#[tauri::command]
pub async fn set_alignpoints(
    frame: u32,
    settings: PointSettings,
    session: WindowSession,
) -> CommandResult<Alignpoints> {
    Ok(session.set_alignpoints(frame, &settings)?)
}

/// Moves the *Threshold* slider.
#[tauri::command]
pub fn set_alignpoint_threshold(
    threshold: usize,
    session: WindowSession,
) -> CommandResult<Alignpoints> {
    Ok(session.set_alignpoint_threshold(threshold)?)
}

/// *Keep Alignpoints inside ScanFrame*: only the points inside `region` stay in use; without a region all of them do.
#[tauri::command]
pub fn set_alignpoint_region(
    region: Option<RoiSettings>,
    session: WindowSession,
) -> CommandResult<Alignpoints> {
    Ok(session.set_alignpoint_region(region)?)
}

/// Aligns all frames to the reference frame and rates them. Reports progress through the
/// `align-progress` event and stops on [`cancel_processing`].
#[tauri::command]
pub async fn align(settings: AlignSettings, session: WindowSession) -> CommandResult<Aligned> {
    Ok(session.align(&settings, &session.events())?)
}

/// Stops a running *Align*.
#[tauri::command]
pub fn cancel_processing(session: WindowSession) {
    session.cancel(Operation::Align);
}

/// Pauses or resumes a running *Align*.
#[tauri::command]
pub fn pause_processing(paused: bool, session: WindowSession) {
    session.pause(Operation::Align, paused);
}

/// *Limit*: the frames that stay and the mean shift of every point over them.
#[tauri::command]
pub fn limit(settings: LimitSettings, session: WindowSession) -> CommandResult<Limited> {
    Ok(session.limit(&settings)?)
}
