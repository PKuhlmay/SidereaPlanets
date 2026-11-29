import { describe, expect, it } from "vitest";
import {
  calibrationSection,
  emptyCalibration,
  fileText,
  loadedText,
  pathsStillLoaded,
  readCalibrationSection,
  removedText,
  showsReference,
} from "./calibration";

const file = { name: "dark.tif", width: 1024, height: 680, channels: 1 };

describe("texts", () => {
  it("names the file and its size, or that there is none", () => {
    expect(fileText(file)).toBe("dark.tif · 1024×680");
    expect(fileText(null)).toBe("None");
    expect(loadedText("darkframe", file)).toBe("Darkframe loaded: dark.tif");
    expect(loadedText("reference", file)).toBe("Reference image loaded: dark.tif");
    expect(removedText("flatfield")).toBe("Flatfield removed");
  });
});

describe("the section of the project file", () => {
  it("is a copy of the paths", () => {
    const paths = { darkframe: ["/a/dark.ser"], flatfield: ["/a/f1.png", "/a/f2.png"], reference: "/a/ref.tif" };
    const section = calibrationSection(paths);
    expect(section).toEqual(paths);
    section.darkframe.push("/other");
    expect(paths.darkframe).toEqual(["/a/dark.ser"]);
  });

  it("is read back, and anything that is not a path counts as nothing loaded", () => {
    expect(readCalibrationSection({ darkframe: ["/a/dark.ser"], flatfield: [], reference: "/a/ref.tif" })).toEqual({
      darkframe: ["/a/dark.ser"],
      flatfield: [],
      reference: "/a/ref.tif",
    });
    expect(readCalibrationSection({ darkframe: [1, 2], flatfield: "x", reference: 5 })).toEqual({ darkframe: [], flatfield: [], reference: null });
    expect(readCalibrationSection({ reference: "" })).toEqual({ darkframe: [], flatfield: [], reference: null });
    expect(readCalibrationSection(undefined)).toEqual({ darkframe: [], flatfield: [], reference: null });
  });
});

describe("pathsStillLoaded", () => {
  it("forgets the paths whose file the backend dropped", () => {
    const paths = { darkframe: ["/a/dark.ser"], flatfield: ["/a/flat.png"], reference: "/a/ref.tif" };
    expect(pathsStillLoaded(paths, { ...emptyCalibration(), darkframe: file })).toEqual({ darkframe: ["/a/dark.ser"], flatfield: [], reference: null });
    expect(pathsStillLoaded(paths, emptyCalibration())).toEqual({ darkframe: [], flatfield: [], reference: null });
  });
});

describe("showsReference", () => {
  const loaded = { ...emptyCalibration(), reference: file };

  it("shows the reference image where the points are set, and in the Stack step before there is a stack", () => {
    expect(showsReference("alignpoints", "loaded", loaded)).toBe(true);
    expect(showsReference("alignpoints", "stacked", loaded)).toBe(true);
    expect(showsReference("stack", "limited", loaded)).toBe(true);
    expect(showsReference("stack", "stacked", loaded)).toBe(false);
  });

  it("shows frames in the other steps and without a reference image", () => {
    expect(showsReference("align", "points", loaded)).toBe(false);
    expect(showsReference("limit", "aligned", loaded)).toBe(false);
    expect(showsReference("wavelets", "stacked", loaded)).toBe(false);
    expect(showsReference("alignpoints", "loaded", emptyCalibration())).toBe(false);
  });
});
