// Send to Siderea (PLANETS-36): what Save Image asks of the backend and what the status bar says, against a fake backend like leave.test.ts.

import { beforeEach, describe, expect, it, vi } from "vitest";

type Args = Record<string, unknown> | undefined;

const backend = vi.hoisted(() => ({
  calls: [] as { command: string; args: Args }[],
  handlers: {} as Record<string, (args: Args) => unknown>,
}));

vi.mock("@tauri-apps/api/core", () => ({
  invoke: async (command: string, args?: Args) => {
    backend.calls.push({ command, args });
    const handler = backend.handlers[command];
    if (!handler) throw new Error(`unexpected command ${command}`);
    return handler(args);
  },
}));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => undefined }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(), save: vi.fn() }));
vi.mock("@tauri-apps/api/webview", () => ({ getCurrentWebview: () => ({ onDragDropEvent: async () => () => undefined }) }));
// The Send to Siderea checkbox exists on the Mac only.
vi.mock("./logic/platform", async (loadActual) => ({ ...(await loadActual<typeof import("./logic/platform")>()), isMac: true }));

vi.stubGlobal("window", { setInterval, clearInterval, setTimeout, clearTimeout });

import { startSession } from "./recording";
import { saveImage } from "./saving";
import { refreshSidereaFolder, siderea } from "./siderea";
import { session, status, type RecordingInfo } from "./state";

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
  duration: null,
  parts: [],
};

const saveCall = () => backend.calls.find((c) => c.command === "save_image_as");

beforeEach(() => {
  backend.calls = [];
  backend.handlers = {
    save_image_as: () => ({ path: "/out/JUPITER.tif", sent: { status: "sent", folder: "/icloud/JUPITER · Planets" } }),
    siderea_available: () => true,
  };
  startSession(info, "JUPITER.AVI");
  session.step = "stacked";
  session.view = "stack";
  status.busy = null;
  status.result = "";
  siderea.send = true;
  siderea.available = true;
});

describe("Save Image with Send to Siderea", () => {
  it("sends the name of the recording and says that the picture was sent", async () => {
    await saveImage();
    expect(saveCall()?.args).toMatchObject({ sendToSiderea: "JUPITER" });
    expect(status.result).toBe("Saved JUPITER.tif · sent to Siderea");
  });

  it("sends nothing while the checkbox is off or the folder is missing", async () => {
    backend.handlers.save_image_as = () => ({ path: "/out/JUPITER.tif", sent: null });
    siderea.send = false;
    await saveImage();
    expect(saveCall()?.args).toMatchObject({ sendToSiderea: null });
    expect(status.result).toBe("Saved JUPITER.tif");

    backend.calls = [];
    siderea.send = true;
    siderea.available = false;
    await saveImage();
    expect(saveCall()?.args).toMatchObject({ sendToSiderea: null });
  });

  it("names the reason when the send failed, and the file is saved anyway", async () => {
    backend.handlers.save_image_as = () => ({ path: "/out/JUPITER.tif", sent: { status: "failed", reason: "i/o error: disk full" } });
    await saveImage();
    expect(status.result).toBe("Saved JUPITER.tif · could not send to Siderea: i/o error: disk full");
    expect(session.stackSaved).toBe(true);
  });

  it("says that the dialog was canceled", async () => {
    backend.handlers.save_image_as = () => null;
    await saveImage();
    expect(status.result).toBe("Save canceled");
    expect(session.stackSaved).toBe(false);
  });
});

describe("the folder of Siderea", () => {
  it("is asked from the backend", async () => {
    backend.handlers.siderea_available = () => false;
    await refreshSidereaFolder();
    expect(siderea.available).toBe(false);
    backend.handlers.siderea_available = () => true;
    await refreshSidereaFolder();
    expect(siderea.available).toBe(true);
  });

  it("is taken as missing when the backend cannot say", async () => {
    delete backend.handlers.siderea_available;
    await refreshSidereaFolder();
    expect(siderea.available).toBe(false);
  });
});
