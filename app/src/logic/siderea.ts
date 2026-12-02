// Send to Siderea (PLANETS-36): the setting, and the status text after Save Image. The pictures themselves are written by the backend
// (`planets-io`, module `mirror`).

import { t } from "../i18n";

/** What became of the send, as `save_image_as` reports it (`SendOutcome` of the session). */
export type SendOutcome = { status: "sent"; folder: string } | { status: "unavailable" } | { status: "failed"; reason: string };

/** What `save_image_as` answers: the file that was written and, if it was to be sent on, what became of that. */
export interface SavedImage {
  path: string;
  sent: SendOutcome | null;
}

/** The setting is kept in localStorage like the other app settings. */
export const SEND_KEY = "sp-send-to-siderea";

/** The remembered setting; off for nothing stored. */
export const parseSend = (raw: string | null): boolean => raw === "on";

/** Whether Save Image sends: the Mac only, the checkbox is on, and the folder exists. */
export const sendsToSiderea = (mac: boolean, on: boolean, available: boolean): boolean => mac && on && available;

/** The status bar after Save Image: the file, and how the send went when there was one. */
export function savedText(name: string, sent: SendOutcome | null): string {
  if (!sent) return t("save.status.saved", { name });
  if (sent.status === "sent") return t("save.status.savedSent", { name });
  const reason = sent.status === "unavailable" ? t("save.siderea.missing") : sent.reason;
  return t("save.status.savedNotSent", { name, reason });
}
