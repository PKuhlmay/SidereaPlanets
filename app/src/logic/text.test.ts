import { describe, expect, it } from "vitest";
import { framesText, savedVideoText, showsFailure } from "./text";

describe("framesText", () => {
  it("uses the singular for one frame and the plural for everything else", () => {
    expect(framesText(1)).toBe("1 frame");
    expect(framesText(0)).toBe("0 frames");
    expect(framesText(10)).toBe("10 frames");
  });
});

describe("savedVideoText", () => {
  it("names the file and the number of frames, in the singular for one", () => {
    expect(savedVideoText("JUPITER_integrated.avi", 1)).toBe("Saved JUPITER_integrated.avi (1 frame)");
    expect(savedVideoText("JUPITER_aligned.avi", 8)).toBe("Saved JUPITER_aligned.avi (8 frames)");
  });
});

describe("showsFailure", () => {
  it("is true while the result field still shows the text of the failure", () => {
    expect(showsFailure("Align failed: no frames", "Align failed: no frames")).toBe(true);
  });

  it("is false once another result replaced the failure, and for an empty field", () => {
    expect(showsFailure("Alignment finished", "Align failed: no frames")).toBe(false);
    expect(showsFailure("", "")).toBe(false);
  });
});
