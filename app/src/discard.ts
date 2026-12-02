// Asking before results are thrown away (PLANETS-30): opening another recording, starting a new project, closing the window and quitting. The question is
// DiscardDialog.vue; the backend holds the close of the window back while results are unsaved (src-tauri/src/leave.rs).

import { invoke } from "@tauri-apps/api/core";
import { computed } from "vue";
import { hasUnsavedResults, type LeaveKind } from "./logic/discard";
import { discard, session } from "./state";

/** Whether the window holds a stack or a sharpened image that no file has. */
export const unsavedResults = computed(() =>
  hasUnsavedResults({
    step: session.step,
    saved: session.saved,
    stackSaved: session.stackSaved,
    sharpened: session.processedImage !== null,
  }),
);

let answer: ((discarded: boolean) => void) | null = null;

/**
 * Whether the action may go on: at once when there is nothing to lose, else after the user chose in the dialog. A second question
 * while one is open is refused, so the dialog is never stacked.
 */
export function confirmDiscard(kind: LeaveKind): Promise<boolean> {
  if (!unsavedResults.value) return Promise.resolve(true);
  if (answer) return Promise.resolve(false);
  discard.pending = { kind, sharpened: session.processedImage !== null };
  return new Promise((resolve) => {
    answer = resolve;
  });
}

/** The user chose in the dialog: true discards the result and lets the action go on. */
export function answerDiscard(discarded: boolean): void {
  const resolve = answer;
  answer = null;
  discard.pending = null;
  resolve?.(discarded);
}

/**
 * Closes the window or quits the app after asking; the backend does the leaving (`leave_app`). A quit asks in every window that holds
 * a result: when the user keeps it here, the backend is told so that the quit is off.
 */
export async function leave(kind: "close" | "quit"): Promise<void> {
  if (await confirmDiscard(kind)) await invoke("leave_app", { leave: kind });
  else if (kind === "quit") await invoke("quit_cancelled").catch(() => undefined);
}
