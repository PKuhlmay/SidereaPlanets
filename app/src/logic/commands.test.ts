import { describe, expect, it } from "vitest";
// @ts-expect-error type error without @types/node package
import { readFileSync } from "node:fs";
import { stepLabel, viewSteps, type ViewStep } from "./workflow";
import { commandEnabled, menuUpdate, parseMenuId, type CommandState } from "./commands";

const idle: CommandState = {
  loaded: true,
  busy: false,
  stacked: true,
  hasImage: true,
  paused: false,
  stepOpenable: { open: true, alignpoints: true, align: true, limit: true, stack: true, wavelets: true, save: false },
  recent: [["C:/data/JUPITER.SER"], ["C:/data/a.tif", "C:/data/b.tif"]],
  frameBar: true,
  show: [
    { key: "showAlignpoints", title: "Show Alignpoints", checked: true, enabled: true },
    { key: "showRoi", title: "Show Region", checked: false, enabled: false },
  ],
};

describe("parseMenuId", () => {
  it("reads the ids the native menu sends", () => {
    expect(parseMenuId("selectRecording")).toEqual({ kind: "command", id: "selectRecording" });
    expect(parseMenuId("newProject")).toEqual({ kind: "command", id: "newProject" });
    expect(parseMenuId("newWindow")).toEqual({ kind: "command", id: "newWindow" });
    expect(parseMenuId("togglePause")).toEqual({ kind: "command", id: "togglePause" });
    // "About Siderea Planets" opens the About dialog of the window, not the default macOS about panel.
    expect(parseMenuId("about")).toEqual({ kind: "command", id: "about" });
    expect(parseMenuId("checkForUpdates")).toEqual({ kind: "command", id: "checkForUpdates" });
    expect(parseMenuId("step:wavelets")).toEqual({ kind: "step", step: "wavelets" });
    expect(parseMenuId("recent:2")).toEqual({ kind: "recent", index: 2 });
    // Clear Menu at the end of Open Recent, and Quit Siderea Planets, which asks about an unsaved result first.
    expect(parseMenuId("clearRecent")).toEqual({ kind: "command", id: "clearRecent" });
    expect(parseMenuId("quit")).toEqual({ kind: "command", id: "quit" });
    expect(parseMenuId("show:showAlignpoints")).toEqual({ kind: "show", key: "showAlignpoints" });
    expect(parseMenuId("prevFrame")).toEqual({ kind: "command", id: "prevFrame" });
    expect(parseMenuId("nextFrame")).toEqual({ kind: "command", id: "nextFrame" });
  });

  it("ignores everything else", () => {
    expect(parseMenuId("step:nowhere")).toBeNull();
    expect(parseMenuId("recent:x")).toBeNull();
    expect(parseMenuId("show:")).toBeNull();
    expect(parseMenuId("show:not a key")).toBeNull();
    expect(parseMenuId("hide")).toBeNull();
  });
});

