import { describe, expect, it } from "vitest";
import { helpShortcut, keyCommand, newWindowShortcut, stepShortcut } from "./keys";

const key = (k: string, more: Partial<Parameters<typeof keyCommand>[0]> = {}) =>
  keyCommand({ key: k, code: "", altKey: false, ctrlKey: false, metaKey: false, shiftKey: false, inField: false, mac: false, ...more });
const mac = (k: string, more: Partial<Parameters<typeof keyCommand>[0]> = {}) => key(k, { mac: true, ...more });

describe("Space", () => {
  it("plays and pauses while no field and no button has the focus, on every platform", () => {
    expect(key(" ")).toEqual({ kind: "playpause" });
    expect(mac(" ")).toEqual({ kind: "playpause" });
  });

  it("leaves Space to a field, to a button that Space presses itself, and to any modifier", () => {
    expect(key(" ", { inField: true })).toBeNull();
    expect(key(" ", { onControl: true })).toBeNull();
    expect(key(" ", { shiftKey: true })).toBeNull();
    expect(key(" ", { altKey: true })).toBeNull();
    expect(key(" ", { ctrlKey: true })).toBeNull();
    expect(mac(" ", { metaKey: true })).toBeNull();
  });
});

describe("keyCommand on Windows and Linux", () => {
  it("pages through the frames with the left and right arrow keys", () => {
    expect(key("ArrowLeft")).toEqual({ kind: "frame", by: -1 });
    expect(key("ArrowRight")).toEqual({ kind: "frame", by: 1 });
  });

  it("leaves the arrow keys to a field that has the focus and ignores them with a modifier", () => {
    expect(key("ArrowLeft", { inField: true })).toBeNull();
    expect(key("ArrowRight", { shiftKey: true })).toBeNull();
    expect(key("ArrowRight", { ctrlKey: true })).toBeNull();
  });

  it("opens step 1 to 7 with Alt and the digit, also on the number pad and while a field has the focus", () => {
    expect(key("1", { altKey: true, code: "Digit1" })).toEqual({ kind: "step", step: "open" });
    expect(key("4", { altKey: true, code: "Digit4" })).toEqual({ kind: "step", step: "limit" });
    expect(key("7", { altKey: true, code: "Numpad7", inField: true })).toEqual({ kind: "step", step: "save" });
  });

  it("does nothing for other digits or without Alt", () => {
    expect(key("8", { altKey: true, code: "Digit8" })).toBeNull();
    expect(key("2", { code: "Digit2" })).toBeNull();
    expect(key("2", { altKey: true, ctrlKey: true, code: "Digit2" })).toBeNull();
  });

  it("uses Ctrl, not Cmd, for the shortcuts of the menu bar", () => {
    expect(key("o", { ctrlKey: true })).toEqual({ kind: "action", action: "selectRecording" });
    expect(key("s", { ctrlKey: true })).toEqual({ kind: "action", action: "saveImage" });
    expect(key("n", { ctrlKey: true })).toEqual({ kind: "action", action: "newProject" });
    expect(key("n", { metaKey: true })).toBeNull();
    expect(key("o", { metaKey: true })).toBeNull();
    expect(key("o")).toBeNull();
  });

  it("opens a new window with Ctrl+Shift+N and keeps Ctrl+N for the new project", () => {
    expect(key("N", { ctrlKey: true, shiftKey: true })).toEqual({ kind: "action", action: "newWindow" });
    expect(key("n", { ctrlKey: true, shiftKey: true })).toEqual({ kind: "action", action: "newWindow" });
    expect(key("n", { ctrlKey: true })).toEqual({ kind: "action", action: "newProject" });
    expect(key("N", { metaKey: true, shiftKey: true })).toBeNull();
    expect(key("N", { shiftKey: true })).toBeNull();
    expect(key("N", { ctrlKey: true, shiftKey: true, altKey: true })).toBeNull();
  });

  it("does not take Alt and Cmd for the steps", () => {
    expect(key("1", { altKey: true, metaKey: true, code: "Digit1" })).toBeNull();
  });
});

describe("Pause", () => {
  it("pauses and resumes with Ctrl+P on Windows and Linux and with Cmd+P on the Mac", () => {
    expect(key("p", { ctrlKey: true, code: "KeyP" })).toEqual({ kind: "action", action: "togglePause" });
    expect(mac("p", { metaKey: true, code: "KeyP" })).toEqual({ kind: "action", action: "togglePause" });
    expect(mac("P", { metaKey: true, code: "KeyP" })).toEqual({ kind: "action", action: "togglePause" });
  });

  it("needs the platform modifier and nothing else", () => {
    expect(key("p", { code: "KeyP" })).toBeNull();
    expect(key("p", { metaKey: true, code: "KeyP" })).toBeNull();
    expect(mac("p", { ctrlKey: true, code: "KeyP" })).toBeNull();
    expect(mac("p", { metaKey: true, shiftKey: true, code: "KeyP" })).toBeNull();
  });
});

