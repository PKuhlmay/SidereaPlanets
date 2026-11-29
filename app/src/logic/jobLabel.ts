// The name of a calculation as the window title and the messages show it. A job is started under an English identifier (`runJob("Align", ...)`,
// which also picks the backend commands of Cancel and Pause); the identifiers of the known jobs have a message, any other name is shown as it is.

import { t, type MessageKey } from "../i18n";

const JOB_NAMES: Record<string, MessageKey> = {
  "Set Alignpoints": "jobs.name.setAlignpoints",
  Align: "jobs.name.align",
  "Keep Best Frames": "jobs.name.limit",
  Stack: "jobs.name.stack",
  "Do All": "jobs.name.doAll",
  "Update Preview": "jobs.name.updatePreview",
  "Save Aligned Video": "jobs.name.saveAligned",
  "Save Averaged Video": "jobs.name.saveIntegrated",
};

/** The translated name of a job; names that are not identifiers of a known job come back unchanged. */
export function jobLabel(name: string): string {
  const key = JOB_NAMES[name];
  return key ? t(key) : name;
}
