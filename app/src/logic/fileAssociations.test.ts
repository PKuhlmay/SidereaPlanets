import { describe, expect, it } from "vitest";
// @ts-expect-error type error without @types/node package
import { readFileSync } from "node:fs";
import { recordingExtensions } from "./recordingFormats";

interface Association {
  ext: string[];
  role?: string;
  rank?: string;
}

const config = JSON.parse(
  (readFileSync as (file: URL, encoding: "utf8") => string)(new URL("../../src-tauri/tauri.macos.conf.json", import.meta.url), "utf8"),
) as { bundle: { fileAssociations: Association[] } };
const associated = (ext: string) => config.bundle.fileAssociations.filter((entry) => entry.ext.includes(ext));

describe("file associations of the Mac app", () => {
  it("lets Finder open a recording of every ending the dialog offers: Open With, and a drop on the Dock icon", () => {
    const missing = recordingExtensions.filter((ext) => associated(ext).length === 0);
    expect(missing).toEqual([]);
  });

  it("still owns the project file", () => {
    expect(associated("sidereaplanets")[0]).toMatchObject({ role: "Editor", rank: "Owner" });
  });

  it("does not take the default app of AVI, FITS and the common image types away from the program the user has set", () => {
    for (const ext of recordingExtensions.filter((e) => e !== "ser")) expect(associated(ext)[0]?.rank).toBe("Alternate");
  });
});
