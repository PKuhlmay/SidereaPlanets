import { describe, expect, it } from "vitest";
import { COLLAPSE_ORDER, createFitRunner, fitLevel, isCollapsed } from "./toolbarFit";

describe("isCollapsed", () => {
  it("collapses nothing at level 0", () => {
    for (const item of COLLAPSE_ORDER) expect(isCollapsed(item, 0)).toBe(false);
  });

  // The literal is the order in docs/design.md (Werkzeugleiste, Platz): CPUs label, New Window, About, Help, Save, Open, New, Cancel and Pause.
  it("lists the items in the order of docs/design.md, the least important first", () => {
    expect(COLLAPSE_ORDER).toEqual(["cpus", "window", "about", "help", "save", "open", "new", "run"]);
  });

  it("collapses the items one by one in that order", () => {
    expect(isCollapsed("cpus", 1)).toBe(true);
    expect(isCollapsed("window", 1)).toBe(false);
    expect(isCollapsed("window", 2)).toBe(true);
    expect(isCollapsed("about", 2)).toBe(false);
    expect(isCollapsed("about", 3)).toBe(true);
    expect(isCollapsed("help", 3)).toBe(false);
    expect(isCollapsed("new", 6)).toBe(false);
    expect(isCollapsed("new", 7)).toBe(true);
    expect(isCollapsed("run", 7)).toBe(false);
    expect(isCollapsed("run", 8)).toBe(true);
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

describe("createFitRunner", () => {
  /** A measurement the test settles by hand, so that two runs can overlap. */
  const pending = () => {
    let settle: (fits: boolean) => void = () => {};
    const promise = new Promise<boolean>((resolve) => (settle = resolve));
    return { promise, settle };
  };

  it("commits the level of a single run", async () => {
    const committed: number[] = [];
    const run = createFitRunner(async (level) => level >= 2, (level) => committed.push(level));
    await run();
    expect(committed).toEqual([2]);
  });

  it("lets only the newest of two overlapping runs set the level", async () => {
    const older = [pending()];
    const newer = [pending(), pending()];
    const measurements = [older[0], newer[0], newer[1]];
    let call = 0;
    const committed: number[] = [];
    const run = createFitRunner(
      () => measurements[call++].promise,
      (level) => committed.push(level),
    );

    const first = run(); // asks level 0, still measuring
    const second = run(); // asks level 0, the first run is stale from here on
    newer[0].settle(false); // the newer run moves on to level 1
    await Promise.resolve();
    newer[1].settle(true);
    await second;
    older[0].settle(false); // the older run would have gone on, but it is stale and ends
    await first;

    expect(committed).toEqual([1]);
  });
});
