// Settings > Show Advanced Controls is one setting for all windows (PLANETS-33): it is kept in localStorage, which the windows share,
// and a window that opens later or sees another one change it takes the stored value. Taking the stored value only sets the box:
// the Advanced sections open when the user ticks the box in this window (steps.ts), never because a value was loaded or synced, so a
// section closed by hand stays closed after a restart, in a new window and when another window ticks the box.

import { watch } from "vue";
import { settings } from "./state";
import { onStorageChange } from "./storageSync";

export const ADVANCED_CONTROLS_KEY = "sp-advanced-controls";

function load(): boolean {
  try {
    return localStorage.getItem(ADVANCED_CONTROLS_KEY) === "on";
  } catch {
    // Storage can be blocked; the setting then starts off.
    return false;
  }
}

let adopting = false;

/** True while the box is set from the stored value instead of by the user (steps.ts must not open the sections then). */
export const isAdoptingAdvancedControls = (): boolean => adopting;

function adopt(): void {
  adopting = true;
  try {
    settings.menu.advancedControls = load();
  } finally {
    adopting = false;
  }
}

/** Reads the remembered value, then remembers every change and follows the other windows. Call once at start. */
export function startAdvancedControlsStore(): void {
  adopt();
  // Another window changed it: the setting is one for all windows.
  onStorageChange(ADVANCED_CONTROLS_KEY, adopt);
  watch(
    () => settings.menu.advancedControls,
    (on) => {
      try {
        localStorage.setItem(ADVANCED_CONTROLS_KEY, on ? "on" : "off");
      } catch {
        // see load()
      }
    },
  );
}
