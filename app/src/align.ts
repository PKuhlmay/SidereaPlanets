// The Alignpoints, Align and Limit steps: Set Alignpoints, Align and Limit call the backend commands (app/src-tauri/src/align_commands.rs)
// and write their results into `session`. Imported once by main.ts, which registers the handlers.
//
// Not available yet: No Align and Empty List have no handler; the status bar says so.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { handlers } from "./actions";
import { clearCrop } from "./cropTool";
import { failureText, runJob } from "./jobs";
import {
  alignArgs,
  bestFrame,
  keepInsideRegion,
  limitArgs,
  limitMessages,
  qualityPercent,
  roomForPoints,
  rotationMessage,
  setAlignpointsArgs,
  type AlignedAnswer,
  type AlignpointsAnswer,
  type AlignProgress,
  type LimitedAnswer,
} from "./logic/align";
import { atLeast } from "./logic/workflow";
import { showFrame } from "./recording";
import { session, settings, status } from "./state";
import { advance } from "./steps";

function showPoints(answer: AlignpointsAnswer) {
  session.alignpoints = answer.points.map((p) => ({ x: p.x, y: p.y, checked: true }));
  session.alignpointTotal = answer.total;
  settings.align.threshold = answer.threshold;
}

/**
 * A new Set Alignpoints or Align replaces the alignment, so everything built on the old one goes: Limit (frame choice
 * and point shifts), Stack, the sharpened image and the colour adjustment. The backend drops its copies at the same
 * time (`discard_results` in lib.rs). The steps after it are locked again; a step panel showing one of them moves to the
 * next open step (steps.ts).
 */
export function discardResults() {
  session.bestFrameHint = null;
  clearCrop();
  session.frames.forEach((f) => Object.assign(f, { checked: true, quality: null, difference: null, rotation: null }));
  session.alignpoints.forEach((p) => Object.assign(p, { shiftX: undefined, shiftY: undefined }));
  session.stackImage = null;
  session.processedImage = null;
  session.adjustedImage = null;
  session.stackSize = null;
  if (atLeast(session.step, "aligned")) session.step = "points";
}

async function setAlignpoints() {
  const roi = session.roi;
  if (roi && !roomForPoints(roi, settings.align.edgeDistance)) {
    status.result = "The region is too small for the distance from the edge; draw a larger region";
    return;
  }
  // The frame is read now: the Frame bar may move on while the points are searched, but they belong to this one.
  const frame = session.frame;
  await runJob("Set Alignpoints", async () => {
    const answer = await invoke<AlignpointsAnswer>("set_alignpoints", setAlignpointsArgs(frame, settings.align, roi, session.scanFrame));
    showPoints(answer);
    // Align and Stack register the other frames against this one (the backend keeps the same number).
    session.referenceFrame = frame;
    // Points that are set again start a new alignment.
    discardResults();
    if (answer.points.length === 0) {
      session.step = "loaded";
      return "No alignpoints found: lower the distances or widen Min./Max. brightness under Advanced";
    }
    session.step = "points";
    advance();
    return `${answer.points.length} alignpoints set`;
  });
}

/** The Threshold slider: the weakest points are dropped. */
export async function setThreshold(threshold: number) {
  settings.align.threshold = threshold;
  try {
    showPoints(await invoke<AlignpointsAnswer>("set_alignpoint_threshold", { threshold }));
  } catch (e) {
    status.result = failureText("Threshold", e);
  }
}

/**
 * Keep points inside the scan frame, or the scan frame itself, changed: the points in use are the ones inside it again. Like the
 * Threshold slider this works on the points that were set, so it only does anything between Set Alignpoints and Align.
 */
export async function refreshPointRegion() {
  if (session.step !== "points" || status.busy !== null) return;
  try {
    showPoints(await invoke<AlignpointsAnswer>("set_alignpoint_region", { region: keepInsideRegion(settings.align, session.scanFrame) }));
    if (settings.align.keepInsideScanFrame && session.scanFrame && session.alignpoints.length === 0) {
      status.result = "No alignpoint lies inside the scan frame: draw a larger one or turn off Keep points inside the scan frame";
    }
  } catch (e) {
    status.result = failureText("Keep points inside the scan frame", e);
  }
}

