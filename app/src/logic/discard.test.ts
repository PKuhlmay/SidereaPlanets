import { describe, expect, it } from "vitest";
import { discardText, hasUnsavedResults, type ResultState } from "./discard";

const stacked: ResultState = { step: "stacked", saved: false, stackSaved: false, sharpened: false };

describe("hasUnsavedResults", () => {
  it("has nothing to lose before there is a stack", () => {
    for (const step of ["empty", "loaded", "points", "aligned", "limited"] as const) {
      expect(hasUnsavedResults({ ...stacked, step })).toBe(false);
    }
  });

  it("asks for a stack that was not saved", () => {
    expect(hasUnsavedResults(stacked)).toBe(true);
  });

  it("asks for a sharpened image that was not saved, also after the stack was saved", () => {
    expect(hasUnsavedResults({ ...stacked, sharpened: true })).toBe(true);
    expect(hasUnsavedResults({ ...stacked, sharpened: true, stackSaved: true })).toBe(true);
  });

  it("does not ask once the stack is saved and nothing was sharpened after it", () => {
    expect(hasUnsavedResults({ ...stacked, stackSaved: true })).toBe(false);
  });

  it("does not ask once the sharpened image is saved", () => {
    expect(hasUnsavedResults({ ...stacked, sharpened: true, saved: true })).toBe(false);
  });
});

describe("discardText", () => {
  it("names the result and what is about to happen", () => {
    expect(discardText("open", false).body).toBe(
      "The stack has not been saved. Opening another recording discards it. Use Save Image to keep it.",
    );
    expect(discardText("close", true).body).toContain("The sharpened image has not been saved. Closing the window discards it.");
    expect(discardText("quit", true).body).toContain("Quitting discards it.");
    expect(discardText("newProject", false).body).toBe(
      "The stack has not been saved. Starting a new project discards it. Use Save Image to keep it.",
    );
    expect(discardText("newProject", true).body).toContain("The sharpened image has not been saved. Starting a new project discards it.");
  });

  it("names the button after the action", () => {
    expect(discardText("open", false).confirm).toBe("Discard and Open");
    expect(discardText("close", false).confirm).toBe("Discard and Close");
    expect(discardText("quit", false).confirm).toBe("Discard and Quit");
    expect(discardText("newProject", false).confirm).toBe("Discard and Start New");
  });
});
