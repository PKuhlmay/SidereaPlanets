// Saving through the Tauri commands of the backend (export_commands.rs, sequence_commands.rs): Save image, Save Aligned,
// Save Integrated and the project file. The file dialogs are opened by the backend.

import { invoke } from "@tauri-apps/api/core";
import { listenHere } from "./windowEvents";
import { reactive } from "vue";
import { restoreCalibration } from "./calibration";
import { saveCrop } from "./cropTool";
import { saveGeometry } from "./geometryView";
import { t } from "./i18n";
import { failureText, runJob } from "./jobs";
import { jobLabel } from "./logic/jobLabel";
import { readCalibrationSection } from "./logic/calibration";
import { colourPayload, isNeutral } from "./logic/colour";
import { directoryOf, stem } from "./logic/exporting";
import { isMac } from "./logic/platform";
import { applyProject, buildProject, type ProjectFile } from "./logic/projectfile";
import { fileName } from "./logic/recent";
import { buildSequenceRequest } from "./logic/stack";
import { openRecording } from "./recording";
import { savedText, sendsToSiderea, type SavedImage } from "./logic/siderea";
import { imageKind } from "./logic/workflow";
import { siderea } from "./siderea";
import { advance } from "./steps";
import { doAllIsUpToDate, keepWaveletValuesForNextStack, runDoAll } from "./wavelet";
import { session, settings, status } from "./state";
import { savedVideoText } from "./logic/text";

export type ImageSource = "stack" | "wavelet";

export interface ExportFormatInfo {
  /** Name the backend knows the format by. */
  id: string;
  label: string;
  extension: string;
}

/** The format Save image uses; the menu next to the button sets it before the dialog opens. */
export const saveChoice = reactive({ format: "tiff16" });

/** The file types of Save image in a step (the Stack step offers more than the Save step). */
export const exportFormats = (source: ImageSource) => invoke<ExportFormatInfo[]>("export_formats", { source });

const folder = () => directoryOf(session.paths[0]);

/**
 * Save image: the stacked image in the Stack step, the processed one in the Wavelets and Save steps. There the file is
 * written the way the window shows it, with the values of the colour and tone cards applied; the Stack step shows the
 * stack as it is. If the layer values, Colour or LRGB changed since the last Do All, or none ran yet, Do All runs
 * first with the current values (as a job, so it shows progress and can be cancelled); a cancelled or failed Do All
 * saves nothing. A saved sharpened image marks the Save step done.
 */
export async function saveImage(): Promise<void> {
  if (status.busy) return;
  const source: ImageSource = imageKind(session.view) === "wavelet" ? "wavelet" : "stack";
  if (source === "wavelet" && !doAllIsUpToDate() && !(await runDoAll())) return;
  const values = colourPayload(settings.wavelet, settings.refine);
  try {
    // Send to Siderea sends every picture that is saved, from the Stack step as well; the project is named after the recording.
    const send = sendsToSiderea(isMac, siderea.send, siderea.available);
    const saved = await invoke<SavedImage | null>("save_image_as", {
      source,
      format: saveChoice.format,
      suggestedName: stem(session.fileName),
      directory: folder(),
      adjustments: source === "wavelet" && !isNeutral(values) ? values : null,
      // The crop belongs to the sharpened picture; the stack of the Stack step is always written whole.
      crop: source === "wavelet" ? saveCrop() : null,
      geometry: source === "wavelet" ? saveGeometry() : null,
      sendToSiderea: send ? stem(session.fileName) : null,
    });
    const path = saved?.path ?? null;
    status.result = saved ? savedText(fileName(saved.path), saved.sent) : t("save.status.cancelled");
    if (path && source === "wavelet") {
      session.saved = true;
      session.savedName = fileName(path);
      advance();
    } else if (path) {
      session.stackSaved = true;
    }
  } catch (e) {
    status.result = status.failure = failureText(t("save.name.image"), e);
  }
}

interface SavedVideo {
  path: string;
  frames: number;
}

interface SequenceProgress {
  done: number;
  total: number;
}

