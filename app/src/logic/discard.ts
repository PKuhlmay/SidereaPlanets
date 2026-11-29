// Results that would be lost (PLANETS-30): opening another recording, closing the window and quitting ask first when the stack or
// the sharpened image has not been saved. This file decides whether there is something to lose and what the question says.

import { atLeast, type Step } from "./workflow";

/** What the user is about to do that throws the results away. */
export type LeaveKind = "open" | "close" | "quit";

/** The facts that decide whether results exist that are not saved. */
export interface ResultState {
  step: Step;
  /** Save image wrote the sharpened image since the last Do All. */
  saved: boolean;
  /** Save image wrote the stack of the current stack run. */
  stackSaved: boolean;
  /** Do All has produced a sharpened image. */
  sharpened: boolean;
}

/**
 * Whether the window holds a result that no file has: a stack that was not saved, or a sharpened image that was not saved.
 * A saved stack with nothing sharpened after it is safe; so is a saved sharpened image. Before the stack there is only work that
 * the project file can bring back, which is not a result.
 */
export function hasUnsavedResults(state: ResultState): boolean {
  if (!atLeast(state.step, "stacked") || state.saved) return false;
  return state.sharpened || !state.stackSaved;
}

/** The text of the confirmation: a title, the sentence under it and the name of the button that discards. */
export function discardText(kind: LeaveKind, sharpened: boolean): { title: string; body: string; confirm: string } {
  const what = sharpened ? "The sharpened image has" : "The stack has";
  const action = { open: "Opening another recording", close: "Closing the window", quit: "Quitting" }[kind];
  const confirm = { open: "Discard and Open", close: "Discard and Close", quit: "Discard and Quit" }[kind];
  return {
    title: "Discard the unsaved result?",
    body: `${what} not been saved. ${action} discards it. Use Save Image to keep it.`,
    confirm,
  };
}
