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

/**
 * Whether the result field of the status bar shows a failure. `failure` is the last text that reported one; a later result
 * replaces it, and an empty field shows nothing.
 */
export function showsFailure(result: string, failure: string): boolean {
  return result !== "" && result === failure;
}
