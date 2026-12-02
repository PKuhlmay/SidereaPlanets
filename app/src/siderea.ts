// Send to Siderea (PLANETS-36): the checkbox of the Save step and whether the iCloud folder of Siderea exists. The setting is remembered
// between runs like the others of the app and is one for all windows; the folder is asked from the backend (`siderea_available`).

import { invoke } from "@tauri-apps/api/core";
import { reactive, watch } from "vue";
import { SEND_KEY, parseSend } from "./logic/siderea";
import { isMac } from "./logic/platform";
import { onStorageChange } from "./storageSync";

function loadSend(): boolean {
  try {
    return parseSend(localStorage.getItem(SEND_KEY));
  } catch {
    return false;
  }
}

/** `send`: the checkbox. `available`: the folder exists, so the checkbox can be used. */
export const siderea = reactive({ send: loadSend(), available: false });

// Another window changed it.
onStorageChange(SEND_KEY, () => (siderea.send = loadSend()));

/** Asks whether the folder exists; the Mac is the only platform that has one. Called when the Save step opens, since Siderea Stack may have made it meanwhile. */
export async function refreshSidereaFolder(): Promise<void> {
  if (!isMac) return;
  try {
    siderea.available = await invoke<boolean>("siderea_available");
  } catch {
    // No backend (the design preview in a browser): there is no folder.
    siderea.available = false;
  }
}

/** Remembers every change of the checkbox and looks for the folder. Call once at start. */
export function startSidereaStore(): void {
  watch(
    () => siderea.send,
    (on) => {
      try {
        localStorage.setItem(SEND_KEY, on ? "on" : "off");
      } catch {
        // Storage can be blocked; the checkbox is then off again next time.
      }
    },
  );
  void refreshSidereaFolder();
}
