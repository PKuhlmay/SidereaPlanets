// Opening a recording and reading its frames through the Tauri commands of the backend.

import { reactive, ref } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { clearCrop } from "./cropTool";
import { confirmDiscard } from "./discard";
import { t } from "./i18n";
import { failureText } from "./jobs";
import { planetFromName } from "./logic/derotation";
import { pushRecent, removeRecent, fileName, firstFile, recentLabel } from "./logic/recent";
import { emptyCalibration, pathsStillLoaded, showsReference } from "./logic/calibration";
import { recordingFilters } from "./logic/recordingFormats";
import { session, settings, status, type RecordingInfo } from "./state";
import { onStorageChange } from "./storageSync";
import { framesText } from "./logic/text";
import { frameBarSteps } from "./logic/workflow";

const RECENT_KEY = "sp-recent";

function loadRecent(): string[][] {
  try {
    const parsed: unknown = JSON.parse(localStorage.getItem(RECENT_KEY) ?? "[]");
    return Array.isArray(parsed) ? parsed.filter((e): e is string[] => Array.isArray(e) && e.every((p) => typeof p === "string")) : [];
  } catch {
    return [];
  }
}

/** The files opened last, newest first (menu Recent Recordings). */
export const recent = reactive({ list: loadRecent() });
// The list is one for all windows: another window opened, cleared or removed an entry.
onStorageChange(RECENT_KEY, () => (recent.list = loadRecent()));

// Where frames come from. The default asks the backend; the design preview in dev builds swaps it for a generated image.
let readFrameImage = async (index: number): Promise<ImageData> => {
  // Binary layout: width (u32 LE), height (u32 LE), then RGBA bytes.
  const buffer = await invoke<ArrayBuffer>("read_frame", { index });
  const view = new DataView(buffer);
  const width = view.getUint32(0, true);
  const height = view.getUint32(4, true);
  return new ImageData(new Uint8ClampedArray(buffer, 8, width * height * 4), width, height);
};

export function setFrameReader(reader: (index: number) => Promise<ImageData>) {
  readFrameImage = reader;
}

// Drops answers that arrive after a newer frame was requested.
let latestRequest = 0;

/** The frame bar is under the image: a recording is open, the step works on single frames, and the image area shows a frame (not the reference image). */
export function frameBarShown(): boolean {
  if (!session.info || !frameBarSteps.includes(session.view)) return false;
  const reference = session.referenceImage !== null && showsReference(session.view, session.step, session.calibration);
  return !(session.view === "alignpoints" && reference);
}

/** The frame before or after the one shown (frame bar, ← and →); stays at the first and the last frame. */
export function showNextFrame(by: number): void {
  const last = Math.max(0, (session.info?.frameCount ?? 0) - 1);
  const next = Math.min(Math.max(session.frame + by, 0), last);
  if (next !== session.frame) void showFrame(next);
}

/** Shows frame `index`; false when it could not be read or a newer request replaced it (Play stops then). */
export async function showFrame(index: number): Promise<boolean> {
  const request = ++latestRequest;
  session.frame = index;
  try {
    const image = await readFrameImage(index);
    if (request !== latestRequest) return false;
    session.frameImage = image;
    return true;
  } catch (e) {
    if (request === latestRequest) status.result = status.failure = failureText(t("recording.error.showFrame"), e);
    return false;
  }
}

/** Reads a frame without showing it, so that Play can have the next one ready while the current one is on screen; null (with the error in the status bar) when it could not be read. */
export async function readFrameAhead(index: number): Promise<ImageData | null> {
  try {
    return await readFrameImage(index);
  } catch (e) {
    status.result = status.failure = failureText(t("recording.error.showFrame"), e);
    return null;
  }
}

/** Shows a frame that was read ahead (`readFrameAhead`). */
export function showFrameRead(index: number, image: ImageData): void {
  latestRequest++;
  session.frame = index;
  session.frameImage = image;
}

// Work that follows opening a recording, registered by the modules that need it (calibration.ts keeps the list of darkframe,
// flatfield and reference image in step with what the backend keeps for the new recording).
const openedHooks: Array<() => Promise<void>> = [];
export function onRecordingOpened(hook: () => Promise<void>): void {
  openedHooks.push(hook);
}

/** True while the backend opens a recording. */
export const opening = ref(false);

/** Select: asks for files and opens them. */
export async function chooseFiles() {
  // Several still frames together form one sequence, so multiple selection is allowed.
  // Filters and order of the "Open file(s)" dialog (docs/formats.md), named in the language of the window.
  const filters = [...recordingFilters(), { name: t("recording.filter.all"), extensions: ["*"] }];
  const picked = await openDialog({ multiple: true, directory: false, filters });
  if (picked && picked.length > 0) await openRecording(picked);
}

