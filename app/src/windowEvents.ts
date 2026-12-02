// The window this page runs in (PLANETS-33). The app has several work windows, each its own web view with its own state. The backend
// sends the events that belong to one window (progress, menu clicks, files to open, the question before closing) to that window
// only, but a listener without a target hears every event whoever it is for, so the work listens with `listenHere`.

import { listen, type EventCallback, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWindow } from "@tauri-apps/api/window";

/** The label of the first work window; the ones File > New Window opens are `work-2`, `work-3` and so on (src-tauri/src/windows.rs). */
export const MAIN_WINDOW = "main";

/** The label of this window; the first one's outside Tauri (browser preview, tests). */
export function windowLabel(): string {
  try {
    return getCurrentWindow().label;
  } catch {
    return MAIN_WINDOW;
  }
}

/** Whether this is the window the app started with: what happens once per start (the update check, the preview measurement) is its job. */
export const isFirstWindow = (): boolean => windowLabel() === MAIN_WINDOW;

/** Listens to an event that the backend sends to this window, and to the ones it sends to all windows. */
export function listenHere<T>(event: string, handler: EventCallback<T>): Promise<UnlistenFn> {
  let target: string | undefined;
  try {
    target = getCurrentWindow().label;
  } catch {
    // Not running inside Tauri: there is no other window to tell apart.
  }
  return listen<T>(event, handler, target === undefined ? undefined : { target });
}
