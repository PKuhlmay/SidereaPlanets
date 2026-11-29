// The main window's side of the Settings window (settingsWindow.ts): it applies the changes the window sends and answers with the
// state of all settings, on request and after every change, wherever it came from (the window, a project, the toolbar on another run).

import { emit, listen } from "@tauri-apps/api/event";
import { watch } from "vue";
import { cpu } from "./compute";
import {
  parseSettingsChange,
  SETTINGS_CHANGE_EVENT,
  SETTINGS_REQUEST_EVENT,
  SETTINGS_STATE_EVENT,
  type SettingsChange,
  type SettingsSnapshot,
} from "./logic/settingsSync";
import type { ProcessingArea } from "./logic/settings";
import { resourceSettings } from "./resource";
import { settings } from "./state";
import { updates } from "./updater";

function snapshot(): SettingsSnapshot {
  return {
    cpus: settings.cpus,
    maxCpus: cpu.max,
    processingArea: settings.menu.processingArea,
    advancedControls: settings.menu.advancedControls,
    showUsage: resourceSettings.shown,
    autoUpdates: updates.state.auto,
  };
}

function apply(change: SettingsChange): void {
  switch (change.key) {
    case "cpus":
      settings.cpus = Math.min(Math.max(1, change.value), cpu.max);
      break;
    case "processingArea":
      settings.menu.processingArea = change.value as ProcessingArea;
      break;
    case "advancedControls":
      settings.menu.advancedControls = change.value;
      break;
    case "showUsage":
      resourceSettings.shown = change.value;
      break;
    case "autoUpdates":
      updates.setAuto(change.value);
      break;
  }
}

/** Starts listening to the Settings window and keeps it informed. Call once, inside the Tauri window. */
export function startSettingsBridge(): void {
  const send = () => void emit(SETTINGS_STATE_EVENT, snapshot()).catch(() => undefined);
  void listen(SETTINGS_CHANGE_EVENT, ({ payload }) => {
    const change = parseSettingsChange(payload);
    if (change) apply(change);
  });
  void listen(SETTINGS_REQUEST_EVENT, send);
  watch(() => JSON.stringify(snapshot()), send);
}
