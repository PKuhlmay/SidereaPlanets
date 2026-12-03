// The window and the backend together: the handlers of the step buttons run against a fake backend that answers
// with the shapes of app/src-tauri/src/*_commands.rs and checks what it is sent. The pure logic is tested in
// logic/*.test.ts; this file is about the seams between the steps (which frame the points belong to, the state
// after Cancel or an error, what a new stack makes obsolete).

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { nextTick } from "vue";

type Args = Record<string, unknown> | undefined;

const backend = vi.hoisted(() => ({
  calls: [] as { command: string; args: Args }[],
  handlers: {} as Record<string, (args: Args) => unknown>,
  listeners: {} as Record<string, (event: { payload: unknown }) => void>,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (command: string, args?: Args) => {
    backend.calls.push({ command, args });
    const handler = backend.handlers[command];
    if (!handler) throw new Error(`unexpected command ${command}`);
    return handler(args);
  },
}));
vi.mock("@tauri-apps/api/event", () => ({
  listen: async (name: string, callback: (event: { payload: unknown }) => void) => {
    backend.listeners[name] = callback;
    return () => {
      delete backend.listeners[name];
    };
  },
}));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(), save: vi.fn() }));
// Files dropped onto the window arrive as a drag and drop event of the webview.
const dropped = vi.hoisted(() => ({ handler: null as ((event: { payload: { type: string; paths?: string[] } }) => void) | null }));
vi.mock("@tauri-apps/api/webview", () => ({
  getCurrentWebview: () => ({
    onDragDropEvent: async (handler: (event: { payload: { type: string; paths?: string[] } }) => void) => {
      dropped.handler = handler;
      return () => undefined;
    },
  }),
}));

// The shortcuts depend on the platform; a test says which one it is (Node would answer with the one of the computer it runs on).
const platform = vi.hoisted(() => ({ mac: false }));
vi.mock("./logic/platform", async (importActual) => ({
  ...(await importActual<typeof import("./logic/platform")>()),
  get isMac() {
    return platform.mac;
  },
}));

// The tests run in node: the few browser objects the code touches are replaced.
class FakeImageData {
  constructor(
    readonly data: Uint8ClampedArray,
    readonly width: number,
    readonly height: number,
  ) {}
}
vi.stubGlobal("ImageData", FakeImageData);
vi.stubGlobal("window", { setInterval, clearInterval, setTimeout, clearTimeout });

import { goToBestFrame, refreshPointRegion } from "./align";
import { runAction } from "./actions";
import { autoAlign, refreshMaskOverlay, toggleFunction } from "./colour";
import { cancelCrop, finishCrop, removeCrop, resetCrop, setBefore, setCropDraft, startCrop } from "./cropTool";
import { cropImageSize } from "./cropTool";
import { editOrientation, orientImage, resultSize } from "./geometryView";
import { rect } from "./logic/crop";
import { defaultGeometry, flipHorizontally, rotate } from "./logic/geometry";
import { cancelJob, togglePause } from "./jobs";
import { process } from "./wavelet";
import { openDroppedFiles, openPaths } from "./openFromOutside";
import { openRecording, startSession } from "./recording";
import { runMenuAction } from "./nativeBridge";
import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { session, settings, status, type RecordingInfo } from "./state";
import { advancedOpen, nextOpen, states, toggleAdvanced } from "./steps";
import { handleShortcut } from "./shortcuts";

const W = 4;
const H = 3;
const info: RecordingInfo = {
  format: "AVI",
  codec: "DIB",
  width: W,
  height: H,
  bitDepth: 8,
  frameCount: 4,
  color: "Rgb",
  fps: null,
  observer: null,
  instrument: null,
  telescope: null,
  hasTimestamps: false,
  startTime: null,
  startTimeFromFileDate: false,
  duration: null,
  parts: [],
};

/** Width, height (u32 LE), then RGBA: what read_frame, stacked_image and wavelet_do_all return. */
function imageBuffer(): ArrayBuffer {
  const buffer = new ArrayBuffer(8 + W * H * 4);
  const view = new DataView(buffer);
  view.setUint32(0, W, true);
  view.setUint32(4, H, true);
  new Uint8Array(buffer, 8).fill(200);
  return buffer;
}

const calls = (command: string) => backend.calls.filter((c) => c.command === command);

