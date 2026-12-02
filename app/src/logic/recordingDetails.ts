// What the step Open says about a loaded recording: the rows of the file info, with tooltips on the technical labels.

import { t } from "../i18n";
import { decimalText } from "../i18n/format";
import type { RecordingInfo } from "../state";
import { fileName, naturalSortPaths } from "./recent";

export interface RecordingRow {
  label: string;
  value: string;
}

/** "25 fps", "29.97 fps": up to two decimals, none for whole numbers. */
export const formatRate = (fps: number): string => t("recording.row.rate", { value: Number.isInteger(fps) ? String(fps) : decimalText(fps, 2) });

/** The rows of the file info; codec, frame rate, observer, instrument and telescope only where the file has them. */
export function recordingRows(info: RecordingInfo): RecordingRow[] {
  const rows: RecordingRow[] = [{ label: t("recording.row.format"), value: info.format }];
  if (info.codec) rows.push({ label: t("recording.row.codec"), value: info.codec });
  rows.push({ label: t("recording.row.size"), value: `${info.width}×${info.height}` });
  rows.push({ label: t("recording.row.bitDepth"), value: t("recording.row.bitDepthValue", { depth: info.bitDepth }) });
  rows.push({ label: t("recording.row.frames"), value: String(info.frameCount) });
  rows.push({ label: t("recording.row.color"), value: info.color });
  if (info.fps !== null) rows.push({ label: t("recording.row.frameRate"), value: formatRate(info.fps) });
  const extra: [string, string | null][] = [
    [t("recording.row.observer"), info.observer],
    [t("recording.row.instrument"), info.instrument],
    [t("recording.row.telescope"), info.telescope],
  ];
  for (const [label, value] of extra) if (value) rows.push({ label, value });
  return rows;
}

/** The tooltip of a row label that needs one; the label is the one `recordingRows` gave, in the language of the window. */
export function rowExplanation(label: string): string | undefined {
  if (label === t("recording.row.codec")) return t("recording.row.codecTip");
  if (label === t("recording.row.bitDepth")) return t("recording.row.bitDepthTip");
  return undefined;
}

/** The file names of several videos opened together, in the order they play; empty otherwise. */
export function videoParts(info: RecordingInfo, paths: string[]): string[] {
  if (paths.length < 2 || (info.format !== "AVI" && info.format !== "SER")) return [];
  return naturalSortPaths(paths).map(fileName);
}
