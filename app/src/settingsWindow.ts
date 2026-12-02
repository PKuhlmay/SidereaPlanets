// The Settings window of the Mac (Cmd+, and Siderea Planets > Settings…): CPUs, Preview Area and the check boxes of the former
// Settings menu, in a window of its own above the work window it was opened from. Windows and Linux keep the Settings menu of the toolbar.

import { WebviewWindow } from "@tauri-apps/api/webviewWindow";
import { t } from "./i18n";
import { windowLabel } from "./windowEvents";

/** The query that makes the page show the settings instead of the work view (see main.ts). */
export const SETTINGS_QUERY = "view=settings";

const LABEL = "settings";
const inTauri = (): boolean => "__TAURI_INTERNALS__" in window;

/** Opens the Settings window, or brings it to the front when it is already open. */
export async function openSettings(): Promise<void> {
  if (!inTauri()) {
    // Browser preview of a dev build: a popup window does the same job.
    window.open(`?${SETTINGS_QUERY}`, LABEL, "popup,width=460,height=420");
    return;
  }
  const existing = await WebviewWindow.getByLabel(LABEL);
  if (existing) {
    await existing.setFocus();
    return;
  }
  const settings = new WebviewWindow(LABEL, {
    url: `index.html?${SETTINGS_QUERY}`,
    title: t("settings.title"),
    width: 460,
    height: 420,
    resizable: false,
    minimizable: false,
    maximizable: false,
    center: true,
    // Above the window it was opened from; closing that window closes it too.
    parent: windowLabel(),
  });
  settings.once("tauri://error", (event) => console.error("Settings window:", event.payload));
}

/** Closes the Settings window (Escape in it). */
export async function closeSettings(): Promise<void> {
  if (!inTauri()) {
    window.close();
    return;
  }
  const { getCurrentWindow } = await import("@tauri-apps/api/window");
  await getCurrentWindow().close();
}
