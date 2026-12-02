// The toolbar has to fit the minimum window width in every language. When it does not, the labels of its buttons collapse to
// icons one by one, the least important first (docs/design.md, Werkzeugleiste). The tooltip and the accessible name stay.

/** The collapsible buttons, in the order they lose their label. `run` is Cancel and Pause together. */
export const COLLAPSE_ORDER = ["cpus", "about", "help", "save", "open", "new", "run"] as const;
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