/** Opens a recording and starts the work over; false when it was not opened (the user kept the unsaved result, or the file failed). */
export async function openRecording(paths: string[]): Promise<boolean> {
  if (opening.value) return false;
  // A new recording throws the stack and the sharpened image away: ask first when they are not saved (PLANETS-30).
  if (!(await confirmDiscard("open"))) return false;
  let info: RecordingInfo;
  // Several large videos take a while to open: the status bar says what is being opened until the backend answers.
  opening.value = true;
  status.result = "";
  status.action = t("recording.opening", { name: recentLabel(paths) });
  try {
    info = await invoke<RecordingInfo>("open_recording", { paths });
  } catch (e) {
    status.result = status.failure = failureText(t("recording.error.open"), e);
    return false;
  } finally {
    opening.value = false;
    status.action = "";
  }
  // An image series is read in natural order: its name is the first file after sorting, not the one picked first.
  startSession(info, fileName(firstFile(paths)));
  session.paths = [...paths];
  recent.list = pushRecent(recent.list, paths);
  storeRecent();
  for (const hook of openedHooks) await hook();
  await showFrame(0);
  status.result = t("recording.loaded", { frames: framesText(info.frameCount) });
  return true;
}

/** Clear Recent: empties the list of Recent Recordings, in the window and in the menu bar. */
export function clearRecent(): void {
  recent.list = [];
  storeRecent();
}

/** Removes one entry from the list of Recent Recordings, in the window and in the menu bar; the file stays where it is. */
export function removeRecentEntry(paths: string[]): void {
  recent.list = removeRecent(recent.list, paths);
  storeRecent();
}

function storeRecent(): void {
  try {
    localStorage.setItem(RECENT_KEY, JSON.stringify(recent.list));
  } catch {
    // The list then lasts for this run only.
  }
}

/** What a recording and its results leave behind in the window: forgotten when another recording opens and on New Project. */
function forgetWork() {
  // A frame that is still on its way must not show up after this.
  latestRequest++;
  session.paths = [];
  session.saved = false;
  session.savedName = "";
  session.stackSaved = false;
  session.frame = 0;
  session.frameImage = null;
  session.stackImage = null;
  clearCrop();
  session.processedImage = null;
  session.adjustedImage = null;
  session.clipboardImage = null;
  session.differenceImage = null;
  session.toneView = "current";
  session.stackSize = null;
  session.alignpoints = [];
  session.referenceFrame = 0;
  session.alignpointTotal = 0;
  session.roi = null;
  session.bestFrameHint = null;
  session.maskImage = null;
  session.roiDrawing = false;
  session.scanFrame = null;
  session.scanFrameDrawing = false;
  session.derotation = null;
  settings.align.threshold = 0;
  status.progress = 0;
  status.action = "";
  status.position = "";
}

/** Puts the window into the state "recording loaded". */
export function startSession(info: RecordingInfo, name: string) {
  forgetWork();
  session.info = info;
  session.fileName = name;
  session.step = "loaded";
  // After Select the next open step is Alignpoints.
  session.view = "alignpoints";
  // De-rotate images: the start time of this file (or none) and the planet its name gives; the check box stays as it is.
  settings.stack.startTime = info.startTime;
  settings.stack.planet = planetFromName(name) ?? settings.stack.planet;
  session.frames = Array.from({ length: info.frameCount }, (_, index) => ({ index, checked: true, quality: null, difference: null, rotation: null }));
  // No "process in colour?" question: the recording decides (Settings > Autodetect Colour/BW).
  settings.colour = info.color !== "Mono";
}

/**
 * File > New Project: the window goes back to the start, as after launching the app. The recording and every result are closed in
 * the backend as well; the settings, the schemes and the list of recent recordings stay. False when nothing was cleared (the user
 * kept the unsaved result, or the backend could not close the recording).
 */
export async function newProject(): Promise<boolean> {
  if (opening.value) return false;
  if (!(await confirmDiscard("newProject"))) return false;
  try {
    await invoke("close_recording");
  } catch (e) {
    status.result = status.failure = failureText(t("recording.error.newProject"), e);
    return false;
  }
  forgetWork();
  session.info = null;
  session.fileName = "";
  session.step = "empty";
  session.view = "open";
  session.frames = [];
  session.calibration = emptyCalibration();
  session.referenceImage = null;
  Object.assign(settings.calibration, pathsStillLoaded(settings.calibration, emptyCalibration()));
  session.showMask = false;
  session.before = false;
  session.compareDivider = 0.5;
  session.oriented = { shown: null, before: null };
  settings.stack.startTime = null;
  status.result = "";
  return true;
}
