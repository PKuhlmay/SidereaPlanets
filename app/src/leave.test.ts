// Results that would be lost and the list of recent recordings (PLANETS-30), against a fake backend like flow.test.ts.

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
vi.mock("@tauri-apps/api/webview", () => ({ getCurrentWebview: () => ({ onDragDropEvent: async () => () => undefined }) }));

class FakeImageData {
  constructor(
    readonly data: Uint8ClampedArray,
    readonly width: number,
    readonly height: number,
  ) {}
}
vi.stubGlobal("ImageData", FakeImageData);
vi.stubGlobal("window", { setInterval, clearInterval, setTimeout, clearTimeout });

import { answerDiscard, confirmDiscard, leave } from "./discard";
import { runMenuAction, startNativeBridge } from "./nativeBridge";
import { clearRecent, openRecording, recent, startSession } from "./recording";
import { saveImage } from "./saving";
import { about, discard, session, status, type RecordingInfo } from "./state";

const info: RecordingInfo = {
  format: "AVI",
  codec: "DIB",
  width: 4,
  height: 3,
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
  parts: [],
};

function frame(): ArrayBuffer {
  const buffer = new ArrayBuffer(8 + 4 * 3 * 4);
  const view = new DataView(buffer);
  view.setUint32(0, 4, true);
  view.setUint32(4, 3, true);
  return buffer;
}

const calls = (command: string) => backend.calls.filter((c) => c.command === command);

beforeEach(() => {
  backend.calls = [];
  backend.listeners = {};
  backend.handlers = {
    open_recording: () => info,
    read_frame: () => frame(),
    leave_app: () => undefined,
    set_unsaved_results: () => undefined,
    take_opened_files: () => [],
    save_image_as: () => "C:/out/JUPITER.tif",
  };
  startSession(info, "JUPITER.AVI");
  status.busy = null;
  status.result = "";
  recent.list = [];
  about.open = false;
});

afterEach(() => answerDiscard(false));

/** The stack exists and nothing has been written to a file. */
function stackIt(): void {
  session.step = "stacked";
  session.view = "stack";
}

describe("Opening another recording with an unsaved result", () => {
  it("opens at once while there is no stack", async () => {
    expect(await openRecording(["/a/MARS.SER"])).toBe(true);
    expect(calls("open_recording")).toHaveLength(1);
    expect(discard.pending).toBeNull();
  });

  it("asks first and keeps the result when the user cancels", async () => {
    stackIt();
    const opening = openRecording(["/a/MARS.SER"]);
    await nextTick();
    expect(discard.pending).toEqual({ kind: "open", sharpened: false });
    expect(calls("open_recording")).toHaveLength(0);
    answerDiscard(false);
    expect(await opening).toBe(false);
    expect(calls("open_recording")).toHaveLength(0);
    expect(session.step).toBe("stacked");
  });

  it("opens the new recording when the user discards the result", async () => {
    stackIt();
    const opening = openRecording(["/a/MARS.SER"]);
    answerDiscard(true);
    expect(await opening).toBe(true);
    expect(calls("open_recording")).toHaveLength(1);
    expect(session.step).toBe("loaded");
    expect(discard.pending).toBeNull();
  });

  it("names a sharpened image when there is one", () => {
    stackIt();
    session.processedImage = new FakeImageData(new Uint8ClampedArray(4), 1, 1) as unknown as ImageData;
    void confirmDiscard("open");
    expect(discard.pending).toEqual({ kind: "open", sharpened: true });
    session.processedImage = null;
  });

  it("does not ask once the stack was saved, but asks again for a new stack", async () => {
    stackIt();
    await saveImage();
    expect(calls("save_image_as")).toHaveLength(1);
    expect(session.stackSaved).toBe(true);
    expect(await confirmDiscard("open")).toBe(true);
    session.stackSaved = false;
    void confirmDiscard("open");
    expect(discard.pending).not.toBeNull();
  });

  it("asks only once at a time", async () => {
    stackIt();
    void confirmDiscard("open");
    expect(await confirmDiscard("quit")).toBe(false);
    expect(discard.pending?.kind).toBe("open");
  });
});

describe("Closing the window and quitting with an unsaved result", () => {
  it("closes at once when nothing is unsaved", async () => {
    await leave("close");
    expect(calls("leave_app")[0]?.args).toEqual({ leave: "close" });
  });

  it("asks first, and leaves only when the user discards", async () => {
    stackIt();
    const leaving = leave("quit");
    await nextTick();
    expect(discard.pending?.kind).toBe("quit");
    expect(calls("leave_app")).toHaveLength(0);
    answerDiscard(false);
    await leaving;
    expect(calls("leave_app")).toHaveLength(0);

    const again = leave("quit");
    answerDiscard(true);
    await again;
    expect(calls("leave_app")[0]?.args).toEqual({ leave: "quit" });
  });

  it("answers the menu item Quit even above another dialog", async () => {
    about.open = true;
    await runMenuAction("quit");
    expect(calls("leave_app")[0]?.args).toEqual({ leave: "quit" });
  });

  it("tells the backend whether the window holds an unsaved result, and answers its request to close", async () => {
    (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__ = {};
    try {
      await startNativeBridge();
      await nextTick();
      expect(calls("set_unsaved_results").slice(-1)[0]?.args).toEqual({ unsaved: false });
      stackIt();
      await nextTick();
      expect(calls("set_unsaved_results").slice(-1)[0]?.args).toEqual({ unsaved: true });

      backend.listeners["leave-requested"]?.({ payload: "close" });
      await nextTick();
      expect(discard.pending?.kind).toBe("close");
    } finally {
      delete (window as unknown as Record<string, unknown>).__TAURI_INTERNALS__;
    }
  });
});

describe("Clear Recent", () => {
  it("empties the list, and the menu item of the Mac does the same", async () => {
    recent.list = [["/a/MARS.SER"], ["/a/b.tif", "/a/c.tif"]];
    clearRecent();
    expect(recent.list).toEqual([]);

    recent.list = [["/a/MARS.SER"]];
    await runMenuAction("clearRecent");
    expect(recent.list).toEqual([]);
  });

  it("leaves the open recording alone", () => {
    recent.list = [["/a/MARS.SER"]];
    clearRecent();
    expect(session.step).toBe("loaded");
    expect(session.fileName).toBe("JUPITER.AVI");
  });
});
