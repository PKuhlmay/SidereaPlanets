import { describe, expect, it } from "vitest";
import { recordingExtensions, recordingFilters } from "./recordingFormats";

describe("recordingFilters", () => {
  it("names the filters of the dialog and lists the endings of each", () => {
    expect(recordingFilters()).toEqual([
      { name: "Video (*.avi *.ser)", extensions: ["avi", "ser"] },
      { name: "Still frames (*.bmp *.jpg *.tif *.png)", extensions: ["bmp", "jpg", "jpeg", "tif", "tiff", "png"] },
      { name: "FITS frames (*.fit *.fits *.fts)", extensions: ["fit", "fits", "fts"] },
    ]);
  });

  it("gives every ending of a recording", () => {
    expect(recordingExtensions).toEqual(recordingFilters().flatMap((filter) => filter.extensions));
  });
});
