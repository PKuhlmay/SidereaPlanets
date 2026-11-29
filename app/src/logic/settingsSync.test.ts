import { describe, expect, it } from "vitest";
import { applyChange, parseSettingsChange, type SettingsSnapshot } from "./settingsSync";

const snapshot: SettingsSnapshot = { cpus: 4, maxCpus: 8, processingArea: 512, advancedControls: false, showUsage: true, autoUpdates: true };

describe("parseSettingsChange", () => {
  it("reads the changes the Settings window sends", () => {
    expect(parseSettingsChange({ key: "cpus", value: 6 })).toEqual({ key: "cpus", value: 6 });
    expect(parseSettingsChange({ key: "processingArea", value: 256 })).toEqual({ key: "processingArea", value: 256 });
    expect(parseSettingsChange({ key: "advancedControls", value: true })).toEqual({ key: "advancedControls", value: true });
    expect(parseSettingsChange({ key: "showUsage", value: false })).toEqual({ key: "showUsage", value: false });
    expect(parseSettingsChange({ key: "autoUpdates", value: false })).toEqual({ key: "autoUpdates", value: false });
  });

  it("ignores a value of the wrong kind, a size that is no Preview Area and an unknown setting", () => {
    expect(parseSettingsChange({ key: "cpus", value: "6" })).toBeNull();
    expect(parseSettingsChange({ key: "cpus", value: 1.5 })).toBeNull();
    expect(parseSettingsChange({ key: "processingArea", value: 300 })).toBeNull();
    expect(parseSettingsChange({ key: "showUsage", value: 1 })).toBeNull();
    expect(parseSettingsChange({ key: "theme", value: "dark" })).toBeNull();
    expect(parseSettingsChange(null)).toBeNull();
    expect(parseSettingsChange("cpus")).toBeNull();
  });
});

describe("applyChange", () => {
  it("returns the snapshot with the change, and cuts the CPUs to 1 up to the number of cores", () => {
    expect(applyChange(snapshot, { key: "processingArea", value: 128 }).processingArea).toBe(128);
    expect(applyChange(snapshot, { key: "cpus", value: 6 }).cpus).toBe(6);
    expect(applyChange(snapshot, { key: "cpus", value: 99 }).cpus).toBe(8);
    expect(applyChange(snapshot, { key: "cpus", value: 0 }).cpus).toBe(1);
  });

  it("leaves the given snapshot alone", () => {
    applyChange(snapshot, { key: "showUsage", value: false });
    expect(snapshot.showUsage).toBe(true);
  });
});
