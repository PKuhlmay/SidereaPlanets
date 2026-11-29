// The Settings window (Mac, Cmd+,) is a window of its own with its own copy of the page state. It sends every change to the main
// window, which owns the settings, and the main window answers with the state of all of them. The three events and the shape of
// the messages are here; the listeners are in settingsBridge.ts (main window) and SettingsApp.vue (Settings window).

import { clampCpus } from "./cpus";
import { PROCESSING_AREAS } from "./settings";

/** Settings window to main window: one setting changed. */
export const SETTINGS_CHANGE_EVENT = "settings-change";
/** Settings window to main window: send the state (the window has just opened). */
export const SETTINGS_REQUEST_EVENT = "settings-request";
/** Main window to Settings window: the state of all settings, after every change. */
export const SETTINGS_STATE_EVENT = "settings-state";

/** The settings the window shows. */
export interface SettingsSnapshot {
  cpus: number;
  /** The number of logical cores: the upper end of CPUs. */
  maxCpus: number;
  processingArea: number;
  advancedControls: boolean;
  showUsage: boolean;
  autoUpdates: boolean;
}

export type SettingsChange =
  | { key: "cpus"; value: number }
  | { key: "processingArea"; value: number }
  | { key: "advancedControls" | "showUsage" | "autoUpdates"; value: boolean };

/** A change from the event payload, or null when it is not one this app knows (wrong key, wrong kind of value, a size that is no Preview Area). */
export function parseSettingsChange(payload: unknown): SettingsChange | null {
  if (typeof payload !== "object" || payload === null) return null;
  const { key, value } = payload as { key?: unknown; value?: unknown };
  switch (key) {
    case "cpus":
      return typeof value === "number" && Number.isInteger(value) ? { key, value } : null;
    case "processingArea":
      return typeof value === "number" && (PROCESSING_AREAS as readonly number[]).includes(value) ? { key, value } : null;
    case "advancedControls":
    case "showUsage":
    case "autoUpdates":
      return typeof value === "boolean" ? { key, value } : null;
    default:
      return null;
  }
}

/** The snapshot with one change; CPUs is cut to 1 up to the number of cores. */
export function applyChange(snapshot: SettingsSnapshot, change: SettingsChange): SettingsSnapshot {
  return change.key === "cpus"
    ? { ...snapshot, cpus: clampCpus(change.value, snapshot.maxCpus) }
    : { ...snapshot, [change.key]: change.value };
}
