import { describe, expect, it } from "vitest";
import { fileName, firstFile, MAX_RECENT, naturalSortPaths, pushRecent, recentLabel, recentMenuLabel, removeRecent, focusAfterRemoval } from "./recent";

describe("pushRecent", () => {
  it("puts the newest selection first", () => {
    expect(pushRecent([["a.ser"]], ["b.ser"])).toEqual([["b.ser"], ["a.ser"]]);
  });

  it("does not list the same selection twice", () => {
    expect(pushRecent([["a.ser"], ["b.ser"]], ["b.ser"])).toEqual([["b.ser"], ["a.ser"]]);
    expect(pushRecent([["a.png", "b.png"]], ["a.png", "b.png"])).toEqual([["a.png", "b.png"]]);
  });

  it("keeps a different order of the same files apart", () => {
    expect(pushRecent([["a.png", "b.png"]], ["b.png", "a.png"])).toHaveLength(2);
  });

  it("keeps at most ten entries", () => {
    const list = Array.from({ length: MAX_RECENT }, (_, i) => [`${i}.ser`]);
    const next = pushRecent(list, ["new.ser"]);
    expect(next).toHaveLength(MAX_RECENT);
    expect(next[0]).toEqual(["new.ser"]);
    expect(next[next.length - 1]).toEqual([`${MAX_RECENT - 2}.ser`]);
  });
});

describe("removeRecent", () => {
  it("removes only the entry with exactly these paths", () => {
    expect(removeRecent([["a.ser"], ["b.ser"], ["c.ser"]], ["b.ser"])).toEqual([["a.ser"], ["c.ser"]]);
  });

  it("matches a still-frame sequence by all its files in order", () => {
    const list = [["a.png", "b.png"], ["b.png", "a.png"], ["a.png"]];
    expect(removeRecent(list, ["a.png", "b.png"])).toEqual([["b.png", "a.png"], ["a.png"]]);
  });

  it("leaves the list as it is when the entry is not in it, and does not change the list it was given", () => {
    const list = [["a.ser"]];
    expect(removeRecent(list, ["x.ser"])).toEqual([["a.ser"]]);
    removeRecent(list, ["a.ser"]);
    expect(list).toEqual([["a.ser"]]);
  });
});

describe("focusAfterRemoval", () => {
  it("moves the focus to the entry that took the place of the removed one", () => {
    expect(focusAfterRemoval(0, 3)).toBe(0);
    expect(focusAfterRemoval(1, 3)).toBe(1);
  });

  it("falls back to the previous entry when the last one was removed", () => {
    expect(focusAfterRemoval(2, 2)).toBe(1);
  });

  it("has no entry left to focus when the list is empty", () => {
    expect(focusAfterRemoval(0, 0)).toBeNull();
  });
});

describe("recentLabel", () => {
  it("shows the file name without the folder", () => {
    expect(fileName("C:\\Data\\JUPITER.AVI")).toBe("JUPITER.AVI");
    expect(fileName("/home/me/moon.ser")).toBe("moon.ser");
  });

  it("adds the number of further files of a sequence", () => {
    expect(recentLabel(["C:\\x\\a.png"])).toBe("a.png");
    expect(recentLabel(["C:\\x\\a.png", "C:\\x\\b.png", "C:\\x\\c.png"])).toBe("a.png (+2)");
  });
});

describe("naturalSortPaths", () => {
  it("orders numbers by value, so frame2 comes before frame10", () => {
    expect(naturalSortPaths(["/x/frame10.png", "/x/frame2.png", "/x/frame1.png"])).toEqual(["/x/frame1.png", "/x/frame2.png", "/x/frame10.png"]);
  });

  it("ignores case in the text and puts fewer leading zeros first for the same value", () => {
    expect(naturalSortPaths(["/x/B1.png", "/x/a1.png"])).toEqual(["/x/a1.png", "/x/B1.png"]);
    expect(naturalSortPaths(["/x/a001.png", "/x/a1.png"])).toEqual(["/x/a1.png", "/x/a001.png"]);
  });

  it("leaves the given array alone", () => {
    const given = ["/x/b.png", "/x/a.png"];
    naturalSortPaths(given);
    expect(given).toEqual(["/x/b.png", "/x/a.png"]);
  });
});

describe("firstFile", () => {
  it("is the first file after sorting, not the file that was picked first", () => {
    expect(firstFile(["C:\\x\\img_0003.tif", "C:\\x\\img_0001.tif", "C:\\x\\img_0002.tif"])).toBe("C:\\x\\img_0001.tif");
    expect(firstFile(["/x/b.png", "/x/a.png"])).toBe("/x/a.png");
  });

  it("is empty without files", () => {
    expect(firstFile([])).toBe("");
  });

  it("names a series in the Recent Recordings menu by its first file after sorting", () => {
    expect(recentLabel(["/x/img_0003.tif", "/x/img_0001.tif"])).toBe("img_0001.tif (+1)");
  });
});

describe("recentMenuLabel", () => {
  it("adds the folder to the name, because a native menu has no tooltip to show the path", () => {
    expect(recentMenuLabel(["/Users/me/Astro/2026-11-27/JUPITER.SER"])).toBe("JUPITER.SER — /Users/me/Astro/2026-11-27");
    expect(recentMenuLabel(["C:\\data\\JUPITER.SER"])).toBe("JUPITER.SER — C:\\data");
  });

  it("names a series by its first file and the number of further files, with the folder of that file", () => {
    expect(recentMenuLabel(["/x/img_0003.tif", "/x/img_0001.tif"])).toBe("img_0001.tif (+1) — /x");
  });

  it("shortens a long folder in the middle and keeps its start and its end", () => {
    const label = recentMenuLabel(["/Users/philipp/Development/Astronomie/Captures/2026/November/27/Jupiter/run1/JUPITER.SER"]);
    expect(label.startsWith("JUPITER.SER — /Users/philipp/")).toBe(true);
    expect(label.endsWith("/Jupiter/run1")).toBe(true);
    expect(label).toContain("…");
    expect(label.length).toBeLessThanOrEqual(80);
  });

  it("shows the name alone for a file without a folder", () => {
    expect(recentMenuLabel(["JUPITER.SER"])).toBe("JUPITER.SER");
  });
});
