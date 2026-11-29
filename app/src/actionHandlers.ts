// The table the computing modules plug their handlers into (actions.ts reads it). It has no imports of its own, so that align.ts and colour.ts can
// register while actions.ts is still loading: those modules and the ones actions.ts imports import each other.

import type { MessageKey } from "./i18n";

/** The names of the actions, as messages (`jobs.action.<id>`). */
export const actionLabelKeys = {
  setAlignpoints: "jobs.action.setAlignpoints",
  align: "jobs.action.align",
  limit: "jobs.action.limit",
  regionOfInterest: "jobs.action.regionOfInterest",
  scanFrames: "jobs.action.scanFrames",
  stack: "jobs.action.stack",
  saveImage: "jobs.action.saveImage",
  saveAligned: "jobs.action.saveAligned",
  saveIntegrated: "jobs.action.saveIntegrated",
  process: "jobs.action.process",
  doAll: "jobs.action.doAll",
  loadScheme: "jobs.action.loadScheme",
  saveScheme: "jobs.action.saveScheme",
  copyTo: "jobs.action.copyTo",
  loadTo: "jobs.action.loadTo",
  difference: "jobs.action.difference",
} as const satisfies Record<string, MessageKey>;

export type ActionId = keyof typeof actionLabelKeys;

export const handlers: Partial<Record<ActionId, () => void | Promise<void>>> = {};
