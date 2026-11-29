// Number fields: parsing, formatting and stepping (docs/design.md, "Zahlenfeld").

import { decimalText } from "../i18n/format";

/** Formats with a fixed number of decimals and the decimal separator of the language: "0.50" or "0,50". */
export function formatNumber(value: number, decimals: number): string {
  return decimalText(value, decimals);
}

/** Reads what the user typed, with a point or a comma as the decimal separator in every language; null for anything that is not a number. */
export function parseNumber(text: string): number | null {
  const trimmed = text.trim().replace(",", ".");
  if (!/^[+-]?(\d+\.?\d*|\.\d+)$/.test(trimmed)) return null;
  return Number(trimmed);
}

export function clampNumber(value: number, min?: number, max?: number): number {
  let v = value;
  if (min !== undefined) v = Math.max(min, v);
  if (max !== undefined) v = Math.min(max, v);
  return v;
}

/** One click on an arrow key: moves by `step` and rounds to the shown decimals so 0.1 + 0.2 stays 0.3. */
export function stepNumber(value: number, direction: 1 | -1, step: number, decimals: number, min?: number, max?: number): number {
  return clampNumber(Number((value + direction * step).toFixed(decimals)), min, max);
}

/** A typed value as a whole number of at least `min`, for the backend commands that take u32 or usize. */
export function wholeNumber(value: number, min: number): number {
  return Number.isFinite(value) ? Math.max(min, Math.round(value)) : min;
}