describe("Previous and Next Frame with Option and Cmd on the Mac", () => {
  it("pages with Option, Cmd and the arrow keys, which are free on every keyboard layout (Cmd+[ is Option+Cmd+5 on a German keyboard)", () => {
    expect(mac("ArrowLeft", { altKey: true, metaKey: true, code: "ArrowLeft" })).toEqual({ kind: "frame", by: -1 });
    expect(mac("ArrowRight", { altKey: true, metaKey: true, code: "ArrowRight", inField: true })).toEqual({ kind: "frame", by: 1 });
  });

  it("does not take them without Cmd or Option, or on Windows and Linux", () => {
    expect(mac("ArrowLeft", { altKey: true, code: "ArrowLeft" })).toBeNull();
    expect(mac("ArrowLeft", { metaKey: true, code: "ArrowLeft" })).toBeNull();
    expect(key("ArrowLeft", { altKey: true, ctrlKey: true, code: "ArrowLeft" })).toBeNull();
  });
});

describe("keyCommand on the Mac", () => {
  it("opens step 1 to 7 with Option and Cmd and the digit, whatever character the layout gives Option and the digit", () => {
    expect(mac("¡", { altKey: true, metaKey: true, code: "Digit1" })).toEqual({ kind: "step", step: "open" });
    expect(mac("7", { altKey: true, metaKey: true, code: "Numpad7", inField: true })).toEqual({ kind: "step", step: "save" });
  });

  it("does not take Option alone, or Cmd alone, or Ctrl, for the steps", () => {
    expect(mac("1", { altKey: true, code: "Digit1" })).toBeNull();
    expect(mac("1", { altKey: true, ctrlKey: true, code: "Digit1" })).toBeNull();
    expect(mac("8", { altKey: true, metaKey: true, code: "Digit8" })).toBeNull();
  });

  it("pages through the frames with the arrow keys and with Cmd and the bracket keys, found by position on the keyboard", () => {
    expect(mac("ArrowLeft")).toEqual({ kind: "frame", by: -1 });
    expect(mac("[", { metaKey: true, code: "BracketLeft" })).toEqual({ kind: "frame", by: -1 });
    // A German keyboard has no bracket on this key; the position still counts.
    expect(mac("ü", { metaKey: true, code: "BracketLeft" })).toEqual({ kind: "frame", by: -1 });
    expect(mac("]", { metaKey: true, code: "BracketRight", inField: true })).toEqual({ kind: "frame", by: 1 });
    expect(mac("[", { ctrlKey: true, code: "BracketLeft" })).toBeNull();
  });

  it("takes Cmd for the shortcuts of the menu bar and ignores Ctrl", () => {
    expect(mac("o", { metaKey: true })).toEqual({ kind: "action", action: "selectRecording" });
    expect(mac("O", { metaKey: true })).toEqual({ kind: "action", action: "selectRecording" });
    expect(mac("s", { metaKey: true })).toEqual({ kind: "action", action: "saveImage" });
    expect(mac("n", { metaKey: true })).toEqual({ kind: "action", action: "newProject" });
    expect(mac("n", { ctrlKey: true })).toBeNull();
    expect(mac("N", { metaKey: true, shiftKey: true })).toEqual({ kind: "action", action: "newWindow" });
    expect(mac("N", { ctrlKey: true, shiftKey: true })).toBeNull();
    expect(mac(",", { metaKey: true })).toEqual({ kind: "action", action: "settings" });
    expect(mac(".", { metaKey: true })).toEqual({ kind: "action", action: "cancel" });
    expect(mac("o", { ctrlKey: true })).toBeNull();
    expect(mac("o", { metaKey: true, shiftKey: true })).toBeNull();
    expect(mac("o", { metaKey: true, altKey: true })).toBeNull();
  });

  it("zooms with Cmd and plus, minus, 0 and 1", () => {
    expect(mac("=", { metaKey: true })).toEqual({ kind: "action", action: "zoomIn" });
    expect(mac("+", { metaKey: true, shiftKey: true })).toEqual({ kind: "action", action: "zoomIn" });
    expect(mac("-", { metaKey: true })).toEqual({ kind: "action", action: "zoomOut" });
    expect(mac("0", { metaKey: true })).toEqual({ kind: "action", action: "zoomFit" });
    expect(mac("1", { metaKey: true })).toEqual({ kind: "action", action: "zoomActual" });
  });
});