/** A request that stays open until the test settles it, as a long calculation does. */
function pending() {
  let resolve: (value: unknown) => void = () => undefined;
  let reject: (reason: unknown) => void = () => undefined;
  const promise = new Promise((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

// What the fake backend remembers, like AlignState in align_commands.rs.
let referenceFrame = -1;

function installBackend() {
  backend.handlers = {
    open_recording: () => info,
    read_frame: () => imageBuffer(),
    set_alignpoints: (args) => {
      referenceFrame = (args as { frame: number }).frame;
      return { points: [{ x: 10, y: 8 }, { x: 20, y: 16 }], total: 3, threshold: 1 };
    },
    // The fake keeps the points the first Set Alignpoints returned, like the candidates of the backend, and filters them like it.
    set_alignpoint_region: (args) => {
      const region = (args as { region: { x: number; y: number; width: number; height: number } | null }).region;
      const inside = (p: { x: number; y: number }) => !region || (p.x >= region.x && p.y >= region.y && p.x < region.x + region.width && p.y < region.y + region.height);
      return { points: [{ x: 10, y: 8 }, { x: 20, y: 16 }].filter(inside), total: 3, threshold: 1 };
    },
    align: (args) => {
      const { estimateRotation } = (args as { settings: { estimateRotation: boolean } }).settings;
      return {
        // With Estimate rotation the frames come back with their angles: -0.5, 0, 0.5 and null where it could not be told.
        frames: [0, 1, 2, 3].map((index) => ({
          index,
          quality: 10 + index,
          shiftX: 0,
          shiftY: 0,
          difference: index,
          rotation: estimateRotation && index < 3 ? (index - 1) / 2 : null,
        })),
        ranking: [3, 2, 1, 0],
      };
    },
    limit: () => ({ frames: [3, 2, 1], pointShifts: [[0.5, -0.5], null] }),
    stack: (args) => {
      const { settings: request } = args as { settings: { referenceFrame: number; frames: number[] } };
      // The backend registers against the frame the points were found on; anything else gives a distorted stack.
      if (request.referenceFrame !== referenceFrame) {
        throw new Error(`stack: reference frame ${request.referenceFrame}, the points belong to frame ${referenceFrame}`);
      }
      return { width: W, height: H, channels: 3, frames: request.frames.length, elapsedMs: 1 };
    },
    stacked_image: () => imageBuffer(),
    wavelet_do_all: () => imageBuffer(),
    cancel_processing: () => undefined,
    cancel_stacking: () => undefined,
    save_image_as: () => ({ path: "C:/out/JUPITER.tif", sent: null }),
    cancel_wavelet: () => undefined,
    pause_wavelet: () => undefined,
  };
}

beforeEach(() => {
  backend.calls = [];
  backend.listeners = {};
  referenceFrame = -1;
  installBackend();
  startSession(info, "JUPITER.AVI");
  status.busy = null;
  status.result = "";
});

describe("Select", () => {
  it("opens the recording and shows its first frame", async () => {
    await openRecording(["C:\\data\\JUPITER.AVI"]);
    expect(calls("open_recording")[0]?.args).toEqual({ paths: ["C:\\data\\JUPITER.AVI"] });
    expect(session.step).toBe("loaded");
    expect(session.frames).toHaveLength(4);
    expect(session.frameImage).toMatchObject({ width: W, height: H });
    expect(status.result).toBe("Loaded 4 frames");
  });

  it("reports a file that cannot be opened", async () => {
    backend.handlers.open_recording = () => {
      throw new Error("not a recording");
    };
    await openRecording(["C:\\data\\x.txt"]);
    expect(status.result).toBe("Open failed: not a recording");
    expect(session.step).toBe("loaded");
  });
});

describe("Dropping files onto the window", () => {
  it("opens them like Select Recording…, but not during a calculation", async () => {
    openDroppedFiles();
    await vi.waitFor(() => expect(dropped.handler).not.toBeNull());
    dropped.handler?.({ payload: { type: "over" } });
    expect(calls("open_recording")).toHaveLength(0);

    status.busy = { name: "Align", paused: false, cancelled: false };
    dropped.handler?.({ payload: { type: "drop", paths: ["C:/data/SATURN.SER"] } });
    expect(calls("open_recording")).toHaveLength(0);

    status.busy = null;
    dropped.handler?.({ payload: { type: "drop", paths: ["C:/data/a.tif", "C:/data/b.tif"] } });
    await vi.waitFor(() => expect(calls("open_recording")[0]?.args).toEqual({ paths: ["C:/data/a.tif", "C:/data/b.tif"] }));
  });
});

describe("Files from Finder and the project file (PLANETS-3)", () => {
  const project = {
    path: "/Users/a/JUPITER.sidereaplanets",
    project: { formatVersion: 1, recording: ["/Users/a/JUPITER.SER"], sections: {} },
    missingFiles: [],
  };

  it("opens a project file like Open Project…: its recording, then its settings", async () => {
    backend.handlers.project_load = () => project;
    await openPaths(["/Users/a/JUPITER.sidereaplanets"]);
    expect(calls("project_load")[0]?.args).toEqual({ path: "/Users/a/JUPITER.sidereaplanets" });
    expect(calls("open_recording")[0]?.args).toEqual({ paths: ["/Users/a/JUPITER.SER"] });
    expect(status.result).toBe("Opened JUPITER.sidereaplanets");
  });

  it("opens anything else as a recording, and nothing during a calculation", async () => {
    await openPaths(["/Users/a/SATURN.SER"]);
    expect(calls("open_recording")[0]?.args).toEqual({ paths: ["/Users/a/SATURN.SER"] });
    status.busy = { name: "Align", paused: false, cancelled: false };
    await openPaths(["/Users/a/MARS.SER"]);
    expect(calls("open_recording")).toHaveLength(1);
    expect(status.result).toBe("Open: wait until the calculation has finished");
  });

  it("says so when the project file cannot be read", async () => {
    backend.handlers.project_load = () => {
      throw new Error("not a project");
    };
    await openPaths(["/Users/a/broken.sidereaplanets"]);
    expect(status.result).toBe("Open Project failed: not a project");
  });
});

describe("The native menu bar of the Mac (PLANETS-3)", () => {
  it("opens a recording of Open Recent, and a step of Go to Step like the step bar", async () => {
    await openRecording(["/Users/a/JUPITER.SER"]);
    expect(calls("open_recording")).toHaveLength(1);
    await runMenuAction("recent:0");
    expect(calls("open_recording")).toHaveLength(2);
    await runMenuAction("recent:99");
    expect(calls("open_recording")).toHaveLength(2);

    session.view = "alignpoints";
    await runMenuAction("step:open");
    expect(session.view).toBe("open");
    await runMenuAction("step:align");
    expect(session.view).toBe("open");
  });

  it("runs the commands of the File and Run menus, and none that is dimmed", async () => {
    vi.mocked(openDialog).mockResolvedValueOnce(["/Users/a/MARS.SER"]);
    await runMenuAction("selectRecording");
    expect(calls("open_recording")[0]?.args).toEqual({ paths: ["/Users/a/MARS.SER"] });

    // No stack yet: Save Image is dimmed and does nothing.
    await runMenuAction("saveImage");
    expect(calls("save_image_as")).toHaveLength(0);

    status.busy = { name: "Align", paused: false, cancelled: false };
    await runMenuAction("togglePause");
    expect(status.busy?.paused).toBe(true);
    await runMenuAction("selectRecording");
    expect(openDialog).toHaveBeenCalledTimes(1);
    await runMenuAction("cancel");
    expect(status.busy?.cancelled).toBe(true);
  });
});

describe("Go to Best Frame", () => {
  it("does nothing before Align", async () => {
    await runAction("setAlignpoints");
    session.view = "align";
    goToBestFrame();
    expect(session.view).toBe("align");
    expect(session.bestFrameHint).toBeNull();
  });

  it("shows the best frame, opens Alignpoints, keeps every result and remembers the frame for the note", async () => {
    await runAction("setAlignpoints");
    await runAction("align");
    await runAction("limit");
    goToBestFrame();
    // The fake backend rates frame 4 (index 3) best.
    expect(session.frame).toBe(3);
    expect(session.view).toBe("alignpoints");
    expect(session.bestFrameHint).toBe(3);
    expect(session.step).toBe("limited");
    expect(session.frames.map((f) => f.checked)).toEqual([false, true, true, true]);
  });

  it("forgets the frame when Set Alignpoints runs again or another recording opens", async () => {
    await runAction("setAlignpoints");
    await runAction("align");
    goToBestFrame();
    await runAction("setAlignpoints");
    expect(session.bestFrameHint).toBeNull();

    await runAction("align");
    goToBestFrame();
    startSession(info, "SATURN.AVI");
    expect(session.bestFrameHint).toBeNull();
  });
});

describe("Keyboard shortcuts", () => {
  const press = (key: string, code = "", more: Partial<Pick<KeyboardEvent, "altKey" | "ctrlKey" | "metaKey" | "shiftKey">> = {}) => {
    const event = { key, code, altKey: false, ctrlKey: false, metaKey: false, shiftKey: false, target: null, preventDefault: vi.fn(), ...more };
    const handled = handleShortcut(event as unknown as KeyboardEvent);
    return { handled, prevented: event.preventDefault.mock.calls.length > 0 };
  };

  beforeEach(() => {
    platform.mac = false;
  });

  it("opens a step with Alt and its number like a click on the step bar, but not a locked one", () => {
    session.view = "alignpoints";
    expect(press("1", "Digit1", { altKey: true })).toEqual({ handled: true, prevented: true });
    expect(session.view).toBe("open");
    // Align needs alignpoints first: the pill is locked and the shortcut does nothing, but is still taken.
    expect(press("3", "Digit3", { altKey: true }).prevented).toBe(true);
    expect(session.view).toBe("open");
  });

  it("opens a step with Option and Cmd on the Mac, and not with Option alone", () => {
    platform.mac = true;
    session.view = "alignpoints";
    expect(press("1", "Digit1", { altKey: true }).handled).toBe(false);
    expect(session.view).toBe("alignpoints");
    expect(press("¡", "Digit1", { altKey: true, metaKey: true })).toEqual({ handled: true, prevented: true });
    expect(session.view).toBe("open");
  });

  it("selects a recording with Ctrl+O on Windows and Cmd+O on the Mac, not the other way round", async () => {
    vi.mocked(openDialog).mockResolvedValue(["/Users/a/MARS.SER"]);
    expect(press("o", "KeyO", { metaKey: true }).handled).toBe(false);
    expect(press("o", "KeyO", { ctrlKey: true })).toEqual({ handled: true, prevented: true });
    await vi.waitFor(() => expect(calls("open_recording")).toHaveLength(1));

    platform.mac = true;
    expect(press("o", "KeyO", { ctrlKey: true }).handled).toBe(false);
    expect(press("o", "KeyO", { metaKey: true }).handled).toBe(true);
    await vi.waitFor(() => expect(calls("open_recording")).toHaveLength(2));
  });

  it("opens nothing during a calculation", () => {
    session.view = "alignpoints";
    status.busy = { name: "Align", paused: false, cancelled: false };
    press("1", "Digit1", { altKey: true });
    expect(session.view).toBe("alignpoints");
  });

  it("pages through the frames with the arrow keys while the frame bar is there, and stops at the ends", async () => {
    session.view = "alignpoints";
    session.frame = 0;
    expect(press("ArrowLeft").handled).toBe(true);
    expect(session.frame).toBe(0);
    press("ArrowRight");
    expect(session.frame).toBe(1);
    session.view = "stack";
    expect(press("ArrowRight").handled).toBe(false);
    expect(session.frame).toBe(1);
  });

  it("pages through the frames with Cmd and the bracket keys on the Mac", () => {
    platform.mac = true;
    session.view = "alignpoints";
    session.frame = 1;
    expect(press("[", "BracketLeft", { metaKey: true }).handled).toBe(true);
    expect(session.frame).toBe(0);
  });
});

describe("Set Alignpoints, Align, Limit, Stack", () => {
  it("runs the whole Align and Stack chain and moves through the steps", async () => {
    session.frame = 2;
    await runAction("setAlignpoints");
    expect(session.step).toBe("points");
    expect(session.alignpoints).toHaveLength(2);
    expect(session.alignpointTotal).toBe(3);
    expect(status.result).toBe("2 alignpoints set");

    await runAction("align");
    expect(session.step).toBe("aligned");
    // Quality is shown in percent of the best frame.
    expect(session.frames.map((f) => Math.round(f.quality ?? -1))).toEqual([77, 85, 92, 100]);

    await runAction("limit");
    expect(session.step).toBe("limited");
    expect(session.view).toBe("stack");
    expect(session.frames.map((f) => f.checked)).toEqual([false, true, true, true]);
    expect(session.alignpoints[0]).toMatchObject({ shiftX: 0.5, shiftY: -0.5 });
    expect(session.alignpoints[1]?.shiftX).toBeUndefined();
    expect(status.action).toBe("Keeping 3 of 4 frames");
    // The weakest kept frame is the second one (quality 11 of 13 at best).
    expect(status.result).toBe("3 frames will be stacked · weakest kept: 85%");

    await runAction("stack");
    expect(status.action).toBe("Stacked 3 frames · 4×3");
    expect(status.result).toBe("Value range 0–255");
    expect(session.step).toBe("stacked");
    expect(session.stackSize).toBe(3);
    expect(session.stackImage).toMatchObject({ width: W, height: H });
    expect(calls("stack")[0]?.args).toMatchObject({ settings: { referenceFrame: 2, frames: [1, 2, 3] } });
    // Every finished run opened the next open step; after Stack that is Wavelets.
    expect(session.view).toBe("wavelets");
  });

  it("sends the start time of the field with Stack when De-rotate images is on", async () => {
    await runAction("setAlignpoints");
    await runAction("align");
    await runAction("limit");
    Object.assign(settings.stack, { derotate: true, startTime: 1_700_000_000 });
    await runAction("stack");
    expect(calls("stack")[0]?.args).toMatchObject({
      settings: { derotation: { startTimeUtc: 1_700_000_000, useFileTimestamps: true } },
    });
    Object.assign(settings.stack, { derotate: false, startTime: null });
  });

  it("says where to enter the start time when Stack misses it", async () => {
    await runAction("setAlignpoints");
    await runAction("align");
    await runAction("limit");
    Object.assign(settings.stack, { derotate: true, startTime: null });
    backend.handlers.stack = () => {
      throw new Error("De-rotation needs the start time of the recording");
    };
    await runAction("stack");
    Object.assign(settings.stack, { derotate: false });
    expect(status.result).toBe(
      "Stack failed: De-rotation needs the start time of the recording. Enter it under De-rotate images, in the field Start time.",
    );
    expect(session.step).toBe("limited");
  });

  it("registers the stack against the frame the points were set on, not against frame 1", async () => {
    session.frame = 3;
    await runAction("setAlignpoints");
    expect(session.referenceFrame).toBe(3);
    // Setting the points again on another frame moves the reference with them.
    session.frame = 1;
    await runAction("setAlignpoints");
    expect(session.referenceFrame).toBe(1);
  });

  it("shows the progress events of Align in the status bar", async () => {
    await runAction("setAlignpoints");
    const seen: { progress: number; action: string }[] = [];
    backend.handlers.align = () => {
      backend.listeners["align-progress"]?.({ payload: { done: 2, total: 4, elapsedMs: 5 } });
      seen.push({ progress: status.progress, action: status.action });
      return { frames: [], ranking: [] };
    };
    await runAction("align");
    expect(seen).toEqual([{ progress: 0.5, action: "Aligning frame: 2" }]);
    expect(backend.listeners["align-progress"]).toBeUndefined();
  });

  it("shows an empty progress bar again once a job is over, finished or cancelled", async () => {
    status.progress = 0.7;
    await runAction("setAlignpoints");
    expect(status.busy).toBeNull();
    expect(status.progress).toBe(0);

    const running = pending();
    backend.handlers.align = () => {
      backend.listeners["align-progress"]?.({ payload: { done: 2, total: 4, elapsedMs: 5 } });
      return running.promise;
    };
    const job = runAction("align");
    await vi.waitFor(() => expect(status.progress).toBe(0.5));
    const cancelling = cancelJob();
    running.reject("cancelled");
    await Promise.all([job, cancelling]);
    expect(status.result).toBe("Canceled");
    expect(status.progress).toBe(0);
  });

  it("stays at the step before when Align fails, and says why", async () => {
    await runAction("setAlignpoints");
    backend.handlers.align = () => {
      throw new Error("set alignpoints first");
    };
    await runAction("align");
    expect(status.result).toBe("Align failed: set alignpoints first");
    expect(session.step).toBe("points");
    expect(status.busy).toBeNull();
    expect(backend.listeners["align-progress"]).toBeUndefined();
  });

  it("Cancel stops Align, keeps the step and tells the backend", async () => {
    await runAction("setAlignpoints");
    const running = pending();
    backend.handlers.align = () => running.promise;
    const job = runAction("align");
    await vi.waitFor(() => expect(calls("align")).toHaveLength(1));
    expect(status.busy?.name).toBe("Align");

    const cancelling = cancelJob();
    running.reject("cancelled");
    await Promise.all([job, cancelling]);

    expect(calls("cancel_processing")).toHaveLength(1);
    expect(status.result).toBe("Canceled");
    expect(session.step).toBe("points");
    expect(status.busy).toBeNull();
  });

  it("Cancel stops Stack through the stacking flag, not the align flag", async () => {
    await runAction("setAlignpoints");
    await runAction("align");
    await runAction("limit");
    const running = pending();
    backend.handlers.stack = () => running.promise;
    const job = runAction("stack");
    await vi.waitFor(() => expect(calls("stack")).toHaveLength(1));

    const cancelling = cancelJob();
    running.reject("cancelled");
    await Promise.all([job, cancelling]);

    expect(calls("cancel_stacking")).toHaveLength(1);
    expect(calls("cancel_processing")).toHaveLength(0);
    expect(status.result).toBe("Canceled");
    expect(session.step).toBe("limited");
    expect(session.stackImage).toBeNull();
  });

  it("limiting again after Stack drops the stack and the sharpened image", async () => {
    await runAction("setAlignpoints");
    await runAction("align");
    await runAction("limit");
    await runAction("stack");
    await runAction("doAll");
    expect(session.processedImage).toMatchObject({ width: W, height: H });

    await runAction("limit");
    expect(session.step).toBe("limited");
    expect(session.stackImage).toBeNull();
    expect(session.processedImage).toBeNull();
    expect(session.stackSize).toBeNull();
  });
});

/** Runs the chain up to a sharpened image, with a colour adjustment shown on top of it. */
async function buildEverything() {
  await runAction("setAlignpoints");
  await runAction("align");
  await runAction("limit");
  await runAction("stack");
  await runAction("doAll");
  // A finished Do All opens the Save step.
  expect(session.view).toBe("save");
  session.view = "wavelets";
  session.adjustedImage = new FakeImageData(new Uint8ClampedArray(W * H * 4), W, H) as unknown as ImageData;
  expect(session.step).toBe("stacked");
}

describe("Scan Frames and Estimate rotation", () => {
  const scan = { x: 5, y: 4, width: 10, height: 8 };

  beforeEach(() => {
    settings.align.keepInsideScanFrame = false;
    settings.align.estimateRotation = false;
  });
  afterEach(() => {
    settings.align.keepInsideScanFrame = false;
    settings.align.estimateRotation = false;
  });

  it("draws the scan frame with the next drag and drops it when pressed again, without touching the region of interest", async () => {
    await runAction("setAlignpoints");
    session.roi = { x: 1, y: 1, width: 20, height: 20 };
    await runAction("scanFrames");
    expect(session.scanFrameDrawing).toBe(true);
    expect(session.roiDrawing).toBe(false);
    session.scanFrame = scan;
    session.scanFrameDrawing = false;
    await runAction("scanFrames");
    expect(session.scanFrame).toBeNull();
    expect(session.scanFrameDrawing).toBe(false);
    expect(session.roi).toEqual({ x: 1, y: 1, width: 20, height: 20 });
    // Pressed again while the drag is still to come, it cancels the drawing.
    await runAction("scanFrames");
    await runAction("scanFrames");
    expect(session.scanFrameDrawing).toBe(false);
  });

  it("starting Draw Region ends the drawing of the scan frame", async () => {
    await runAction("scanFrames");
    await runAction("regionOfInterest");
    expect([session.scanFrameDrawing, session.roiDrawing]).toEqual([false, true]);
  });

  it("keeps only the points inside the scan frame while Keep points inside the scan frame is on", async () => {
    await runAction("setAlignpoints");
    expect(session.alignpoints).toHaveLength(2);
    session.scanFrame = scan;
    // The option is off: the scan frame alone changes no point.
    await refreshPointRegion();
    expect(calls("set_alignpoint_region").slice(-1)[0]?.args).toEqual({ region: null });
    expect(session.alignpoints).toHaveLength(2);

    settings.align.keepInsideScanFrame = true;
    await refreshPointRegion();
    expect(calls("set_alignpoint_region").slice(-1)[0]?.args).toEqual({ region: scan });
    expect(session.alignpoints.map((p) => [p.x, p.y])).toEqual([[10, 8]]);
    expect(session.alignpointTotal).toBe(3);

    // The scan frame goes: all points are back.
    await runAction("scanFrames");
    expect(session.alignpoints).toHaveLength(2);
  });

  it("tells Set Alignpoints about the scan frame, and says when no point lies inside it", async () => {
    session.scanFrame = scan;
    settings.align.keepInsideScanFrame = true;
    await runAction("setAlignpoints");
    expect(calls("set_alignpoints")[0]?.args).toMatchObject({ settings: { keepInside: scan } });
    session.scanFrame = { x: 100, y: 100, width: 5, height: 5 };
    await refreshPointRegion();
    expect(session.alignpoints).toHaveLength(0);
    expect(status.result).toContain("No alignpoint lies inside the scan frame");
  });

  it("changes nothing after Align: the points belong to its result", async () => {
    await runAction("setAlignpoints");
    await runAction("align");
    settings.align.keepInsideScanFrame = true;
    session.scanFrame = scan;
    await refreshPointRegion();
    expect(calls("set_alignpoint_region")).toHaveLength(0);
    expect(session.alignpoints).toHaveLength(2);
  });

  it("sends the scan frame and Estimate rotation to Align and Stack and shows the rotation of the frames", async () => {
    session.scanFrame = scan;
    settings.align.estimateRotation = true;
    await runAction("setAlignpoints");
    await runAction("align");
    expect(calls("align")[0]?.args).toMatchObject({ settings: { scanFrame: scan, estimateRotation: true } });
    expect(session.frames.map((f) => f.rotation)).toEqual([-0.5, 0, 0.5, null]);
    expect(status.result).toBe("Alignment finished · field rotation -0.50° to 0.50°");
    await runAction("limit");
    await runAction("stack");
    expect(calls("stack")[0]?.args).toMatchObject({ settings: { scanFrame: scan, estimateRotation: true } });
  });

  it("keeps the plain message without Estimate rotation, and says when no angle could be told", async () => {
    await runAction("setAlignpoints");
    await runAction("align");
    expect(status.result).toBe("Alignment finished");
    expect(session.frames.every((f) => f.rotation === null)).toBe(true);

    settings.align.estimateRotation = true;
    backend.handlers.align = () => ({
      frames: [0, 1, 2, 3].map((index) => ({ index, quality: 10, shiftX: 0, shiftY: 0, difference: 0, rotation: null })),
      ranking: [0, 1, 2, 3],
    });
    await runAction("align");
    expect(status.result).toBe("Alignment finished · field rotation not known: too few alignpoints were found");
  });

  it("forgets the angles with the next Set Alignpoints and the scan frame with another recording", async () => {
    settings.align.estimateRotation = true;
    await runAction("setAlignpoints");
    await runAction("align");
    expect(session.frames[0]?.rotation).toBe(-0.5);
    await runAction("setAlignpoints");
    expect(session.frames.every((f) => f.rotation === null)).toBe(true);
    session.scanFrame = scan;
    startSession(info, "OTHER.AVI");
    expect(session.scanFrame).toBeNull();
  });
});

describe("Align again after Limit, Stack and Wavelet", () => {
  it("Set Alignpoints drops Limit, Stack, the sharpened image, the colour adjustment and the frame choice", async () => {
    await buildEverything();
    expect(session.frames.map((f) => f.checked)).toEqual([false, true, true, true]);

    await runAction("setAlignpoints");

    expect(session.step).toBe("points");
    expect(session.view).toBe("align");
    expect(session.stackImage).toBeNull();
    expect(session.processedImage).toBeNull();
    expect(session.adjustedImage).toBeNull();
    expect(session.stackSize).toBeNull();
    expect(session.frames.map((f) => f.checked)).toEqual([true, true, true, true]);
    expect(session.frames.every((f) => f.quality === null && f.difference === null)).toBe(true);
  });

  it("Align drops them as soon as it starts, so a Cancel leaves nothing of the old result", async () => {
    await buildEverything();
    const running = pending();
    backend.handlers.align = () => running.promise;
    const job = runAction("align");
    await vi.waitFor(() => expect(calls("align")).toHaveLength(2));

    expect(session.step).toBe("points");
    expect(session.stackImage).toBeNull();
    expect(session.processedImage).toBeNull();
    expect(session.frames.every((f) => f.quality === null && f.checked)).toBe(true);
    expect(session.alignpoints.every((p) => p.shiftX === undefined && p.shiftY === undefined)).toBe(true);

    const cancelling = cancelJob();
    running.reject("cancelled");
    await Promise.all([job, cancelling]);
    expect(status.result).toBe("Canceled");
    expect(session.step).toBe("points");
    // Wavelets was open; it is locked now, so the panel moved to the next open step.
    expect(session.view).toBe("align");
  });

  it("a finished Align goes back to the step after Align, and Limit and Stack run again on the new result", async () => {
    await buildEverything();
    await runAction("align");
    expect(session.step).toBe("aligned");
    expect(session.view).toBe("limit");
    expect(session.stackImage).toBeNull();
    await runAction("limit");
    await runAction("stack");
    expect(session.step).toBe("stacked");
    expect(session.stackImage).toMatchObject({ width: W, height: H });
  });

  it("a failed Align after Limit stays at the step of the points", async () => {
    await buildEverything();
    backend.handlers.align = () => {
      throw new Error("no frame");
    };
    await runAction("align");
    expect(session.step).toBe("points");
    expect(session.stackImage).toBeNull();
  });
});

describe("Wavelet", () => {
  it("Do All sends the values of the panel and keeps the whole result", async () => {
    await runAction("setAlignpoints");
    await runAction("align");
    await runAction("limit");
    await runAction("stack");
    settings.wavelet.layers[0]!.level = 100;
    await runAction("doAll");
    const sent = calls("wavelet_do_all")[0]?.args as { settings: { layers: unknown[] } };
    expect(sent.settings).toMatchObject({ scheme: "linear", filter: "gaussian", initial: 1, step: 0 });
    expect(sent.settings.layers).toHaveLength(6);
    expect(sent.settings.layers[0]).toEqual({ enabled: true, gain: 10, denoise: 0, sharpen: 0.1 });
    expect(status.result).toBe("Do All finished");
    expect(session.processedImage).toMatchObject({ width: W, height: H });
    settings.wavelet.layers[0]!.level = 10;
  });

  it("a new stack makes the sharpened image obsolete", async () => {
    await runAction("setAlignpoints");
    await runAction("align");
    await runAction("limit");
    await runAction("stack");
    await runAction("doAll");
    await runAction("stack");
    expect(session.processedImage).toBeNull();
    expect(session.step).toBe("stacked");
  });
});

describe("Do All and Process: Cancel and Pause", () => {
  async function stacked() {
    await runAction("setAlignpoints");
    await runAction("align");
    await runAction("limit");
    await runAction("stack");
  }

  it("Cancel stops Do All through the wavelet flag, keeps the earlier result and shows nothing of the run", async () => {
    await stacked();
    await runAction("doAll");
    const earlier = session.processedImage;
    expect(earlier).not.toBeNull();

    const running = pending();
    backend.handlers.wavelet_do_all = () => running.promise;
    const job = runAction("doAll");
    await vi.waitFor(() => expect(calls("wavelet_do_all")).toHaveLength(2));
    expect(status.busy?.name).toBe("Do All");

    const cancelling = cancelJob();
    running.reject("cancelled");
    await Promise.all([job, cancelling]);

    expect(calls("cancel_wavelet")).toHaveLength(1);
    expect(calls("cancel_processing")).toHaveLength(0);
    expect(calls("cancel_stacking")).toHaveLength(0);
    expect(status.result).toBe("Canceled");
    expect(session.processedImage).toBe(earlier);
    expect(status.busy).toBeNull();
  });

  it("drops a Do All result that arrives after Cancel", async () => {
    await stacked();
    const running = pending();
    backend.handlers.wavelet_do_all = () => running.promise;
    const job = runAction("doAll");
    await vi.waitFor(() => expect(calls("wavelet_do_all")).toHaveLength(1));
    const cancelling = cancelJob();
    running.resolve(imageBuffer());
    await Promise.all([job, cancelling]);
    expect(status.result).toBe("Canceled");
    expect(session.processedImage).toBeNull();
  });

  it("Pause goes to the wavelet flag, not to the align flag", async () => {
    await stacked();
    backend.handlers.pause_wavelet = () => undefined;
    const running = pending();
    backend.handlers.wavelet_do_all = () => running.promise;
    const job = runAction("doAll");
    await vi.waitFor(() => expect(calls("wavelet_do_all")).toHaveLength(1));
    await togglePause();
    expect(calls("pause_wavelet")[0]?.args).toEqual({ paused: true });
    expect(calls("pause_processing")).toHaveLength(0);
    await togglePause();
    expect(calls("pause_wavelet")[1]?.args).toEqual({ paused: false });
    running.resolve(imageBuffer());
    await job;
  });

  it("shows the layers of a Do All as progress", async () => {
    await stacked();
    const seen: number[] = [];
    backend.handlers.wavelet_do_all = () => {
      backend.listeners["wavelet-progress"]?.({ payload: { done: 1, total: 4 } });
      seen.push(status.progress);
      return imageBuffer();
    };
    await runAction("doAll");
    expect(seen).toEqual([0.25]);
    expect(backend.listeners["wavelet-progress"]).toBeUndefined();
  });

  it("Cancel on Process drops the preview that is on its way", async () => {
    await stacked();
    expect(session.processedImage).toBeNull();
    const area = (x: number) => {
      const buffer = new ArrayBuffer(16 + 4 * 4);
      const view = new DataView(buffer);
      [x, 0, 2, 2].forEach((v, i) => view.setUint32(i * 4, v, true));
      return buffer;
    };
    const running = pending();
    backend.handlers.wavelet_preview = () => running.promise;
    const job = process();
    await vi.waitFor(() => expect(calls("wavelet_preview")).toHaveLength(1));
    const cancelling = cancelJob();
    running.resolve(area(0));
    await Promise.all([job, cancelling]);
    expect(calls("cancel_wavelet")).toHaveLength(1);
    expect(status.result).toBe("Canceled");
    expect(session.processedImage).toBeNull();

    // Without Cancel the same preview is shown.
    backend.handlers.wavelet_preview = () => area(0);
    await process();
    expect(session.processedImage).toMatchObject({ width: W, height: H });
  });
});

describe("Save image in the Save step", () => {
  const order = () => backend.calls.map((c) => c.command).filter((c) => c === "wavelet_do_all" || c === "save_image_as");

  async function inSaveStep() {
    await runAction("setAlignpoints");
    await runAction("align");
    await runAction("limit");
    await runAction("stack");
    session.view = "save";
    backend.calls = [];
  }

  afterEach(() => {
    settings.wavelet.layers[0]!.level = 10;
    settings.wavelet.contrast = 250;
    settings.colour = true;
    settings.lrgb = false;
  });

  it("runs Do All with the current values first when none ran yet, then saves", async () => {
    await inSaveStep();
    settings.wavelet.layers[0]!.level = 100;
    await runAction("saveImage");
    expect(order()).toEqual(["wavelet_do_all", "save_image_as"]);
    const sent = calls("wavelet_do_all")[0]?.args as { settings: { layers: { gain: number }[] } };
    expect(sent.settings.layers[0]?.gain).toBe(10);
    expect(calls("save_image_as")[0]?.args).toMatchObject({ source: "wavelet" });
    expect(status.result).toBe("Saved JUPITER.tif");
  });

  it("saves the result of the last Do All when nothing changed since", async () => {
    await inSaveStep();
    await runAction("doAll");
    await runAction("saveImage");
    expect(order()).toEqual(["wavelet_do_all", "save_image_as"]);
  });

  it("runs Do All again after a slider moved", async () => {
    await inSaveStep();
    await runAction("doAll");
    settings.wavelet.layers[0]!.level = 60;
    await runAction("saveImage");
    expect(order()).toEqual(["wavelet_do_all", "wavelet_do_all", "save_image_as"]);
  });

  it("runs Do All again after Colour or LRGB changed", async () => {
    await inSaveStep();
    await runAction("doAll");
    settings.lrgb = true;
    await runAction("saveImage");
    expect(order()).toEqual(["wavelet_do_all", "wavelet_do_all", "save_image_as"]);
    expect(calls("wavelet_do_all")[1]?.args).toMatchObject({ mode: "lrgb" });
  });

  it("does not run Do All for the colour and tone cards, which are applied while saving", async () => {
    await inSaveStep();
    await runAction("doAll");
    settings.wavelet.contrast = 300;
    await runAction("saveImage");
    expect(order()).toEqual(["wavelet_do_all", "save_image_as"]);
    expect(calls("save_image_as")[0]?.args?.adjustments).not.toBeNull();
  });

  it("runs Do All again for a new stack, although the values are the same", async () => {
    await inSaveStep();
    await runAction("doAll");
    await runAction("stack");
    session.view = "save";
    await runAction("saveImage");
    expect(order()).toEqual(["wavelet_do_all", "wavelet_do_all", "save_image_as"]);
  });

  it("saves nothing when the automatic Do All is cancelled", async () => {
    await inSaveStep();
    const running = pending();
    backend.handlers.wavelet_do_all = () => running.promise;
    const saving = runAction("saveImage");
    await vi.waitFor(() => expect(calls("wavelet_do_all")).toHaveLength(1));
    expect(status.busy?.name).toBe("Do All");

    const cancelling = cancelJob();
    running.reject("cancelled");
    await Promise.all([saving, cancelling]);

    expect(calls("cancel_wavelet")).toHaveLength(1);
    expect(calls("save_image_as")).toHaveLength(0);
    expect(status.result).toBe("Canceled");
  });

  it("saves nothing when Do All fails", async () => {
    await inSaveStep();
    backend.handlers.wavelet_do_all = () => {
      throw new Error("no image to sharpen");
    };
    await runAction("saveImage");
    expect(calls("save_image_as")).toHaveLength(0);
    expect(status.result).toContain("no image to sharpen");
  });

  it("marks the Save step done with the file name, until a wavelet value changes", async () => {
    await inSaveStep();
    await runAction("saveImage");
    expect(session.saved).toBe(true);
    expect(session.savedName).toBe("JUPITER.tif");
    expect(session.view).toBe("save");
    settings.wavelet.layers[0]!.level = 60;
    await vi.waitFor(() => expect(session.saved).toBe(false));
  });

  it("leaves the Stack step alone: it saves the stack without Do All and does not mark Save done", async () => {
    await inSaveStep();
    session.view = "stack";
    await runAction("saveImage");
    expect(order()).toEqual(["save_image_as"]);
    expect(calls("save_image_as")[0]?.args).toMatchObject({ source: "stack" });
    expect(session.saved).toBe(false);
  });
});

// The step bar and the panel follow the runs (docs/design.md "Zustände"): after a run the next open step opens,
// a run that is repeated drops what came after it and the panel falls back to the step that is open now.
describe("The panel follows the runs", () => {
  async function toStack() {
    await runAction("setAlignpoints");
    await runAction("align");
    await runAction("limit");
    await runAction("stack");
  }

  it("opens the next step after every run, from Select to Save image", async () => {
    session.view = "open";
    await openRecording(["C:\\data\\JUPITER.AVI"]);
    expect(session.view).toBe("alignpoints");
    await runAction("setAlignpoints");
    expect(session.view).toBe("align");
    await runAction("align");
    expect(session.view).toBe("limit");
    await runAction("limit");
    expect(session.view).toBe("stack");
    await runAction("stack");
    expect(session.view).toBe("wavelets");
    await runAction("doAll");
    expect(session.view).toBe("save");
    expect(nextOpen.value).toBe("save");
    await runAction("saveImage");
    expect(session.view).toBe("save");
    expect(states.value.save.status).toBe("done");
  });

  it("opens the Save step after Save image started from the Wavelets step", async () => {
    await toStack();
    session.view = "wavelets";
    await runAction("saveImage");
    expect(session.saved).toBe(true);
    expect(session.view).toBe("save");
  });

  it("falls back to the step after Limit when Limit runs again", async () => {
    await toStack();
    await runAction("doAll");
    expect(session.view).toBe("save");
    await runAction("limit");
    expect(session.step).toBe("limited");
    expect(session.view).toBe("stack");
    expect(states.value.stack.status).toBe("possible");
    expect(states.value.wavelets.status).toBe("locked");
    expect(states.value.save.status).toBe("locked");
  });

  it("falls back to the step after Align when Align runs again", async () => {
    await toStack();
    await runAction("doAll");
    await runAction("align");
    expect(session.step).toBe("aligned");
    expect(session.view).toBe("limit");
    expect(states.value.align.status).toBe("done");
    expect(states.value.limit.status).toBe("possible");
    expect(states.value.stack.status).toBe("locked");
  });

  it("falls back to the step after Alignpoints when Set Alignpoints runs again", async () => {
    await toStack();
    await runAction("doAll");
    await runAction("setAlignpoints");
    expect(session.step).toBe("points");
    expect(session.view).toBe("align");
    expect(states.value.alignpoints.status).toBe("done");
    expect(states.value.align.status).toBe("possible");
    expect(states.value.limit.status).toBe("locked");
  });

  it("keeps the open step when Stack is cancelled", async () => {
    await runAction("setAlignpoints");
    await runAction("align");
    await runAction("limit");
    expect(session.view).toBe("stack");
    const running = pending();
    backend.handlers.stack = () => running.promise;
    const job = runAction("stack");
    await vi.waitFor(() => expect(calls("stack")).toHaveLength(1));
    const cancelling = cancelJob();
    running.reject("cancelled");
    await Promise.all([job, cancelling]);
    expect(session.step).toBe("limited");
    expect(session.view).toBe("stack");
  });

  it("keeps the Wavelets step open when Do All is cancelled", async () => {
    await toStack();
    expect(session.view).toBe("wavelets");
    const running = pending();
    backend.handlers.wavelet_do_all = () => running.promise;
    const job = runAction("doAll");
    await vi.waitFor(() => expect(calls("wavelet_do_all")).toHaveLength(1));
    const cancelling = cancelJob();
    running.reject("cancelled");
    await Promise.all([job, cancelling]);
    expect(session.view).toBe("wavelets");
    expect(states.value.wavelets.status).toBe("possible");
  });

  describe("after Do All and Save image", () => {
    afterEach(() => {
      settings.wavelet.layers[0]!.level = 10;
    });

    it("Wavelets loses its check mark when a layer changes, and Save with it", async () => {
      await toStack();
      await runAction("doAll");
      await runAction("saveImage");
      expect(states.value.wavelets.status).toBe("done");
      expect(states.value.save.status).toBe("done");

      settings.wavelet.layers[0]!.level = 60;
      await vi.waitFor(() => expect(states.value.save.status).toBe("possible"));
      expect(states.value.wavelets.status).toBe("possible");
      expect(session.saved).toBe(false);
      expect(states.value.stack.status).toBe("done");
      expect(nextOpen.value).toBe("wavelets");
    });

    it("both come back with a new Do All", async () => {
      await toStack();
      await runAction("doAll");
      settings.wavelet.layers[0]!.level = 60;
      expect(states.value.wavelets.status).toBe("possible");
      await runAction("doAll");
      expect(states.value.wavelets.status).toBe("done");
      expect(nextOpen.value).toBe("save");
    });
  });
});

describe("RGB Align, Auto", () => {
  it("asks the engine for whole pixels, whatever was typed in Max shift", async () => {
    const shifts = { red: { x: 0, y: 0 }, green: { x: 0, y: 0 }, blue: { x: 0, y: 0 } };
    backend.handlers.set_color_source = () => ({ width: W, height: H, channels: 3 });
    backend.handlers.estimate_rgb_align = () => shifts;
    session.stackImage = new FakeImageData(new Uint8ClampedArray(W * H * 4), W, H) as unknown as ImageData;
    settings.wavelet.tone.maxShift = 2.5;
    await autoAlign();
    settings.wavelet.tone.maxShift = 5;
    expect(calls("estimate_rgb_align")[0]?.args).toEqual({ maxShift: 3 });
    expect(settings.wavelet.tone.shifts).toEqual(shifts);
  });
});

describe("View Compare and the crop tool", () => {
  // The fake frames are 4 × 3, below the smallest crop; the tests give the stack a size that can be cropped.
  const big = () => new FakeImageData(new Uint8ClampedArray(100 * 80 * 4), 100, 80) as unknown as ImageData;
  async function inWavelets() {
    await runAction("setAlignpoints");
    await runAction("align");
    await runAction("limit");
    await runAction("stack");
    session.view = "wavelets";
    session.stackImage = big();
  }

  afterEach(() => {
    cancelCrop();
    removeCrop();
    settings.wavelet.functions = [];
    session.before = false;
  });

  it("lets View Compare and Before/After exclude each other", async () => {
    await inWavelets();
    session.before = true;
    toggleFunction("View Compare");
    expect(settings.wavelet.functions).toContain("View Compare");
    expect(session.before).toBe(false);
    setBefore(true);
    expect(settings.wavelet.functions).not.toContain("View Compare");
    expect(session.before).toBe(true);
  });

  it("opens the crop tool on the middle of the picture, turns View Compare off and keeps it off while the tool is open", async () => {
    await inWavelets();
    toggleFunction("View Compare");
    toggleFunction("Crop");
    expect(session.crop.editing).toBe(true);
    expect(session.crop.draft).toEqual(rect(10, 8, 90, 72));
    expect(settings.wavelet.functions).not.toContain("View Compare");
    toggleFunction("View Compare");
    expect(settings.wavelet.functions).not.toContain("View Compare");
    expect(status.result).toBe("View Compare: finish or cancel the crop first");
    // The Crop button again closes the tool like Cancel.
    toggleFunction("Crop");
    expect(session.crop.editing).toBe(false);
    expect(session.crop.applied).toBeNull();
  });

  it("keeps the rectangle with Done, drops changes with Cancel and treats the whole picture as no crop", async () => {
    await inWavelets();
    startCrop();
    setCropDraft(rect(10, 10, 60, 50));
    finishCrop();
    expect(session.crop.applied).toEqual(rect(10, 10, 60, 50));
    startCrop();
    expect(session.crop.draft).toEqual(rect(10, 10, 60, 50));
    setCropDraft(rect(0, 0, 30, 30));
    cancelCrop();
    expect(session.crop.applied).toEqual(rect(10, 10, 60, 50));
    startCrop();
    resetCrop();
    finishCrop();
    expect(session.crop.applied).toBeNull();
  });

  it("sends the crop with Save Image of the sharpened picture and forgets it with a new stack", async () => {
    await inWavelets();
    startCrop();
    setCropDraft(rect(10, 10, 60, 50));
    finishCrop();
    session.view = "save";
    await runAction("saveImage");
    expect(calls("save_image_as")[0]?.args).toMatchObject({ source: "wavelet", crop: { x: 10, y: 10, width: 50, height: 40 } });
    await runAction("stack");
    expect(session.crop.applied).toBeNull();
  });
});

describe("Flip and Rotate and Resize Image", () => {
  const big = () => new FakeImageData(new Uint8ClampedArray(100 * 80 * 4), 100, 80) as unknown as ImageData;
  async function inWavelets() {
    await runAction("setAlignpoints");
    await runAction("align");
    await runAction("limit");
    await runAction("stack");
    session.view = "wavelets";
    session.stackImage = big();
  }

  afterEach(() => {
    cancelCrop();
    removeCrop();
    Object.assign(settings.geometry, defaultGeometry());
  });

  it("sets the crop in the turned picture and drops it when the picture is turned again", async () => {
    await inWavelets();
    editOrientation((o) => rotate(o, 90));
    expect(cropImageSize()).toEqual({ width: 80, height: 100 });
    startCrop();
    expect(session.crop.draft).toEqual(rect(8, 10, 72, 90));
    finishCrop();
    editOrientation((o) => flipHorizontally(o));
    expect(session.crop.applied).toBeNull();
    expect(status.result).toBe("Crop removed: the picture was flipped or turned");
  });

  it("keeps the orientation while the crop tool is open", async () => {
    await inWavelets();
    startCrop();
    editOrientation((o) => rotate(o, 90));
    expect(settings.geometry.orientation.angle).toBe(0);
    expect(status.result).toBe("Flip and Rotate: finish or cancel the crop first");
  });

  it("sends the geometry with Save Image and resizes from the size of the crop", async () => {
    await inWavelets();
    editOrientation((o) => rotate(o, 90));
    startCrop();
    setCropDraft(rect(10, 10, 60, 50));
    finishCrop();
    settings.geometry.resize.percent = 50;
    expect(resultSize()).toEqual({ width: 25, height: 20 });
    session.view = "save";
    await runAction("saveImage");
    expect(calls("save_image_as")[0]?.args).toMatchObject({
      crop: { x: 10, y: 10, width: 50, height: 40 },
      geometry: {
        orientation: { flipHorizontal: false, flipVertical: false, angle: 90, cropToFit: false, method: "bicubic" },
        resize: { target: { percent: 50 }, method: "lanczos3" },
      },
    });
  });

  it("asks the core for the turned picture only while an orientation applies", async () => {
    await inWavelets();
    backend.handlers.orient_preview = () => imageBuffer();
    await orientImage("shown", big());
    expect(calls("orient_preview")).toHaveLength(0);
    expect(session.oriented.shown).toBeNull();
    editOrientation((o) => rotate(o, 90));
    await orientImage("shown", big());
    expect(calls("orient_preview")).toHaveLength(1);
    expect(session.oriented.shown).toMatchObject({ width: W, height: H });
  });
});

describe("Masking, Show mask", () => {
  it("asks the engine for the mask overlay only while Show mask is on, the card is open and Wavelets is shown", async () => {
    backend.handlers.set_color_source = () => ({ width: W, height: H, channels: 3 });
    backend.handlers.refine_mask_overlay = () => imageBuffer();
    session.stackImage = new FakeImageData(new Uint8ClampedArray(W * H * 4), W, H) as unknown as ImageData;
    // The Wavelets step needs a stack, otherwise the step bar moves the panel to the next open step.
    session.step = "stacked";
    session.view = "wavelets";
    Object.assign(settings.refine, { maskOn: true, threshold: 30 });
    session.showMask = true;
    settings.wavelet.functions = [];
    await refreshMaskOverlay();
    expect(calls("refine_mask_overlay")).toHaveLength(0);
    expect(session.maskImage).toBeNull();

    settings.wavelet.functions = ["Masking"];
    await refreshMaskOverlay();
    expect(calls("refine_mask_overlay")[0]?.args).toEqual({
      settings: { denoise: 0, deringing: 0, deringingRadius: 4, mask: { enabled: true, threshold: 30, feather: 4, invert: false } },
    });
    expect(session.maskImage).toMatchObject({ width: W, height: H });

    session.showMask = false;
    await refreshMaskOverlay();
    expect(session.maskImage).toBeNull();
    Object.assign(settings.refine, { maskOn: false, threshold: 20 });
    settings.wavelet.functions = [];
  });
});

describe("Settings > Show Advanced Controls", () => {
  const steps = ["open", "alignpoints", "align", "limit", "stack", "wavelets", "save"] as const;

  beforeEach(async () => {
    settings.menu.advancedControls = false;
    await nextTick();
    steps.forEach((id) => delete advancedOpen[id]);
  });

  it("opens the Advanced section of every step", async () => {
    settings.menu.advancedControls = true;
    await nextTick();
    expect(steps.map((id) => advancedOpen[id])).toEqual(steps.map(() => true));
  });

  it("leaves each section free to be closed and opened on its own afterwards", async () => {
    settings.menu.advancedControls = true;
    await nextTick();
    toggleAdvanced("stack");
    expect(advancedOpen.stack).toBe(false);
    expect(advancedOpen.wavelets).toBe(true);
    toggleAdvanced("stack");
    expect(advancedOpen.stack).toBe(true);
  });

  it("does not open anything while it is off, and does not force a section open again that was closed with it on", async () => {
    toggleAdvanced("align");
    expect(advancedOpen.stack).toBeUndefined();
    settings.menu.advancedControls = true;
    await nextTick();
    toggleAdvanced("stack");
    await nextTick();
    expect(advancedOpen.stack).toBe(false);
  });
});
