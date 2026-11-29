// The language across the windows and the Rust shell. The main window, the help window and the Settings window are separate web
// views; whichever one the user changes the language in tells the others (event `language-changed`). The main window tells the backend
// (`set_language`: the menu bar and the titles of the file dialogs follow, and the choice is kept for the next start, before the window
// is up).

import { invoke } from "@tauri-apps/api/core";
import { emit, listen } from "@tauri-apps/api/event";
import { watch } from "vue";
import { applyLanguage, isLanguage, language, setLanguage, type Language } from "./index";

/** The event a window sends when the user chose a language; the payload is the language code. */
export const LANGUAGE_EVENT = "language-changed";

const inTauri = (): boolean => "__TAURI_INTERNALS__" in window;

/** Starts a window listening to a language chosen in another window. Call once per window, inside Tauri. */
export async function listenForLanguage(): Promise<void> {
  if (!inTauri()) return;
  await listen<unknown>(LANGUAGE_EVENT, ({ payload }) => {
    if (isLanguage(payload)) applyLanguage(payload);
  });
}

const tellBackend = (next: Language): Promise<void> =>
  inTauri() ? invoke<void>("set_language", { language: next }).catch(() => undefined) : Promise.resolve();

/** The choice of the user in a window: shown here, remembered, and told to the other windows. */
export async function chooseLanguage(next: Language): Promise<void> {
  setLanguage(next);
  if (inTauri()) await emit(LANGUAGE_EVENT, next).catch(() => undefined);
}

/** The main window tells the backend the language it starts with (the system language on the first start). */
export function startBackendLanguage(): void {
  if (!inTauri()) return;
  void tellBackend(language.value);
  watch(language, (next) => void tellBackend(next));
}

/** Keeps the title of a window in the language: `title` is read in the current language whenever it changes. */
export function keepWindowTitle(title: () => string): void {
  const apply = () => {
    document.title = title();
    if (!inTauri()) return;
    void import("@tauri-apps/api/window").then(({ getCurrentWindow }) => getCurrentWindow().setTitle(title())).catch(() => undefined);
  };
  watch(language, apply, { immediate: true });
}
