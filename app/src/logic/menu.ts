import { t } from "../i18n";

/**
 * The classes of the button that opens a menu (MenuButton.vue): borderless in the toolbar, `plain` as a standard button
 * and `filled` as the action of a step panel. All of them carry the arrow, so that a button that opens a list of
 * choices looks like one (Save image in the Stack and Save steps).
 */
export function openerClass(kind: { plain?: boolean; filled?: boolean }): string {
  if (kind.filled) return "next caret";
  return kind.plain ? "caret" : "ghost caret";
}

/** One check mark of the Show menu; `available` is false for the ones that change nothing on screen yet. */
export interface ShowItem {
  title: string;
  /** The setting behind the check mark, in `settings.align`, `settings.stack` or `settings.wavelet`. */
  key: string;
  available: boolean;
}

const item = (title: string, key: string, available = true): ShowItem => ({ title, key, available });

/**
 * The entries of the Show menu at the top right of the image, per kind of image, in menu order. The ones
 * without an effect are dimmed under "Not available yet" at the end of the menu.
 */
export function showItems(kind: "frame" | "stack" | "wavelet"): ShowItem[] {
  if (kind === "stack") {
    return [
      item(t("menu.show.fullImage"), "showFullImage", false),
      item(t("menu.show.alignpoints"), "showAlignSections"),
      item(t("menu.show.stackGraph"), "showStackgraph", false),
      item(t("menu.show.stackList"), "showStacklist", false),
    ];
  }
  if (kind === "wavelet") {
    return [
      item(t("menu.show.fullImage"), "showFullImage", false),
      item(t("menu.show.alignpoints"), "showAlignpoints"),
      item(t("menu.show.previewArea"), "showProcessingArea"),
    ];
  }
  return [
    item(t("menu.show.fullImage"), "showFullImage", false),
    item(t("menu.show.region"), "showRoi"),
    item(t("menu.show.alignpoints"), "showAlignpoints"),
    item(t("menu.show.alignData"), "showAligndata", false),
    item(t("menu.show.frameList"), "showFramelist"),
    item(t("menu.show.qualityGraph"), "showRegistrationgraph"),
    item(t("menu.show.prefilter"), "showPrefilter", false),
  ];
}

/** One check mark of the native menu View > Show Image. */
export interface ShowEntry {
  key: string;
  title: string;
  checked: boolean;
  enabled: boolean;
}

/** The entries of View > Show Image for the image on screen; none while the image area has no Show menu. */
export function showEntries(
  kind: "frame" | "stack" | "wavelet",
  values: Record<string, boolean>,
  context: { visible: boolean; hasRoi: boolean },
): ShowEntry[] {
  if (!context.visible) return [];
  return showItems(kind)
    .filter((item) => item.available)
    .map((item) => ({
      key: item.key,
      title: item.title,
      checked: values[item.key] === true,
      // Show Region needs a region, as the check box in the image area does.
      enabled: item.key !== "showRoi" || context.hasRoi,
    }));
}

/** Attribute of an element inside a menu that closes itself on Escape, so that the menu around it stays open. */
export const OWNS_ESCAPE = "data-owns-escape";

/** Whether an Escape that starts at `target` belongs to a menu inside the open one (the context menu of a recent entry). */
export function ownsEscape(target: { closest(selector: string): unknown } | null): boolean {
  return target?.closest(`[${OWNS_ESCAPE}]`) != null;
}