describe("commandEnabled", () => {
  it("allows opening and saving only while nothing runs, and saving only with something to save", () => {
    expect(commandEnabled("selectRecording", idle)).toBe(true);
    expect(commandEnabled("selectRecording", { ...idle, busy: true })).toBe(false);
    expect(commandEnabled("openProject", { ...idle, busy: true })).toBe(false);
    expect(commandEnabled("saveProject", { ...idle, loaded: false })).toBe(false);
    expect(commandEnabled("saveProject", { ...idle, busy: true })).toBe(false);
    expect(commandEnabled("saveImage", idle)).toBe(true);
    expect(commandEnabled("saveImage", { ...idle, stacked: false })).toBe(false);
  });

  it("starts a new project only with a recording open and nothing running", () => {
    expect(commandEnabled("newProject", idle)).toBe(true);
    expect(commandEnabled("newProject", { ...idle, loaded: false })).toBe(false);
    expect(commandEnabled("newProject", { ...idle, busy: true })).toBe(false);
    expect(menuUpdate({ ...idle, loaded: false }).enabled["newProject"]).toBe(false);
    expect(menuUpdate(idle).enabled["newProject"]).toBe(true);
  });

  it("opens a new window at any time: with no recording and during a calculation", () => {
    expect(commandEnabled("newWindow", idle)).toBe(true);
    expect(commandEnabled("newWindow", { ...idle, loaded: false })).toBe(true);
    expect(commandEnabled("newWindow", { ...idle, busy: true })).toBe(true);
    expect(menuUpdate({ ...idle, busy: true }).enabled["newWindow"]).toBe(true);
  });

  it("allows Cancel and Pause only during a calculation", () => {
    expect(commandEnabled("cancel", idle)).toBe(false);
    expect(commandEnabled("cancel", { ...idle, busy: true })).toBe(true);
    expect(commandEnabled("togglePause", { ...idle, busy: true })).toBe(true);
  });

  it("allows Check for Updates only while nothing runs, so its answer does not replace the result of a calculation", () => {
    expect(commandEnabled("checkForUpdates", idle)).toBe(true);
    expect(commandEnabled("checkForUpdates", { ...idle, busy: true })).toBe(false);
    expect(menuUpdate({ ...idle, busy: true }).enabled["checkForUpdates"]).toBe(false);
  });

  it("pages through the frames only where the frame bar is shown, also during a calculation", () => {
    expect(commandEnabled("prevFrame", idle)).toBe(true);
    expect(commandEnabled("nextFrame", { ...idle, busy: true })).toBe(true);
    expect(commandEnabled("nextFrame", { ...idle, frameBar: false })).toBe(false);
    expect(menuUpdate({ ...idle, frameBar: false }).enabled["prevFrame"]).toBe(false);
  });

  it("needs an image for the zoom and always allows Settings and Help", () => {
    expect(commandEnabled("zoomIn", idle)).toBe(true);
    expect(commandEnabled("zoomFit", { ...idle, hasImage: false })).toBe(false);
    expect(commandEnabled("settings", { ...idle, busy: true })).toBe(true);
    expect(commandEnabled("help", { ...idle, busy: true })).toBe(true);
    expect(commandEnabled("about", { ...idle, busy: true })).toBe(true);
  });

  it("clears the recent recordings only when there are some, also during a calculation", () => {
    expect(commandEnabled("clearRecent", idle)).toBe(true);
    expect(commandEnabled("clearRecent", { ...idle, busy: true })).toBe(true);
    expect(commandEnabled("clearRecent", { ...idle, recent: [] })).toBe(false);
  });

  it("quits at any time", () => {
    expect(commandEnabled("quit", { ...idle, loaded: false })).toBe(true);
    expect(commandEnabled("quit", { ...idle, busy: true })).toBe(true);
  });
});

describe("menuUpdate", () => {
  it("lists every item with its state, like the step bar for the steps", () => {
    const update = menuUpdate(idle);
    expect(update.enabled["about"]).toBe(true);
    expect(update.enabled["step:align"]).toBe(true);
    expect(update.enabled["step:save"]).toBe(false);
    expect(update.enabled["saveImage"]).toBe(true);
    expect(menuUpdate({ ...idle, busy: true }).enabled["step:align"]).toBe(false);
  });

  it("names the recordings of Open Recent and locks them during a calculation", () => {
    expect(menuUpdate(idle).recent).toEqual(["JUPITER.SER — C:/data", "a.tif (+1) — C:/data"]);
    expect(menuUpdate(idle).enabled["recent:1"]).toBe(true);
    expect(menuUpdate({ ...idle, busy: true }).enabled["recent:1"]).toBe(false);
  });

  it("hands the entries of View > Show Image to the menu", () => {
    expect(menuUpdate(idle).show).toEqual([
      { id: "show:showAlignpoints", title: "Show Alignpoints", checked: true, enabled: true },
      { id: "show:showRoi", title: "Show Region", checked: false, enabled: false },
    ]);
  });

  it("tells whether Pause reads Resume", () => {
    expect(menuUpdate(idle).paused).toBe(false);
    expect(menuUpdate({ ...idle, busy: true, paused: true }).paused).toBe(true);
  });
});

// The native menu is built in Rust (src-tauri/src/menu.rs) with the ids of the steps; their names are the messages `steps.label.<id>` of
// the step bar, read from the same language files.
describe("Run > Go to Step in the native menu", () => {
  const source = (readFileSync as (file: URL, encoding: "utf8") => string)(new URL("../../src-tauri/src/menu.rs", import.meta.url), "utf8");
  const list = /const STEPS: \[&str; \d+\] = \[([^\]]*)\];/.exec(source)?.[1] ?? "";
  const steps = [...list.matchAll(/"([a-z]+)"/g)].map((m) => m[1]);

  it("lists the seven steps with the ids of the step bar", () => {
    expect(steps).toEqual(viewSteps.map((s) => s.id));
  });

  it("finds a name for each of them in the language files", () => {
    for (const id of steps) expect(stepLabel(id as ViewStep)).not.toBe(`steps.label.${id}`);
  });
});
