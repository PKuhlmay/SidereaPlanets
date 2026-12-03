// The toolbar has to fit the minimum window width in every language. When it does not, the labels of its buttons collapse to
// icons one by one, the least important first (docs/design.md, Werkzeugleiste). The tooltip and the accessible name stay.

/** The collapsible buttons, in the order they lose their label. `window` is New Window, `run` is Cancel and Pause together. */
export const COLLAPSE_ORDER = ["cpus", "window", "about", "help", "save", "open", "new", "run"] as const;
export type CollapseItem = (typeof COLLAPSE_ORDER)[number];

/** Whether `item` shows only its icon at `level` (the number of items collapsed so far; 0 = every label shown). */
export const isCollapsed = (item: CollapseItem, level: number): boolean => COLLAPSE_ORDER.indexOf(item) < level;

/**
 * The lowest level at which the toolbar fits. `fits` applies a level, lets the layout settle and reports whether nothing
 * overflows. When even the highest level does not fit, that level stays (there is nothing left to collapse).
 */
export async function fitLevel(fits: (level: number) => Promise<boolean>): Promise<number> {
  for (let level = 0; level < COLLAPSE_ORDER.length; level++) {
    if (await fits(level)) return level;
  }
  return COLLAPSE_ORDER.length;
}

/**
 * A fit that can be started again at any time (the window resizes, a text changes while a measurement is still settling).
 * Only the newest run commits its level: an older run that is still measuring reports "fits" at once, so it ends without
 * touching the result. `fits` applies a level, lets the layout settle and reports whether nothing overflows.
 */
export function createFitRunner(fits: (level: number) => Promise<boolean>, commit: (level: number) => void): () => Promise<void> {
  let latest = 0;
  return async () => {
    const run = ++latest;
    const level = await fitLevel(async (candidate) => (await fits(candidate)) || run !== latest);
    if (run === latest) commit(level);
  };
}
