import { describe, expect, it } from "vitest";
import { summarize } from "./previewBench";

// The expected numbers are worked out from the definition: sort the values, take the one at index round((n - 1) * p)
// for the median (p = 0.5) and the 95th percentile (p = 0.95), then round every result to a tenth.
describe("summarize", () => {
  it("takes the middle value of an odd list and the last one as 95th percentile", () => {
    // sorted 1, 3, 5: median index round(2 * 0.5) = 1, p95 index round(2 * 0.95) = 2
    expect(summarize([5, 1, 3])).toEqual({ median: 3, p95: 5, min: 1, max: 5 });
  });

  it("takes the upper of the two middle values of an even list", () => {
    // sorted 1, 2, 3, 4: median index round(3 * 0.5) = 2 (1.5 rounds up), p95 index round(3 * 0.95) = 3
    expect(summarize([4, 1, 3, 2])).toEqual({ median: 3, p95: 4, min: 1, max: 4 });
  });

  it("finds the 95th percentile below the maximum in a longer list", () => {
    // 1 to 21 shuffled: median index round(20 * 0.5) = 10 -> 11, p95 index round(20 * 0.95) = 19 -> 20
    const values = [13, 2, 21, 7, 16, 1, 9, 19, 4, 11, 20, 6, 15, 3, 18, 8, 12, 5, 17, 10, 14];
    expect(summarize(values)).toEqual({ median: 11, p95: 20, min: 1, max: 21 });
  });

  it("gives a single value for every figure", () => {
    expect(summarize([7.26])).toEqual({ median: 7.3, p95: 7.3, min: 7.3, max: 7.3 });
  });

  it("rounds every figure to a tenth", () => {
    // sorted 1.04, 2.06, 3.14: median index 1 -> 2.06 -> 2.1, p95 index 2 -> 3.14 -> 3.1, min 1.04 -> 1.0
    expect(summarize([3.14, 1.04, 2.06])).toEqual({ median: 2.1, p95: 3.1, min: 1, max: 3.1 });
  });

  it("gives zeros for an empty list and does not throw", () => {
    expect(summarize([])).toEqual({ median: 0, p95: 0, min: 0, max: 0 });
  });

  it("leaves the list it is given as it was", () => {
    const values = [3, 1, 2];
    summarize(values);
    expect(values).toEqual([3, 1, 2]);
  });
});
