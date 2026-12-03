// Darkframe, flatfield and reference image in the window: what a load or a remove does to the state of the steps, what a project
// brings back, and what is sent to the backend (src-tauri/src/calibration_commands.rs). The backend itself is a fake that answers
// with the shapes of the commands.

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

class FakeImageData {
  constructor(
    readonly data: Uint8ClampedArray,
    readonly width: number,
    readonly height: number,
  ) {}
}
vi.stubGlobal("ImageData", FakeImageData);
vi.stubGlobal("window", { setInterval, clearInterval, setTimeout, clearTimeout });

import { open as openDialog } from "@tauri-apps/plugin-dialog";
import { chooseCalibration, loadCalibration, removeCalibration, restoreCalibration } from "./calibration";
import { emptyCalibration } from "./logic/calibration";
import { openRecording, startSession } from "./recording";
import { openProject } from "./saving";
import { session, settings, status, type RecordingInfo } from "./state";

const info: RecordingInfo = {
  format: "AVI",
  codec: "DIB",
  width: 2,
  height: 1,
  bitDepth: 8,
  frameCount: 3,
  color: "Mono",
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

const file = (name: string) => ({ name, width: 2, height: 1, channels: 1 });

function imageBuffer(): ArrayBuffer {
  const buffer = new ArrayBuffer(8 + 2 * 4);
  const view = new DataView(buffer);
  view.setUint32(0, 2, true);
  view.setUint32(4, 1, true);
  return buffer;
}

const calls = (command: string) => backend.calls.filter((c) => c.command === command);

/** What the fake backend holds, like CalibrationState in crates/session/src/calibration.rs. */
let held = emptyCalibration();

beforeEach(() => {
  backend.calls = [];
  held = emptyCalibration();
  backend.handlers = {
    open_recording: () => info,
    read_frame: () => imageBuffer(),
    calibration_info: () => held,
    load_darkframe: (args) => (held.darkframe = file(String((args as { paths: string[] }).paths[0]).split("/").pop() ?? "")),
    load_flatfield: (args) => (held.flatfield = file(String((args as { paths: string[] }).paths[0]).split("/").pop() ?? "")),
    load_reference_image: (args) => (held.reference = file(String((args as { path: string }).path).split("/").pop() ?? "")),
    reference_image: () => imageBuffer(),
    remove_darkframe: () => (held.darkframe = null),
    remove_flatfield: () => (held.flatfield = null),
    remove_reference_image: () => (held.reference = null),
  };
  startSession(info, "JUPITER.AVI");
  session.calibration = emptyCalibration();
  session.referenceImage = null;
  settings.calibration.darkframe = [];
  settings.calibration.flatfield = [];
  settings.calibration.reference = null;
  status.busy = null;
  status.result = "";
});

/** The state after Align, Keep Best Frames and Stack: what a change of the frames has to take away. */
function pretendStacked() {
  session.step = "stacked";
  session.alignpoints = [{ x: 1, y: 1, checked: true }];
  session.alignpointTotal = 3;
  session.frames.forEach((f, i) => Object.assign(f, { quality: 10 + i, checked: i < 2 }));
  session.stackImage = new FakeImageData(new Uint8ClampedArray(8), 2, 1) as unknown as ImageData;
  session.stackSize = 2;
}

describe("a darkframe or flatfield", () => {
  it("is loaded from the files and listed with the paths it came from", async () => {
    await loadCalibration("darkframe", ["/dark/dark1.png", "/dark/dark2.png"]);
    expect(calls("load_darkframe")[0]?.args).toEqual({ paths: ["/dark/dark1.png", "/dark/dark2.png"] });
    expect(session.calibration.darkframe?.name).toBe("dark1.png");
    expect(settings.calibration.darkframe).toEqual(["/dark/dark1.png", "/dark/dark2.png"]);
    expect(status.result).toBe("Darkframe loaded: dark1.png");

    await loadCalibration("flatfield", ["/flat/flat.fits"]);
    expect(calls("load_flatfield")[0]?.args).toEqual({ paths: ["/flat/flat.fits"] });
    expect(settings.calibration.flatfield).toEqual(["/flat/flat.fits"]);
  });

  it("discards what was built on the old frames but keeps the alignpoints, and shows the frame again", async () => {
    pretendStacked();
    await loadCalibration("darkframe", ["/dark/dark.png"]);
    expect(session.stackImage).toBeNull();
    expect(session.step).toBe("points");
    expect(session.alignpoints).toHaveLength(1);
    expect(session.frames.every((f) => f.quality === null && f.checked)).toBe(true);
    expect(calls("read_frame").length).toBeGreaterThan(0);
  });

  it("is refused with the reason of the backend and leaves everything as it was", async () => {
    pretendStacked();
    backend.handlers.load_darkframe = () => {
      throw new Error("the darkframe is 4×4 with 1 channel (gray), the recording is 2×1 with 1 channel (gray)");
    };
    await loadCalibration("darkframe", ["/dark/big.png"]);
    expect(status.result).toBe("Load Darkframe failed: the darkframe is 4×4 with 1 channel (gray), the recording is 2×1 with 1 channel (gray)");
    expect(session.calibration.darkframe).toBeNull();
    expect(settings.calibration.darkframe).toEqual([]);
    expect(session.step).toBe("stacked");
    expect(session.stackImage).not.toBeNull();
  });

  it("is taken out again with Remove, which discards the results as well", async () => {
    await loadCalibration("flatfield", ["/flat/flat.png"]);
    pretendStacked();
    await removeCalibration("flatfield");
    expect(calls("remove_flatfield")).toHaveLength(1);
    expect(session.calibration.flatfield).toBeNull();
    expect(settings.calibration.flatfield).toEqual([]);
    expect(session.stackImage).toBeNull();
    expect(status.result).toBe("Flatfield removed");
  });

  it("is chosen in the file dialog: several files for a series, nothing for Cancel", async () => {
    vi.mocked(openDialog).mockResolvedValueOnce(["/dark/a.png", "/dark/b.png"]);
    await chooseCalibration("darkframe");
    expect(calls("load_darkframe")[0]?.args).toEqual({ paths: ["/dark/a.png", "/dark/b.png"] });

    backend.calls = [];
    vi.mocked(openDialog).mockResolvedValueOnce(null);
    await chooseCalibration("darkframe");
    expect(calls("load_darkframe")).toHaveLength(0);
  });

  it("cannot be loaded without a recording or during a calculation", async () => {
    session.step = "empty";
    vi.mocked(openDialog).mockResolvedValue(["/dark/a.png"]);
    await chooseCalibration("darkframe");
    session.step = "loaded";
    status.busy = { name: "Align", paused: false, cancelled: false };
    await chooseCalibration("darkframe");
    expect(calls("load_darkframe")).toHaveLength(0);
  });
});

describe("a reference image", () => {
  it("is loaded as one file, shown, and takes the alignpoints and all results with it", async () => {
    pretendStacked();
    await loadCalibration("reference", ["/ref/ref.tif"]);
    expect(calls("load_reference_image")[0]?.args).toEqual({ path: "/ref/ref.tif" });
    expect(settings.calibration.reference).toBe("/ref/ref.tif");
    expect(session.referenceImage).toMatchObject({ width: 2, height: 1 });
    expect(session.alignpoints).toEqual([]);
    expect(session.alignpointTotal).toBe(0);
    expect(session.step).toBe("loaded");
    expect(session.stackImage).toBeNull();
    expect(status.result).toBe("Reference image loaded: ref.tif");
  });

  it("is chosen with a dialog that takes one file", async () => {
    vi.mocked(openDialog).mockResolvedValueOnce("/ref/ref.tif");
    await chooseCalibration("reference");
    const asked = vi.mocked(openDialog).mock.calls;
    expect(asked[asked.length - 1]?.[0]).toMatchObject({ multiple: false });
    expect(calls("load_reference_image")[0]?.args).toEqual({ path: "/ref/ref.tif" });
  });

  it("goes with Remove, and the frame shows again", async () => {
    await loadCalibration("reference", ["/ref/ref.tif"]);
    await removeCalibration("reference");
    expect(session.calibration.reference).toBeNull();
    expect(session.referenceImage).toBeNull();
    expect(settings.calibration.reference).toBeNull();
  });
});

describe("another recording", () => {
  it("brings the list in step with what the backend kept for it", async () => {
    await loadCalibration("darkframe", ["/dark/dark.png"]);
    await loadCalibration("flatfield", ["/flat/flat.png"]);
    // The new recording has another size: the backend dropped the darkframe and kept the flatfield.
    backend.handlers.open_recording = () => {
      held = { ...held, darkframe: null };
      return info;
    };
    await openRecording(["/data/other.avi"]);
    expect(session.calibration.darkframe).toBeNull();
    expect(session.calibration.flatfield?.name).toBe("flat.png");
    expect(settings.calibration.darkframe).toEqual([]);
    expect(settings.calibration.flatfield).toEqual(["/flat/flat.png"]);
  });
});

describe("a project", () => {
  const project = (calibration: unknown) => ({
    path: "/data/JUPITER.sidereaplanets",
    project: { formatVersion: 1, recording: ["/data/JUPITER.AVI"], sections: { calibration } },
    missingFiles: [],
  });

  it("loads the files it names, and takes out what it does not name", async () => {
    await loadCalibration("darkframe", ["/old/dark.png"]);
    backend.handlers.project_open = () => project({ darkframe: [], flatfield: ["/flat/f.png"], reference: "/ref/r.tif" });
    await openProject();
    expect(session.calibration.darkframe).toBeNull();
    expect(session.calibration.flatfield?.name).toBe("f.png");
    expect(session.calibration.reference?.name).toBe("r.tif");
    expect(settings.calibration).toEqual({ darkframe: [], flatfield: ["/flat/f.png"], reference: "/ref/r.tif" });
    expect(status.result).toBe("Opened JUPITER.sidereaplanets");
  });

  it("opens without the file that is gone and says which one", async () => {
    backend.handlers.load_darkframe = () => {
      throw new Error("the file could not be read");
    };
    backend.handlers.project_open = () => project({ darkframe: ["/gone/dark.png"], flatfield: ["/flat/f.png"], reference: null });
    await openProject();
    expect(session.calibration.darkframe).toBeNull();
    expect(session.calibration.flatfield?.name).toBe("f.png");
    expect(status.result).toBe("Opened JUPITER.sidereaplanets · Load Darkframe failed: the file could not be read");
  });

  it("without a calibration section leaves a project of an older version as it is", async () => {
    backend.handlers.project_open = () => project(undefined);
    await openProject();
    expect(session.calibration).toEqual(emptyCalibration());
    expect(calls("load_darkframe")).toHaveLength(0);
  });

  it("restoreCalibration reports nothing when everything loads", async () => {
    expect(await restoreCalibration({ darkframe: ["/d.png"], flatfield: [], reference: null })).toEqual([]);
  });
});
