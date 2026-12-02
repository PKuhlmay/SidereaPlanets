// Step logic of the window: the seven steps of the step bar, which one is done, possible or locked, which one opens
// next, and the texts that go with them (docs/design.md, "Schrittleiste", "Schrittpanel" and "Zustände").

import { t, type MessageKey } from "../i18n";
import { jobLabel } from "./jobLabel";
import { framesText } from "./text";

/** How far the calculation has come: the results that exist. */
export type Step = "empty" | "loaded" | "points" | "aligned" | "limited" | "stacked";

/** The seven steps of the step bar; the left panel shows one of them. */
export type ViewStep = "open" | "alignpoints" | "align" | "limit" | "stack" | "wavelets" | "save";

const rank: Record<Step, number> = { empty: -1, loaded: 0, points: 1, aligned: 2, limited: 3, stacked: 4 };

export const atLeast = (step: Step, min: Step): boolean => rank[step] >= rank[min];

/** One step of the bar: the keys of its texts (translate them with `stepInfo`, `stepLabel`). */
export interface StepDef {
  id: ViewStep;
  /** Name in the step bar and in the panel header. */
  labelKey: MessageKey;
  /** Label of the action button. */
  actionKey: MessageKey;
  /** Label of the button of the step when it is done: running it again. */
  againKey: MessageKey;
  /** The sentence under the name in the panel header. */
  sentenceKey: MessageKey;
  /** What the step is, for the tooltip of its pill (docs/design.md, "Texte und Schreibweise"). */
  explanationKey: MessageKey;
  /** What the action button does, for its tooltip. */
  actionExplanationKey: MessageKey;
}

/** The texts of a step in the current language. */
export interface StepInfo {
  id: ViewStep;
  /** Name in the step bar and in the panel header. */
  label: string;
  /** Label of the action button. */
  action: string;
  /** The sentence under the name in the panel header. */
  sentence: string;
  /** What the step is, for the tooltip of its pill. */
  explanation: string;
  /** What the action button does, for its tooltip. */
  actionExplanation: string;
}

const defineStep = (id: ViewStep): StepDef => ({
  id,
  labelKey: `steps.label.${id}`,
  actionKey: `steps.info.${id}.action`,
  againKey: `steps.info.${id}.again`,
  sentenceKey: `steps.info.${id}.sentence`,
  explanationKey: `steps.info.${id}.explanation`,
  actionExplanationKey: `steps.info.${id}.actionTip`,
});

export const viewSteps: StepDef[] = (["open", "alignpoints", "align", "limit", "stack", "wavelets", "save"] as const).map(defineStep);

const stepDef = (id: ViewStep): StepDef => viewSteps.find((s) => s.id === id) ?? viewSteps[0];

/** The texts of a step in the current language (read inside a `computed` or a template, they follow a language switch). */
export function stepInfo(id: ViewStep): StepInfo {
  const def = stepDef(id);
  return {
    id: def.id,
    label: t(def.labelKey),
    action: t(def.actionKey),
    sentence: t(def.sentenceKey),
    explanation: t(def.explanationKey),
    actionExplanation: t(def.actionExplanationKey),
  };
}

/** The name of a step in the step bar, in the current language. */
export const stepLabel = (id: ViewStep): string => t(stepDef(id).labelKey);

export const stepNumber = (id: ViewStep): number => viewSteps.findIndex((s) => s.id === id) + 1;

/** The label of the button of a done step: running it again. */
export const againLabel = (id: ViewStep): string => t(stepDef(id).againKey);

/** The step after `id` in the bar, or null after Save. */
export function stepAfter(id: ViewStep): ViewStep | null {
  return viewSteps[stepNumber(id)]?.id ?? null;
}

/** The step before `id` in the bar, or null before Open. */
export function stepBefore(id: ViewStep): ViewStep | null {
  const index = stepNumber(id) - 2;
  return index >= 0 ? viewSteps[index].id : null;
}

/**
 * Everything the step states depend on. `waveletsDone`: the result of Do All matches the stack and the current
 * wavelet values. `saved`: Save image wrote the sharpened image since then.
 */
export interface Progress {
  step: Step;
  waveletsDone: boolean;
  saved: boolean;
}

export type StepStatus = "done" | "possible" | "locked";

export interface StepState {
  status: StepStatus;
  /** Tooltip of a locked pill: the step that is missing. Empty otherwise. */
  hint: string;
}

/** Whether each step's result exists (Wavelets and Save only count with a stack). */
function doneMap(p: Progress): Record<ViewStep, boolean> {
  const stacked = atLeast(p.step, "stacked");
  const wavelets = stacked && p.waveletsDone;
  return {
    open: atLeast(p.step, "loaded"),
    alignpoints: atLeast(p.step, "points"),
    align: atLeast(p.step, "aligned"),
    limit: atLeast(p.step, "limited"),
    stack: stacked,
    wavelets,
    save: wavelets && p.saved,
  };
}

/** The step a step needs before it can run. Save needs only Stack: Save image runs a pending Do All itself. */
const requires: Record<ViewStep, Step> = {
  open: "empty",
  alignpoints: "loaded",
  align: "points",
  limit: "aligned",
  stack: "limited",
  wavelets: "stacked",
  save: "stacked",
};

/** The step that opens next: the first one that is not done; Save once everything is done. */
export function nextOpenStep(p: Progress): ViewStep {
  const done = doneMap(p);
  return viewSteps.find((s) => !done[s.id])?.id ?? "save";
}

