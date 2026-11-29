// Numbers, sizes and dates in the language of the interface (Intl), so that German has its decimal comma. Everything the user reads
// goes through here; the numbers inside SVG paths, CSS values and file formats stay plain `toFixed`.

import { language } from "./index";

const cache = new Map<string, Intl.NumberFormat>();

function numberFormat(decimals: number, min: number): Intl.NumberFormat {
  const key = `${language.value}/${min}/${decimals}`;
  let format = cache.get(key);
  if (!format) {
    format = new Intl.NumberFormat(language.value, { minimumFractionDigits: min, maximumFractionDigits: decimals, useGrouping: false });
    cache.set(key, format);
  }
  return format;
}

/** A number with exactly `decimals` decimals: "1.50" in English, "1,50" in German. */
export const decimalText = (value: number, decimals: number): string => numberFormat(decimals, decimals).format(value);

/** A number with at most `decimals` decimals, none that are zero at the end: 2 and 2.5, not 2.00 and 2.50. */
export const looseDecimalText = (value: number, decimals: number): string => numberFormat(decimals, 0).format(value);

/** The character that separates the decimals in the current language: "." or ",". */
export const decimalSeparator = (): string => new Intl.NumberFormat(language.value).formatToParts(1.1).find((p) => p.type === "decimal")?.value ?? ".";

/** A whole number with the thousands separators of the language: "12,345" or "12.345". */
export const wholeText = (value: number): string => new Intl.NumberFormat(language.value).format(Math.round(value));

/** A date and time of an instant in seconds since 1970, in the time zone of this computer. */
export function dateTimeText(seconds: number): string {
  return new Intl.DateTimeFormat(language.value, { dateStyle: "medium", timeStyle: "medium" }).format(new Date(seconds * 1000));
}

/** A date of an instant in seconds since 1970, in the time zone of this computer. */
export function dateText(seconds: number): string {
  return new Intl.DateTimeFormat(language.value, { dateStyle: "medium" }).format(new Date(seconds * 1000));
}