async function align() {
  await runJob("Align", async (job) => {
    // The backend drops its results when Align starts, so the window does the same.
    discardResults();
    const stop = await listen<AlignProgress>("align-progress", (event) =>
      job.progress(event.payload.done, event.payload.total, `Aligning frame: ${event.payload.done}`),
    );
    let answer: AlignedAnswer;
    try {
      answer = await invoke<AlignedAnswer>("align", alignArgs(settings.align, session.roi, session.scanFrame));
    } finally {
      stop();
    }
    const percent = qualityPercent(answer.frames.map((f) => f.quality));
    for (const frame of answer.frames) {
      const entry = session.frames[frame.index];
      if (entry) Object.assign(entry, { quality: percent[frame.index], difference: frame.difference, rotation: frame.rotation });
    }
    session.step = "aligned";
    advance();
    if (!settings.align.estimateRotation) return "Alignment finished";
    const rotation = rotationMessage(answer.frames.map((f) => f.rotation)) ?? "field rotation not known: too few alignpoints were found";
    return `Alignment finished · ${rotation}`;
  });
}

async function limit() {
  await runJob("Keep Best Frames", async () => {
    const answer = await invoke<LimitedAnswer>("limit", limitArgs(settings.align));
    const kept = new Set(answer.frames);
    session.frames.forEach((f) => (f.checked = kept.has(f.index)));
    answer.pointShifts.forEach((shift, i) => {
      const point = session.alignpoints[i];
      if (point) Object.assign(point, { shiftX: shift?.[0], shiftY: shift?.[1] });
    });
    // Limiting again after Stack makes that stack out of date.
    if (atLeast(session.step, "stacked")) {
      session.stackImage = null;
      session.processedImage = null;
      session.adjustedImage = null;
      session.stackSize = null;
    }
    session.step = "limited";
    advance();
    const qualities = answer.frames.flatMap((index) => session.frames[index]?.quality ?? []);
    const messages = limitMessages(answer.frames.length, session.frames.length, qualities);
    status.action = messages.action;
    return messages.result;
  });
}

/** R.o.Interest: the next drag in the image draws the region; pressed again, the region is dropped. */
function regionOfInterest() {
  if (session.roiDrawing) {
    session.roiDrawing = false;
    session.roi = null;
    settings.align.showRoi = false;
  } else {
    session.scanFrameDrawing = false;
    session.roiDrawing = true;
  }
}

/**
 * Scan Frames: the next drag in the image draws the scan frame, where the movement of the frames is looked for; pressed again while
 * it is drawn or there, it is dropped. Which points stay in use may change with it (Keep points inside the scan frame).
 */
function scanFrames() {
  if (session.scanFrameDrawing || session.scanFrame) {
    session.scanFrameDrawing = false;
    session.scanFrame = null;
    void refreshPointRegion();
  } else {
    session.roiDrawing = false;
    session.scanFrameDrawing = true;
  }
}

handlers.setAlignpoints = setAlignpoints;
handlers.scanFrames = scanFrames;
handlers.align = align;
handlers.limit = limit;
handlers.regionOfInterest = regionOfInterest;

/** Whether Go to Best Frame can be pressed: after Align, with a rated frame, outside a calculation. */
export const canGoToBestFrame = (): boolean =>
  atLeast(session.step, "aligned") && bestFrame(session.frames) !== null && status.busy === null;

/**
 * Go to Best Frame: shows the best frame (first of the ranking) in the image and the frame bar and opens the step Alignpoints, so
 * that Set Alignpoints takes it as reference frame. Nothing is discarded; the results stay until Set Alignpoints or Align runs again.
 */
export function goToBestFrame(): void {
  const best = bestFrame(session.frames);
  if (!canGoToBestFrame() || best === null) return;
  session.bestFrameHint = best;
  void showFrame(best);
  session.view = "alignpoints";
}