/** The tooltip of a locked pill names the next open step's action ("Run Align first"). */
function lockHint(p: Progress): string {
  const next = nextOpenStep(p);
  return next === "open" ? t("steps.lock.open") : t("steps.lock.run", { action: t(stepDef(next).actionKey) });
}

export function stepState(id: ViewStep, p: Progress): StepState {
  if (doneMap(p)[id]) return { status: "done", hint: "" };
  if (atLeast(p.step, requires[id])) return { status: "possible", hint: "" };
  return { status: "locked", hint: lockHint(p) };
}

export function stepStates(p: Progress): Record<ViewStep, StepState> {
  return Object.fromEntries(viewSteps.map((s) => [s.id, stepState(s.id, p)])) as Record<ViewStep, StepState>;
}

/**
 * Whether running a done step again throws away results of later steps (the hint under "‹Action› again"). Do All
 * and Save image build nothing that a later step depends on.
 */
export function againDiscards(id: ViewStep, p: Progress): boolean {
  if (id === "wavelets" || id === "save") return false;
  const done = doneMap(p);
  return viewSteps.slice(stepNumber(id)).some((s) => done[s.id]);
}

/** What the image area shows in a step: the current frame, the stack, or the sharpened stack. */
export type ImageKind = "frame" | "stack" | "wavelet";

/** The steps that show the frame bar under the image: they work on single frames. */
export const frameBarSteps: readonly ViewStep[] = ["alignpoints", "align", "limit"];

export function imageKind(view: ViewStep): ImageKind {
  if (view === "stack") return "stack";
  if (view === "wavelets" || view === "save") return "wavelet";
  return "frame";
}

/** The image the image area shows. The stack and the processed image exist once their steps are built. */
export function pickImage<T>(
  view: ViewStep,
  step: Step,
  before: boolean,
  images: { frame: T | null; stack: T | null; processed: T | null },
): T | null {
  const kind = imageKind(view);
  if (kind === "frame") return images.frame;
  // Until the stack is made, the Stack step shows the current frame.
  if (kind === "stack") return step === "stacked" ? (images.stack ?? images.frame) : images.frame;
  return before ? images.stack : (images.processed ?? images.stack);
}

/** The chip at the top left of the image area: what the image shows. */
export function imageCaption(
  view: ViewStep,
  step: Step,
  before: boolean,
  data: { frame: number; frameCount: number; stackSize: number | null; processed: boolean },
): string {
  const kind = imageKind(view);
  const stacked = step === "stacked" && data.stackSize !== null;
  if (kind === "frame" || !stacked) return t("steps.caption.frame", { frame: data.frame + 1, total: data.frameCount });
  if (kind === "wavelet" && data.processed && !before) return t("steps.caption.sharpened");
  return t("steps.caption.stack", { count: data.stackSize ?? 0 });
}

/** What the results of the steps are made of. */
export interface ResultData {
  fileName: string;
  frameCount: number;
  alignpoints: number;
  /** Number of frames Align rated. */
  rated: number;
  kept: number;
  stackSize: number | null;
  stackWidth: number;
  stackHeight: number;
  savedName: string;
}

/** The result of a step (result line of the next step, tooltip of a done pill, foot of a re-opened step). */
export function stepResult(id: ViewStep, d: ResultData): string {
  switch (id) {
    case "open":
      return t("steps.result.open", { name: d.fileName, frames: framesText(d.frameCount) });
    case "alignpoints":
      return t("steps.result.alignpoints", { count: d.alignpoints });
    case "align":
      return t("steps.result.align", { frames: framesText(d.rated) });
    case "limit":
      return t("steps.result.limit", { kept: d.kept, count: d.frameCount });
    case "stack":
      return t("steps.result.stack", { frames: framesText(d.stackSize ?? 0), width: d.stackWidth, height: d.stackHeight });
    case "wavelets":
      return t("steps.result.wavelets");
    case "save":
      return d.savedName;
  }
}

export function windowTitle(fileName: string, busy: { name: string; progress: number } | null): string {
  const app = t("common.siderea");
  // The name stays while a calculation runs: with several windows open it tells them apart.
  const named = fileName ? `${app} — ${fileName}` : app;
  if (busy) return `${named} · ${jobLabel(busy.name)} ${Math.round(busy.progress * 100)}%`;
  return named;
}

/** "00:01:05" for 65 seconds. */
export function formatDuration(seconds: number): string {
  const total = Math.max(0, Math.round(seconds));
  const part = (n: number) => String(n).padStart(2, "0");
  return `${part(Math.floor(total / 3600))}:${part(Math.floor((total % 3600) / 60))}:${part(total % 60)}`;
}

/** Remaining time from the elapsed time and the progress (0..1); unknown at the very start. */
export function timeLeft(elapsedSeconds: number, progress: number): number {
  if (progress <= 0) return 0;
  return (elapsedSeconds * (1 - progress)) / progress;
}
/** Whether the calculation running now (its `runJob` name, null when idle) is the action of this step's panel. */
export function stepRunning(id: ViewStep, job: string | null): boolean {
  return job !== null && STEP_JOBS[id] === job;
}

/** The `runJob` name of each step's main action (align.ts, stack.ts, wavelet.ts); Open and Save run no job. */
const STEP_JOBS: Partial<Record<ViewStep, string>> = {
  alignpoints: "Set Alignpoints",
  align: "Align",
  limit: "Keep Best Frames",
  stack: "Stack",
  wavelets: "Do All",
};
