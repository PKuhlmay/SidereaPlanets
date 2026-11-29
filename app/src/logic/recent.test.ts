import { describe, expect, it } from "vitest";
import { fileName, firstFile, MAX_RECENT, naturalSortPaths, pushRecent, recentLabel, recentMenuLabel } from "./recent";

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