describe("Help shortcut (works on a US and a German keyboard)", () => {
  it("opens Help with Shift+Cmd+H on the Mac, found by the letter whatever the layout", () => {
    expect(mac("H", { metaKey: true, shiftKey: true, code: "KeyH" })).toEqual({ kind: "action", action: "help" });
    expect(mac("h", { metaKey: true, shiftKey: true, code: "KeyH" })).toEqual({ kind: "action", action: "help" });
    // Cmd+H alone hides the app, Cmd+Shift+/ is no shortcut any more (it is Shift+Cmd+ß on a German keyboard).
    expect(mac("h", { metaKey: true, code: "KeyH" })).toBeNull();
    expect(mac("?", { metaKey: true, shiftKey: true, code: "Slash" })).toBeNull();
    expect(mac("H", { ctrlKey: true, shiftKey: true, code: "KeyH" })).toBeNull();
  });

  it("opens Help with F1 on Windows and Linux, also while a field has the focus", () => {
    expect(key("F1", { code: "F1" })).toEqual({ kind: "action", action: "help" });
    expect(key("F1", { code: "F1", inField: true })).toEqual({ kind: "action", action: "help" });
    expect(key("F1", { code: "F1", ctrlKey: true })).toBeNull();
  });

  it("does not take F1 on the Mac", () => {
    expect(mac("F1", { code: "F1" })).toBeNull();
  });

  it("names the shortcut for the tooltip, per platform", () => {
    expect(helpShortcut(true)).toBe("⇧⌘H");
    expect(helpShortcut(false)).toBe("F1");
    expect(newWindowShortcut(true)).toBe("⇧⌘N");
    expect(newWindowShortcut(false)).toBe("Ctrl+Shift+N");
  });
});

describe("Zoom In on a German keyboard", () => {
  it("zooms with Cmd and the plus key, which needs no Shift there", () => {
    expect(mac("+", { metaKey: true, code: "BracketRight" })).toEqual({ kind: "action", action: "zoomIn" });
    expect(key("+", { ctrlKey: true, code: "BracketRight" })).toEqual({ kind: "action", action: "zoomIn" });
  });

  it("still pages with the other bracket key, which is the key left of the plus key there", () => {
    expect(mac("ü", { metaKey: true, code: "BracketLeft" })).toEqual({ kind: "frame", by: -1 });
  });
});

describe("stepShortcut", () => {
  it("names the shortcut of a step for its tooltip, per platform", () => {
    expect(stepShortcut("align", false)).toBe("Alt+3");
    expect(stepShortcut("align", true)).toBe("⌥⌘3");
  });
});

describe("keys that reload the web view (PLANETS-26)", () => {
  it("blocks F5, Ctrl+R and Ctrl+Shift+R in a release build on Windows and Linux", () => {
    expect(key("F5", { release: true, code: "F5" })).toEqual({ kind: "block" });
    expect(key("r", { release: true, ctrlKey: true, code: "KeyR" })).toEqual({ kind: "block" });
    expect(key("R", { release: true, ctrlKey: true, shiftKey: true, code: "KeyR" })).toEqual({ kind: "block" });
  });

  it("blocks Cmd+R and Cmd+Shift+R in a release build on the Mac, not Ctrl+R", () => {
    expect(mac("r", { release: true, metaKey: true, code: "KeyR" })).toEqual({ kind: "block" });
    expect(mac("R", { release: true, metaKey: true, shiftKey: true, code: "KeyR" })).toEqual({ kind: "block" });
    expect(mac("r", { release: true, ctrlKey: true, code: "KeyR" })).toBeNull();
  });

  it("blocks them also while a field has the focus", () => {
    expect(key("r", { release: true, ctrlKey: true, inField: true, code: "KeyR" })).toEqual({ kind: "block" });
  });

  it("keeps every one of them in a dev build, which reloads on Vite changes and by hand", () => {
    expect(key("F5", { code: "F5" })).toBeNull();
    expect(key("r", { ctrlKey: true, code: "KeyR" })).toBeNull();
    expect(mac("r", { metaKey: true, code: "KeyR" })).toBeNull();
  });

  it("leaves other keys alone, also with the same modifiers", () => {
    expect(key("t", { release: true, ctrlKey: true, code: "KeyT" })).toBeNull();
    expect(key("F6", { release: true, code: "F6" })).toBeNull();
    expect(key("r", { release: true, code: "KeyR" })).toBeNull();
    expect(key("r", { release: true, ctrlKey: true, altKey: true, code: "KeyR" })).toBeNull();
    expect(mac("F5", { release: true, code: "F5" })).toBeNull();
  });

  it("does not change what the existing shortcuts do in a release build", () => {
    expect(key("o", { release: true, ctrlKey: true })).toEqual({ kind: "action", action: "selectRecording" });
    expect(key("ArrowLeft", { release: true })).toEqual({ kind: "frame", by: -1 });
  });
});