type VideoKind = { job: "Save Aligned Video" | "Save Averaged Video"; command: "save_aligned" | "save_integrated"; suffix: string };

/** The file dialog comes first, then the video is written as a job with progress, Cancel and Pause. */
async function saveVideo({ job: name, command, suffix }: VideoKind): Promise<void> {
  if (status.busy) return;
  try {
    const request = buildSequenceRequest(session, settings);
    const path = await invoke<string | null>("choose_video_path", {
      suggestedName: `${stem(session.fileName)}${suffix}`,
      directory: folder(),
    });
    if (!path) {
      status.result = t("save.status.cancelled");
      return;
    }
    await runJob(name, async (job) => {
      const total = request.stack.frames.length;
      job.progress(0, total, t("save.status.writingFrame", { done: 0 }));
      const unlisten = await listenHere<SequenceProgress>("sequence-progress", ({ payload }) =>
        job.progress(payload.done, payload.total, t("save.status.writingFrame", { done: payload.done })),
      );
      let saved: SavedVideo;
      try {
        saved = await invoke<SavedVideo>(command, { path, settings: request });
      } finally {
        unlisten();
      }
      return savedVideoText(fileName(saved.path), saved.frames);
    });
  } catch (e) {
    status.result = status.failure = failureText(jobLabel(name), e);
  }
}

/** Save Aligned Video: the frames that stay after Keep Best Frames, moved onto the reference frame, as an AVI. */
export const saveAligned = () => saveVideo({ job: "Save Aligned Video", command: "save_aligned", suffix: "_aligned" });

/** Save Averaged Video: the moving average over Average of n frames aligned frames, as an AVI. */
export const saveIntegrated = () =>
  saveVideo({ job: "Save Averaged Video", command: "save_integrated", suffix: "_integrated" });

/** Save Project… in the toolbar. */
export async function saveProject(): Promise<void> {
  if (session.paths.length === 0) {
    status.result = t("save.status.projectNoRecording");
    return;
  }
  try {
    const path = await invoke<string | null>("project_save_as", {
      project: buildProject(session.paths, settings),
      suggestedName: stem(session.fileName),
      directory: folder(),
    });
    status.result = path ? t("save.status.saved", { name: fileName(path) }) : t("save.status.cancelled");
  } catch (e) {
    status.result = status.failure = failureText(t("save.name.project"), e);
  }
}

interface LoadedProject {
  path: string;
  project: ProjectFile;
  missingFiles: string[];
}

/** Open Project… in the toolbar: asks for a project file and opens it. */
export async function openProject(): Promise<void> {
  try {
    const loaded = await invoke<LoadedProject | null>("project_open", { directory: folder() });
    if (loaded) await useProject(loaded);
  } catch (e) {
    status.result = status.failure = failureText(t("save.name.openProject"), e);
  }
}

/** Opens the project file at `path` (double click in Finder, dropped onto the window). */
export async function openProjectFile(path: string): Promise<void> {
  try {
    await useProject(await invoke<LoadedProject>("project_load", { path }));
  } catch (e) {
    status.result = status.failure = failureText(t("save.name.openProject"), e);
  }
}

/** Opens the recording of a project and puts its settings back. */
async function useProject(loaded: LoadedProject): Promise<void> {
  const { project, missingFiles } = loaded;
  if (missingFiles.length > 0) {
    status.result = t("save.status.openMissing", { names: missingFiles.map(fileName).join(", ") });
    return;
  }
  if (project.recording.length === 0) {
    status.result = t("save.status.openNoRecording");
    return;
  }
  // openRecording reports its own error and asks before it discards an unsaved result; the settings only apply to a recording that was opened.
  if (!(await openRecording(project.recording))) return;
  applyProject(settings, project);
  keepWaveletValuesForNextStack();
  // The darkframe, flatfield and reference image the project names are loaded again; one that is gone is reported, the rest opens.
  const problems = await restoreCalibration(readCalibrationSection(project.sections.calibration));
  status.result = [t("save.status.opened", { name: fileName(loaded.path) }), ...problems].join(" · ");
}
