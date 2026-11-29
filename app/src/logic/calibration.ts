// Darkframe, Flatfield and Reference Image: what the window knows about them and what the project file keeps
// (docs/stacking.md, "Darkframe und Flatfield" and "Referenzbild"). Talking to the backend is in ../calibration.ts.

import { t } from "../i18n";
import type { createSettings } from "./settings";

/** `CalibrationFile` of the backend (crates/session/src/calibration.rs). */
export interface CalibrationFile {
  name: string;
  width: number;
  height: number;
  channels: number;
}

/** `CalibrationInfo` of the backend: what is loaded. */
export interface CalibrationInfo {
  darkframe: CalibrationFile | null;
  flatfield: CalibrationFile | null;
  reference: CalibrationFile | null;
}

export type CalibrationKind = keyof CalibrationInfo;

/** The files they were loaded from: `settings.calibration`, the section `calibration` of the project file. */
export type CalibrationPaths = ReturnType<typeof createSettings>["calibration"];

export const emptyCalibration = (): CalibrationInfo => ({ darkframe: null, flatfield: null, reference: null });

/** The name of a kind as a row of the panel shows it. */
export const calibrationLabel = (kind: CalibrationKind): string => t(`calibration.kind.${kind}`);

/** The line under a row of the panel: the file and its size, or that nothing is loaded. */
export const fileText = (file: CalibrationFile | null): string =>
  file ? t("common.fileAndSize", { name: file.name, width: file.width, height: file.height }) : t("common.none");

/** The status bar after a file was loaded or taken out again. */
export const loadedText = (kind: CalibrationKind, file: CalibrationFile): string => t(`calibration.loaded.${kind}`, { name: file.name });
export const removedText = (kind: CalibrationKind): string => t(`calibration.removed.${kind}`);

const isStrings = (value: unknown): value is string[] => Array.isArray(value) && value.every((v) => typeof v === "string");

/** The section `calibration` of the project file; the paths as they were loaded. */
export function calibrationSection(paths: CalibrationPaths): CalibrationPaths {
  return { darkframe: [...paths.darkframe], flatfield: [...paths.flatfield], reference: paths.reference };
}

/** Reads the section back; anything that is not a list of paths (or a path) counts as nothing loaded. */
export function readCalibrationSection(section: unknown): CalibrationPaths {
  const value = typeof section === "object" && section !== null ? (section as Record<string, unknown>) : {};
  return {
    darkframe: isStrings(value.darkframe) ? [...value.darkframe] : [],
    flatfield: isStrings(value.flatfield) ? [...value.flatfield] : [],
    reference: typeof value.reference === "string" && value.reference !== "" ? value.reference : null,
  };
}

/** The paths that still have a file loaded behind them: the backend drops what does not fit another recording. */
export function pathsStillLoaded(paths: CalibrationPaths, info: CalibrationInfo): CalibrationPaths {
  return {
    darkframe: info.darkframe ? paths.darkframe : [],
    flatfield: info.flatfield ? paths.flatfield : [],
    reference: info.reference ? paths.reference : null,
  };
}

/**
 * Whether the image area shows the reference image instead of a frame: where the alignpoints are set (and seen again), and in
 * the Stack step until there is a stack (the measured disc of De-rotate images and the points lie on the reference image).
 */
export function showsReference(view: string, step: string, info: CalibrationInfo): boolean {
  if (!info.reference) return false;
  return view === "alignpoints" || (view === "stack" && step !== "stacked");
}
