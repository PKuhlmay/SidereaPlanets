// Texts with a number in them.

import { t } from "../i18n";

/** "1 frame", "10 frames". */
export function framesText(count: number): string {
  return t("common.frames", { count });
}

/** The status bar after Save Aligned Video and Save Averaged Video. */
export function savedVideoText(name: string, frames: number): string {
  return t("common.savedVideo", { name, frames: framesText(frames) });
}
