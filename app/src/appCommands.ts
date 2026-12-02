// The commands of the Mac menu bar and of the keyboard shortcuts (logic/commands.ts, logic/keys.ts): what each does and
// whether it can run now. The toolbar buttons keep calling their functions directly; these call the same ones.

import { computed, reactive } from "vue";
import { invoke } from "@tauri-apps/api/core";
import { cancelJob, togglePause } from "./jobs";
import { commandEnabled, type CommandId, type CommandState } from "./logic/commands";
import { isMac } from "./logic/platform";
import { showEntries, showItems } from "./logic/menu";
import { atLeast, frameBarSteps, imageKind, viewSteps, type ViewStep } from "./logic/workflow";
import { openHelp } from "./helpWindow";
import { leave } from "./discard";
import { chooseFiles, clearRecent, newProject, recent, showNextFrame } from "./recording";
import { openProject, saveImage, saveProject } from "./saving";
import { openSettings } from "./settingsWindow";
import { about, session, settings, status } from "./state";
import { states } from "./steps";
import { checkForUpdates } from "./updater";
import { viewerControl } from "./viewerControl";

/** `settingsRequest` counts the requests for the Settings menu of the toolbar (Ctrl+, on Windows and Linux; the Mac has a Settings window). */
export const ui = reactive({ settingsRequest: 0 });

/** The check marks of the image area, which belong to the kind of image on screen (the Show menu of the image area and View > Show Image). */
export function showGroup(kind: ReturnType<typeof imageKind>): Record<string, boolean> {
  return (kind === "frame" ? settings.align : kind === "stack" ? settings.stack : settings.wavelet) as unknown as Record<string, boolean>;
}

/** Whether the image area has its Show menu: a recording is open and the step is not Open. */
const showVisible = (): boolean => session.info !== null && session.view !== "open";

/** Switches a check mark of View > Show Image, as the check box in the image area does; one that is not offered is ignored. */
export function toggleShow(key: string): void {
  const kind = imageKind(session.view);
  const entry = showEntries(kind, showGroup(kind), { visible: showVisible(), hasRoi: session.roi !== null }).find((e) => e.key === key);
  if (!entry?.enabled || !showItems(kind).some((item) => item.key === key)) return;
  showGroup(kind)[key] = !entry.checked;
}

export const commandState = computed<CommandState>(() => ({
  loaded: session.step !== "empty",
  busy: status.busy !== null,
  stacked: atLeast(session.step, "stacked"),
  hasImage: session.frameImage !== null || session.stackImage !== null || session.processedImage !== null,
  paused: status.busy?.paused ?? false,
  stepOpenable: Object.fromEntries(viewSteps.map((step) => [step.id, states.value[step.id].status !== "locked"])) as Record<ViewStep, boolean>,
  recent: recent.list,
  frameBar: session.info !== null && frameBarSteps.includes(session.view),
  show: showEntries(imageKind(session.view), showGroup(imageKind(session.view)), { visible: showVisible(), hasRoi: session.roi !== null }),
}));

/** Opens a step like a click on the step bar: not a locked step, and not during a calculation. */
export function goToStep(step: ViewStep): void {
  if (status.busy === null && states.value[step].status !== "locked") session.view = step;
}

/** Runs a command if it is possible now. */
export async function runCommand(id: CommandId): Promise<void> {
  if (!commandEnabled(id, commandState.value)) return;
  switch (id) {
    case "newProject":
      await newProject();
      return;
    case "newWindow":
      // Another work window with its own session; the backend opens it next to this one.
      return invoke<void>("new_window").catch(() => undefined);
    case "selectRecording":
      return chooseFiles();
    case "openProject":
      return openProject();
    case "clearRecent":
      return clearRecent();
    case "quit":
      return leave("quit");
    case "saveImage":
      return saveImage();
    case "saveProject":
      return saveProject();
    case "cancel":
      return cancelJob();
    case "togglePause":
      return togglePause();
    case "settings":
      // The Mac has a window of its own for the settings; Windows and Linux keep the Settings menu of the toolbar.
      if (isMac) return openSettings();
      ui.settingsRequest++;
      return;
    case "prevFrame":
      return showNextFrame(-1);
    case "nextFrame":
      return showNextFrame(1);
    case "checkForUpdates":
      return checkForUpdates();
    case "help":
      return openHelp();
    case "about":
      about.open = true;
      return;
    case "zoomIn":
      return viewerControl.zoom?.(1.25);
    case "zoomOut":
      return viewerControl.zoom?.(1 / 1.25);
    case "zoomFit":
      return viewerControl.fit?.();
    case "zoomActual":
      return viewerControl.actualSize?.();
  }
}
