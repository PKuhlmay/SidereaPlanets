import { theme } from "./state";
import { onStorageChange } from "./storageSync";
import { isMac } from "./logic/platform";
import { resolveTheme, type Theme } from "./logic/settings";

const KEY = "sp-theme";

function saved(): string | null {
  try {
    return localStorage.getItem(KEY);
  } catch {
    // Storage can be blocked; the window then starts dark (on the Mac: as macOS shows) every time.
    return null;
  }
}

function remember(value: string | null) {
  try {
    if (value === null) localStorage.removeItem(KEY);
    else localStorage.setItem(KEY, value);
  } catch {
    // see above
  }
}

const systemDark = () => window.matchMedia("(prefers-color-scheme: dark)").matches;

/** Shows an appearance without remembering it (the dev preview uses this, see preview.ts). */
export function showTheme(next: Theme) {
  theme.current = next;
  document.documentElement.dataset.theme = next;
}

// Dark is the default (docs/design.md); the choice is remembered where the webview allows it.
export function applyTheme(next: Theme) {
  remember(next);
  showTheme(next);
}

/**
 * Red light on the Mac, where the window otherwise follows the appearance of macOS and has no choice: on shows red light and
 * remembers it, off follows macOS again.
 */
export function setRedLight(on: boolean) {
  remember(on ? "redlight" : null);
  showTheme(resolveTheme(on ? "redlight" : null, isMac, systemDark()));
}

export function restoreTheme() {
  const follow = () => showTheme(resolveTheme(saved(), isMac, systemDark()));
  follow();
  // The theme is one for all windows: another window switched it.
  onStorageChange(KEY, follow);
  // On the Mac the window follows the appearance of macOS, also while it runs.
  if (isMac) window.matchMedia("(prefers-color-scheme: dark)").addEventListener("change", follow);
}
