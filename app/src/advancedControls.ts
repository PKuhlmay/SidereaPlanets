// Settings > Show Advanced Controls is one setting for all windows (PLANETS-33): it is kept in localStorage, which the windows share,
// and a window that opens later or sees another one change it takes the stored value.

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

/** Reads the remembered value, then remembers every change and follows the other windows. Call once at start. */
export function startAdvancedControlsStore(): void {
  settings.menu.advancedControls = load();
  // Another window changed it: the setting is one for all windows.
  onStorageChange(ADVANCED_CONTROLS_KEY, () => (settings.menu.advancedControls = load()));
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
