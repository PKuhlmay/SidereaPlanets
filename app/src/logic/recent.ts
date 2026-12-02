// Recent recordings: the files opened last, newest first.

import { t } from "../i18n";

export const MAX_RECENT = 10;

/** Whether two entries are the same selection: the same files in the same order. */
const sameEntry = (a: string[], b: string[]) => a.length === b.length && a.every((p, i) => p === b[i]);

/** Moves `paths` to the front; the same selection is not listed twice. */
export function pushRecent(list: string[][], paths: string[]): string[][] {
  return [paths, ...list.filter((entry) => !sameEntry(entry, paths))].slice(0, MAX_RECENT);
}

/** The list without the entry that has exactly these paths; the files themselves are not touched. */
export function removeRecent(list: string[][], paths: string[]): string[][] {
  return list.filter((entry) => !sameEntry(entry, paths));
}

/** Which entry takes the focus after the entry at `index` was removed; `length` is the length of the list afterwards. */
export function focusAfterRemoval(index: number, length: number): number | null {
  return length === 0 ? null : Math.min(index, length - 1);
}

export function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

/** The paths in the order the backend reads an image series: natural order, so that `frame2` comes before `frame10`. */
export function naturalSortPaths(paths: string[]): string[] {
  return [...paths].sort(naturalCompare);
}

/** The file that names a recording: the first one of an image series after sorting, not the one that was picked first. */
export function firstFile(paths: string[]): string {
  return naturalSortPaths(paths)[0] ?? "";
}

/** Runs of digits and of other characters. */
function chunks(text: string): string[] {
  return text.match(/\d+|\D+/g) ?? [];
}

/** Mirrors `natural_cmp` of crates/io/src/images.rs: digit runs compare by value, text ignores case. */
function naturalCompare(a: string, b: string): number {
  const ca = chunks(a);
  const cb = chunks(b);
  for (let i = 0; i < Math.min(ca.length, cb.length); i++) {
    const x = ca[i];
    const y = cb[i];
    let order: number;
    if (/^\d/.test(x) && /^\d/.test(y)) {
      const xt = x.replace(/^0+/, "");
      const yt = y.replace(/^0+/, "");
      // Same value: the run with fewer leading zeros comes first.
      order = xt.length - yt.length || compareCodePoints(xt, yt) || x.length - y.length;
    } else {
      order = compareCodePoints(x.toLowerCase(), y.toLowerCase());
    }
    if (order !== 0) return order;
  }
  return ca.length - cb.length || compareCodePoints(a, b);
}

function compareCodePoints(a: string, b: string): number {
  return a < b ? -1 : a > b ? 1 : 0;
}

/** Menu text: the file name, plus the number of further files for a still-frame sequence. */
export function recentLabel(paths: string[]): string {
  const first = firstFile(paths);
  return paths.length > 1 ? t("recording.recent.more", { name: fileName(first), count: paths.length - 1 }) : fileName(first);
}

/** The longest folder the menu shows; a longer one loses its middle. */
const MAX_FOLDER = 60;
const FOLDER_HEAD = 24;

/** The folder of a file, without the file name; empty for a bare name. */
function folderOf(path: string): string {
  const cut = Math.max(path.lastIndexOf("/"), path.lastIndexOf("\\"));
  return cut > 0 ? path.slice(0, cut) : "";
}

/**
 * Menu text of Open Recent in the menu bar: the name and, after a dash, the folder of the file, so that the path can be
 * read although a native menu item has no tooltip. A long folder keeps its start and its end.
 */
export function recentMenuLabel(paths: string[]): string {
  const folder = folderOf(firstFile(paths));
  if (!folder) return recentLabel(paths);
  const shown = folder.length > MAX_FOLDER ? `${folder.slice(0, FOLDER_HEAD)}…${folder.slice(-(MAX_FOLDER - FOLDER_HEAD - 1))}` : folder;
  return t("recording.recent.withFolder", { label: recentLabel(paths), folder: shown });
}
