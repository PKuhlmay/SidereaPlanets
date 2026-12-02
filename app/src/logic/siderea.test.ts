import { describe, expect, it } from "vitest";
import { parseSend, savedText, sendsToSiderea } from "./siderea";

describe("the Send to Siderea setting", () => {
  it("is off until it was switched on", () => {
    expect(parseSend(null)).toBe(false);
    expect(parseSend("off")).toBe(false);
    expect(parseSend("on")).toBe(true);
  });

  it("sends only on the Mac, when it is on, and when the folder exists", () => {
    expect(sendsToSiderea(true, true, true)).toBe(true);
    expect(sendsToSiderea(false, true, true)).toBe(false);
    expect(sendsToSiderea(true, false, true)).toBe(false);
    expect(sendsToSiderea(true, true, false)).toBe(false);
  });
});

describe("savedText", () => {
  it("names only the file when nothing was sent", () => {
    expect(savedText("jupiter.tif", null)).toBe("Saved jupiter.tif");
  });

  it("says when the picture was sent on", () => {
    expect(savedText("jupiter.tif", { status: "sent", folder: "/x" })).toBe("Saved jupiter.tif · sent to Siderea");
  });

  it("says why a send failed, and that the file was saved anyway", () => {
    expect(savedText("jupiter.tif", { status: "failed", reason: "i/o error: disk full" })).toBe(
      "Saved jupiter.tif · could not send to Siderea: i/o error: disk full",
    );
  });

  it("explains a missing folder", () => {
    const text = savedText("jupiter.tif", { status: "unavailable" });
    expect(text).toContain("Saved jupiter.tif · could not send to Siderea: ");
    expect(text).toContain("Open Siderea Stack once");
  });
});
