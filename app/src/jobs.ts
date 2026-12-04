// Long calculations: progress, time, Cancel and Pause in one place. A step of a later ticket calls
// `runJob("Align", async (job) => { ... job.progress(done, total, "Aligning frame: 4") ... return "Alignment finished" })`.

import { invoke } from "@tauri-apps/api/core";
import { t } from "./i18n";
import { derotationProblemText } from "./logic/derotation";
import { jobLabel } from "./logic/jobLabel";
import { timeLeft } from "./logic/workflow";
import { status } from "./state";

export interface JobContext {
  /** Progress of the running step; `action` replaces the text of the second status field. */
  progress(done: number, total: number, action?: string): void;
  /** True after Cancel; a job that polls this stops itself. */
  readonly cancelled: boolean;
}

// Align, Stack and the Wavelets step run in different commands of the backend, each with its own flags for Cancel and
// Pause; Save Aligned Video and Save Averaged Video share the flags of Stack.
const commands = (name: string) => {
  if (name === "Stack" || name === "Save Aligned Video" || name === "Save Averaged Video") {
    return { cancel: "cancel_stacking", pause: "pause_stacking" };
  }
  if (name === "Do All" || name === "Update Preview") return { cancel: "cancel_wavelet", pause: "pause_wavelet" };
  return { cancel: "cancel_processing", pause: "pause_processing" };
};

/** The text of an error from the backend: a rejected command gives a string, a thrown error its message. */
export const errorText = (error: unknown): string => derotationProblemText(error instanceof Error ? error.message : String(error));

/** A failure in the status bar: what failed, then the text of the error ("Align failed: …"). */
export const failureText = (what: string, error: unknown): string => t("common.failed", { what, error: errorText(error) });

let timer: number | undefined;
let startedAt = 0;
let pausedAt: number | null = null;
let pausedTotal = 0;

function tick() {
  const now = performance.now();
  const paused = pausedTotal + (pausedAt === null ? 0 : now - pausedAt);
  status.timeUsed = (now - startedAt - paused) / 1000;
  status.timeLeft = timeLeft(status.timeUsed, status.progress);
}

/** Runs one calculation. Only one at a time; the returned text is the result shown in the status bar. */
export async function runJob(name: string, job: (context: JobContext) => Promise<string | void>): Promise<void> {
  if (status.busy) return;
  const busy = { name, paused: false, cancelled: false };
  status.busy = busy;
  status.progress = 0;
  status.action = "";
  status.result = "";
  startedAt = performance.now();
  pausedAt = null;
  pausedTotal = 0;
  tick();
  timer = window.setInterval(tick, 250);
  try {
    const result = await job({
      progress(done, total, action) {
        status.progress = total > 0 ? Math.min(1, done / total) : 0;
        if (action !== undefined) status.action = action;
      },
      get cancelled() {
        return busy.cancelled;
      },
    });
    status.result = busy.cancelled ? t("jobs.cancelled") : (result ?? "");
  } catch (e) {
    if (busy.cancelled) status.result = t("jobs.cancelled");
    else status.result = status.failure = failureText(jobLabel(name), e);
  } finally {
    window.clearInterval(timer);
    // The bar only runs during a calculation: it is empty again after a finished, cancelled or failed one.
    status.progress = 0;
    tick();
    status.busy = null;
  }
}

/** Cancel in the toolbar. The backend commands stop the calculation that runs in Rust. */
export async function cancelJob() {
  const busy = status.busy;
  if (!busy) return;
  busy.cancelled = true;
  if (busy.paused) resume(busy);
  await invoke(commands(busy.name).cancel).catch(() => undefined);
}

function resume(busy: { paused: boolean }) {
  busy.paused = false;
  if (pausedAt !== null) pausedTotal += performance.now() - pausedAt;
  pausedAt = null;
}

/** Pause in the toolbar; the button reads Resume while paused. */
export async function togglePause() {
  const busy = status.busy;
  if (!busy) return;
  if (busy.paused) {
    resume(busy);
  } else {
    busy.paused = true;
    pausedAt = performance.now();
  }
  await invoke(commands(busy.name).pause, { paused: busy.paused }).catch(() => undefined);
}

