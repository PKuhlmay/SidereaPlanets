// Settings > Preview Area is remembered between runs, like the theme and the open Advanced sections.

import { watch } from "vue";
import { parseProcessingArea } from "./logic/settings";
import { settings } from "./state";
import { onStorageChange } from "./storageSync";

export const PREVIEW_AREA_KEY = "sp-preview-area";

/** Reads the remembered size, then remembers every change. Call once at start. */
export function startPreviewAreaStore(): void {
  try {
    settings.menu.processingArea = parseProcessingArea(localStorage.getItem(PREVIEW_AREA_KEY));
  } catch {
    // Storage can be blocked; the size then starts at 512 next time as well.
  }
  // Another window changed it: the size is one for all windows.
  onStorageChange(PREVIEW_AREA_KEY, () => {
    try {
      settings.menu.processingArea = parseProcessingArea(localStorage.getItem(PREVIEW_AREA_KEY));
    } catch {
      // see above
    }
  });
  watch(
    () => settings.menu.processingArea,
    (size) => {
      try {
        localStorage.setItem(PREVIEW_AREA_KEY, String(size));
      } catch {
        // see above
      }
    },
  );
}
