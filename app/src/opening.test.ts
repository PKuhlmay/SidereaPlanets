// Opening a recording: several large videos take a while to open, so the status bar says what is being opened until the
// backend answers (PLANETS-32). The backend is a fake whose answer the test releases.

import { beforeEach, expect, it, vi } from "vitest";

type Args = Record<string, unknown> | undefined;

const backend = vi.hoisted(() => ({
  handlers: {} as Record<string, (args: Args) => unknown>,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (command: string, args?: Args) => {
    const handler = backend.handlers[command];
    if (!handler) throw new Error(`unexpected command ${command}`);
    return handler(args);
  },
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => undefined }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(), save: vi.fn() }));

class FakeImageData {
  constructor(
    readonly data: Uint8ClampedArray,
    readonly width: number,
    readonly height: number,
  ) {}
}
vi.stubGlobal("ImageData", FakeImageData);
vi.stubGlobal("window", { setInterval, clearInterval, setTimeout, clearTimeout });

import { openRecording, opening } from "./recording";
import { status, type RecordingInfo } from "./state";

const info: RecordingInfo = {
  format: "AVI",
  codec: "DIB",
  width: 2,
  height: 1,
  bitDepth: 8,
  frameCount: 9000,
  color: "Mono",
  fps: 30,
  observer: null,
  instrument: null,
  telescope: null,
  hasTimestamps: false,
  startTime: null,
  startTimeFromFileDate: false,
  duration: null,
  parts: [],
};

function imageBuffer(): ArrayBuffer {
  const buffer = new ArrayBuffer(8 + 2 * 4);
  const view = new DataView(buffer);
  view.setUint32(0, 2, true);
  view.setUint32(4, 1, true);
  return buffer;
}

let answer: (value: unknown) => void = () => undefined;
let fail: (error: unknown) => void = () => undefined;

beforeEach(() => {
  backend.handlers = {
    open_recording: () =>
      new Promise((resolve, reject) => {
        answer = resolve;
        fail = reject;
      }),
    read_frame: () => imageBuffer(),
    calibration_info: () => ({ darkframe: null, flatfield: null, reference: null }),
  };
  status.busy = null;
  status.action = "";
  status.result = "";
});

const paths = ["/d/Jupiter__000002.avi", "/d/Jupiter__000001.avi", "/d/Jupiter__000003.avi"];

it("says what is being opened until the backend answers", async () => {
  const opened = openRecording(paths);
  await vi.waitFor(() => expect(status.action).toBe("Opening Jupiter__000001.avi (+2)…"));
  expect(opening.value).toBe(true);
  answer(info);
  expect(await opened).toBe(true);
  expect(status.action).toBe("");
  expect(opening.value).toBe(false);
  expect(status.result).toBe("Loaded 9000 frames");
});

it("clears the message when opening fails", async () => {
  const opened = openRecording(paths);
  await vi.waitFor(() => expect(opening.value).toBe(true));
  fail("not an AVI file");
  expect(await opened).toBe(false);
  expect(status.action).toBe("");
  expect(opening.value).toBe(false);
  expect(status.result).toContain("not an AVI file");
});

it("ignores a second open while the first is still running", async () => {
  const first = openRecording(paths);
  await vi.waitFor(() => expect(opening.value).toBe(true));
  expect(await openRecording(["/d/other.avi"])).toBe(false);
  answer(info);
  expect(await first).toBe(true);
});
