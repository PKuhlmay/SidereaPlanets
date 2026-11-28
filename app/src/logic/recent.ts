// Recent recordings: the files opened last, newest first.

export const MAX_RECENT = 10;

/** Moves `paths` to the front; the same selection is not listed twice. */
export function pushRecent(list: string[][], paths: string[]): string[][] {
  const same = (a: string[]) => a.length === paths.length && a.every((p, i) => p === paths[i]);
  return [paths, ...list.filter((entry) => !same(entry))].slice(0, MAX_RECENT);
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
  return paths.length > 1 ? `${fileName(first)} (+${paths.length - 1})` : fileName(first);
}
