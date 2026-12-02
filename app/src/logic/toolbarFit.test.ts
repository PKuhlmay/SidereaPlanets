import { describe, expect, it } from "vitest";
import { COLLAPSE_ORDER, fitLevel, isCollapsed } from "./toolbarFit";

describe("isCollapsed", () => {
  it("collapses nothing at level 0", () => {
    for (const item of COLLAPSE_ORDER) expect(isCollapsed(item, 0)).toBe(false);
  });

  it("collapses the items in priority order, the least important first", () => {
    expect(isCollapsed(COLLAPSE_ORDER[0], 1)).toBe(true);
    expect(isCollapsed(COLLAPSE_ORDER[1], 1)).toBe(false);
    expect(isCollapsed(COLLAPSE_ORDER[1], 2)).toBe(true);
  });

  it("collapses everything at the highest level", () => {
    for (const item of COLLAPSE_ORDER) expect(isCollapsed(item, COLLAPSE_ORDER.length)).toBe(true);
  });
});

describe("fitLevel", () => {
  it("keeps level 0 when the toolbar fits", async () => {
    expect(await fitLevel(async () => true)).toBe(0);
  });

  it("takes the lowest level that fits", async () => {
    const asked: number[] = [];
    const level = await fitLevel(async (l) => {
      asked.push(l);
      return l >= 3;
    });
    expect(level).toBe(3);
    expect(asked).toEqual([0, 1, 2, 3]);
  });

  it("settles on the highest level when nothing fits", async () => {
    expect(await fitLevel(async () => false)).toBe(COLLAPSE_ORDER.length);
  });
});
