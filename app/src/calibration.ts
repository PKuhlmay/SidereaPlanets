// Darkframe, Flatfield and Reference Image through the commands of src-tauri/src/calibration_commands.rs
// (docs/stacking.md, "Darkframe und Flatfield" and "Referenzbild"). The pictures live in the backend; the window keeps the
// list of what is loaded (`session.calibration`) and the paths they came from (`settings.calibration`, stored in the project).

import { invoke } from "@tauri-apps/api/core";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { discardResults } from "./align";
import { t } from "./i18n";
import { failureText, runJob } from "./jobs";
import {
  emptyCalibration,
  loadedText,
  pathsStillLoaded,
  removedText,
  type CalibrationFile,
  type CalibrationInfo,
  type CalibrationKind,
  type CalibrationPaths,
} from "./logic/calibration";
import { onRecordingOpened, showFrame } from "./recording";
import { session, settings, status } from "./state";

// A darkframe or flatfield is one image, or a video or a series that is averaged (docs/stacking.md); the reference image is one image.
const imageFilters = () => [
  { name: t("calibration.filter.stills"), extensions: ["bmp", "jpg", "jpeg", "tif", "tiff", "png"] },
  { name: t("calibration.filter.fits"), extensions: ["fit", "fits", "fts"] },
];
const masterFilters = () => [
  { name: t("calibration.filter.video"), extensions: ["avi", "ser"] },
  ...imageFilters(),
  { name: t("calibration.filter.all"), extensions: ["*"] },
];

const loadCommand = { darkframe: "load_darkframe", flatfield: "load_flatfield" } as const;
const removeCommand = { darkframe: "remove_darkframe", flatfield: "remove_flatfield", reference: "remove_reference_image" } as const;

/** Whether the buttons of the panels can be pressed: a recording is open and nothing is calculated. */
export const canLoadCalibration = (): boolean => session.step !== "empty" && status.busy === null;

// Binary layout: width (u32 LE), height (u32 LE), then RGBA bytes.
async function fetchReferenceImage(): Promise<ImageData> {
  const buffer = await invoke<ArrayBuffer>("reference_image");
  const view = new DataView(buffer);
  const width = view.getUint32(0, true);
  const height = view.getUint32(4, true);
  return new ImageData(new Uint8ClampedArray(buffer, 8, width * height * 4), width, height);
}

/** Asks the backend what is loaded and brings the window in step: the list, the paths, the picture of the reference image. */
export async function refreshCalibration(): Promise<void> {
  let info: CalibrationInfo;
  try {
    info = await invoke<CalibrationInfo>("calibration_info");
  } catch {
    info = emptyCalibration();
  }
  session.calibration = info;
  Object.assign(settings.calibration, pathsStillLoaded(settings.calibration, info));
  session.referenceImage = null;
  if (info.reference) {
    try {
      session.referenceImage = await fetchReferenceImage();
    } catch {
      // The picture is only for showing; the reference image still works.
    }
  }
}

onRecordingOpened(refreshCalibration);

/**
 * A darkframe, flatfield or reference image changed: the frames are read differently now, so what was built on the old ones is
 * gone, as when Set Alignpoints runs again (the backend dropped its copies). A new reference image takes the alignpoints, which
 * belonged to the old one, with it. The frame on screen is read again.
 */
async function changed(kind: CalibrationKind): Promise<void> {
  discardResults();
  if (kind === "reference") {
    session.alignpoints = [];
    session.alignpointTotal = 0;
    session.bestFrameHint = null;
    settings.align.threshold = 0;
    session.step = "loaded";
  }
  await showFrame(session.frame);
}

/** Loads the files as darkframe or flatfield (a video or a series is averaged), or the one file as reference image. */
export async function loadCalibration(kind: CalibrationKind, paths: string[]): Promise<boolean> {
  if (paths.length === 0 || status.busy) return false;
  let loaded = false;
  await runJob(t(`calibration.job.${kind}`), async (job) => {
    job.progress(0, 1, t(`calibration.loading.${kind}`));
    const file =
      kind === "reference"
        ? await invoke<CalibrationFile>("load_reference_image", { path: paths[0] })
        : await invoke<CalibrationFile>(loadCommand[kind], { paths });
    session.calibration[kind] = file;
    if (kind === "reference") {
      settings.calibration.reference = paths[0];
      session.referenceImage = await fetchReferenceImage();
    } else {
      settings.calibration[kind] = [...paths];
    }
    await changed(kind);
    loaded = true;
    return loadedText(kind, file);
  });
  return loaded;
}

/** The Load button of a row: the file dialog, then the loading. */
export async function chooseCalibration(kind: CalibrationKind): Promise<void> {
  if (!canLoadCalibration()) return;
  const picked = await openDialog({
    multiple: kind !== "reference",
    directory: false,
    filters: kind === "reference" ? imageFilters() : masterFilters(),
  });
  const paths = picked === null ? [] : Array.isArray(picked) ? picked : [picked];
  await loadCalibration(kind, paths);
}

/** The Remove button of a row. */
export async function removeCalibration(kind: CalibrationKind): Promise<void> {
  if (!canLoadCalibration() || session.calibration[kind] === null) return;
  try {
    await invoke(removeCommand[kind]);
  } catch (e) {
    status.result = status.failure = failureText(t(`calibration.removeFailed.${kind}`), e);
    return;
  }
  session.calibration[kind] = null;
  if (kind === "reference") {
    settings.calibration.reference = null;
    session.referenceImage = null;
  } else {
    settings.calibration[kind] = [];
  }
  await changed(kind);
  status.result = removedText(kind);
}

/**
 * Open Project: loads what the project file names and takes out what it does not (the recording may have kept a darkframe of
 * the same size from before). A file that is gone is reported and skipped; the rest of the project opens.
 */
export async function restoreCalibration(saved: CalibrationPaths): Promise<string[]> {
  // What could not be loaded, as the status bar words it ("Load Darkframe failed: …").
  const problems: string[] = [];
  const wanted: Array<[CalibrationKind, string[]]> = [
    ["darkframe", saved.darkframe],
    ["flatfield", saved.flatfield],
    ["reference", saved.reference ? [saved.reference] : []],
  ];
  for (const [kind, paths] of wanted) {
    if (paths.length === 0) {
      if (session.calibration[kind] !== null) await removeCalibration(kind);
    } else if (!(await loadCalibration(kind, paths))) {
      problems.push(status.result);
    }
  }
  return problems;
}
