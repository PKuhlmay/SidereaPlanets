import { describe, expect, it } from "vitest";
import { openerClass, ownsEscape, showEntries, showItems } from "./menu";

describe("openerClass", () => {
  it("gives every opener of a menu the arrow, whatever kind of button it is", () => {
    expect(openerClass({})).toBe("ghost caret");
    expect(openerClass({ plain: true })).toBe("caret");
    expect(openerClass({ plain: true, filled: true })).toBe("next caret");
  });
});

describe("showItems (Show menu at the top right of the image)", () => {
  const titles = (kind: Parameters<typeof showItems>[0], available: boolean) =>
    showItems(kind)
      .filter((item) => item.available === available)
      .map((item) => item.title);

  it("names the entries of the frame steps with clear words and keeps the ones that work at the top", () => {
    expect(titles("frame", true)).toEqual(["Show Region", "Show Alignpoints", "Show Frame List", "Show Quality Graph"]);
    expect(titles("frame", false)).toEqual(["Show Full Image", "Show Align Data", "Show Prefilter"]);
  });

  it("offers the card of the alignpoints in the Stack step and locks the graph and the list", () => {
    expect(titles("stack", true)).toEqual(["Show Alignpoints"]);
    expect(titles("stack", false)).toEqual(["Show Full Image", "Show Stack Graph", "Show Stack List"]);
  });

  it("calls the processing area of the Wavelets and Save steps the preview area", () => {
    expect(titles("wavelet", true)).toEqual(["Show Alignpoints", "Show Preview Area"]);
    expect(titles("wavelet", false)).toEqual(["Show Full Image"]);
  });
});

describe("showEntries (View > Show Image in the menu bar)", () => {
  const shown = { visible: true, hasRoi: true };

  it("lists the entries that work for the kind of image, with their check marks", () => {
    const entries = showEntries("frame", { showRoi: true, showAlignpoints: false, showFramelist: true }, shown);
    expect(entries.map((e) => [e.key, e.title, e.checked])).toEqual([
      ["showRoi", "Show Region", true],
      ["showAlignpoints", "Show Alignpoints", false],
      ["showFramelist", "Show Frame List", true],
      ["showRegistrationgraph", "Show Quality Graph", false],
    ]);
  });

  it("leaves out the entries that change nothing yet", () => {
    expect(showEntries("stack", { showAlignSections: true }, shown).map((e) => e.key)).toEqual(["showAlignSections"]);
    expect(showEntries("wavelet", {}, shown).map((e) => e.key)).toEqual(["showAlignpoints", "showProcessingArea"]);
  });

  it("dims Show Region until a region is drawn, like the check box of the image area", () => {
    expect(showEntries("frame", {}, { visible: true, hasRoi: false })[0]).toMatchObject({ key: "showRoi", enabled: false });
    expect(showEntries("frame", {}, shown)[0]).toMatchObject({ key: "showRoi", enabled: true });
  });

  it("is empty where the image area has no Show menu (no recording, step Open)", () => {
    expect(showEntries("frame", {}, { visible: false, hasRoi: false })).toEqual([]);
  });
});

describe("ownsEscape", () => {
  const inside = { closest: (selector: string) => (selector === "[data-owns-escape]" ? {} : null) };
  const outside = { closest: () => null };

  it("is true for an element inside a menu that closes itself", () => {
    expect(ownsEscape(inside)).toBe(true);
  });

  it("is false elsewhere and without a target", () => {
    expect(ownsEscape(outside)).toBe(false);
    expect(ownsEscape(null)).toBe(false);
  });
});
