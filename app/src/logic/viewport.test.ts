import { describe, expect, it } from "vitest";
import { actualSize, dragView, fitView, formatZoom, imagePixel, MAX_SCALE, MIN_SCALE, processingArea, toggledView, wheelIntent, zoomAt } from "./viewport";

const image = { w: 1024, h: 680 };

describe("fitView", () => {
  it("fits the whole image into the area with a margin and centres it", () => {
    const view = fitView({ w: 1048, h: 2000 }, image);
    expect(view.scale).toBeCloseTo(1);
    expect(view.x).toBeCloseTo(12);
    expect(view.y).toBeCloseTo((2000 - 680) / 2);
  });

  it("is limited by the narrower side", () => {
    expect(fitView({ w: 536, h: 2000 }, image).scale).toBeCloseTo(0.5);
    expect(fitView({ w: 5000, h: 364 }, image).scale).toBeCloseTo(0.5);
  });
});

describe("zoomAt", () => {
  it("keeps the point under the pointer in place", () => {
    const view = { scale: 1, x: 10, y: 20 };
    const zoomed = zoomAt(view, 2, 110, 120);
    // The image pixel under (110, 120) is (100, 100) before and after.
    expect((110 - zoomed.x) / zoomed.scale).toBeCloseTo(100);
    expect((120 - zoomed.y) / zoomed.scale).toBeCloseTo(100);
    expect(zoomed.scale).toBe(2);
  });

  it("stays between the smallest and the largest scale", () => {
    expect(zoomAt({ scale: 1, x: 0, y: 0 }, 1000, 0, 0).scale).toBe(MAX_SCALE);
    expect(zoomAt({ scale: 1, x: 0, y: 0 }, 0.0001, 0, 0).scale).toBe(MIN_SCALE);
  });
});

describe("actualSize", () => {
  it("shows 100 % of the image pixels around the centre of the area", () => {
    const box = { w: 800, h: 600 };
    const view = actualSize(fitView(box, image), box);
    expect(view.scale).toBeCloseTo(1);
    expect(formatZoom(view.scale)).toBe("100%");
    // The image pixel at the centre of the area did not move.
    const before = fitView(box, image);
    expect((400 - view.x) / view.scale).toBeCloseTo((400 - before.x) / before.scale);
  });
});

describe("formatZoom", () => {
  it("rounds to whole percent of the image pixels", () => {
    expect(formatZoom(0.9812)).toBe("98%");
    expect(formatZoom(1.03)).toBe("103%");
  });
});

describe("imagePixel", () => {
  const view = { scale: 2, x: 100, y: 50 };

  it("maps a point of the area to the image pixel under it", () => {
    expect(imagePixel(view, image, 100, 50)).toEqual({ x: 0, y: 0 });
    expect(imagePixel(view, image, 501, 251)).toEqual({ x: 200, y: 100 });
  });

  it("returns null outside the image", () => {
    expect(imagePixel(view, image, 99, 60)).toBeNull();
    expect(imagePixel(view, image, 100 + 2 * 1024, 60)).toBeNull();
  });
});

describe("processingArea", () => {
  it("is a square in the middle of the image", () => {
    expect(processingArea(image, 512)).toEqual({ x: 256, y: 84, w: 512, h: 512 });
  });

  it("is cut to a smaller image", () => {
    expect(processingArea({ w: 300, h: 200 }, 512)).toEqual({ x: 0, y: 0, w: 300, h: 200 });
  });
});

describe("dragView", () => {
  it("moves the image with the pointer and keeps the scale", () => {
    const view = { scale: 0.73, x: 40, y: 50 };
    // The drag started at (300, 200): the grab offset is the pointer minus the view position.
    const moved = dragView(view, { x: 260, y: 150 }, { x: 330, y: 180 });
    expect(moved).toEqual({ scale: 0.73, x: 70, y: 30 });
  });

  it("is null while the pointer stays where the drag started, so a click does not unfit the image", () => {
    const view = { scale: 0.73, x: 40, y: 50 };
    expect(dragView(view, { x: 260, y: 150 }, { x: 300, y: 200 })).toBeNull();
  });
});

describe("wheelIntent", () => {
  const wheel = (more: Partial<Parameters<typeof wheelIntent>[0]> = {}) => ({
    deltaX: 0,
    deltaY: 0,
    deltaMode: 0,
    ctrlKey: false,
    metaKey: false,
    altKey: false,
    ...more,
  });

  it("zooms in steps with the wheel on Windows and Linux, as before", () => {
    expect(wheelIntent(wheel({ deltaY: -100 }), false)).toEqual({ kind: "zoom", factor: 1.15 });
    expect(wheelIntent(wheel({ deltaY: 100 }), false)).toEqual({ kind: "zoom", factor: 1 / 1.15 });
  });

  it("moves the image with scrolling on the Mac, so that the trackpad does not zoom by accident", () => {
    expect(wheelIntent(wheel({ deltaX: 4, deltaY: -10 }), true)).toEqual({ kind: "pan", dx: -4, dy: 10 });
    // A mouse wheel reports lines.
    expect(wheelIntent(wheel({ deltaY: 3, deltaMode: 1 }), true)).toEqual({ kind: "pan", dx: 0, dy: -48 });
  });

  it("zooms smoothly with Option or Cmd and scrolling on the Mac, and with the pinch of engines that send it as Ctrl and wheel", () => {
    for (const modifier of ["altKey", "metaKey", "ctrlKey"] as const) {
      const up = wheelIntent(wheel({ deltaY: -10, [modifier]: true }), true);
      const down = wheelIntent(wheel({ deltaY: 10, [modifier]: true }), true);
      expect(up).toMatchObject({ kind: "zoom" });
      expect(up.kind === "zoom" && up.factor).toBeGreaterThan(1);
      expect(down.kind === "zoom" && down.factor).toBeLessThan(1);
    }
  });
});

describe("toggledView (double click, smart zoom)", () => {
  const box = { w: 1000, h: 700 };
  const fitted = fitView(box, image);

  it("shows 100 % from the fitted view and keeps the image point under the pointer in place", () => {
    const at = { px: 300, py: 200 };
    const next = toggledView(fitted, true, box, image, at);
    expect(next.scale).toBeCloseTo(1);
    const before = { x: (at.px - fitted.x) / fitted.scale, y: (at.py - fitted.y) / fitted.scale };
    expect(next.x + before.x * next.scale).toBeCloseTo(at.px);
    expect(next.y + before.y * next.scale).toBeCloseTo(at.py);
  });

  it("fits the image again from 100 % or any other zoom", () => {
    const zoomed = { scale: 1, x: -120, y: -40 };
    expect(toggledView(zoomed, false, box, image, { px: 10, py: 10 })).toEqual(fitView(box, image));
    expect(toggledView({ scale: 3, x: -900, y: -300 }, false, box, image, { px: 10, py: 10 })).toEqual(fitView(box, image));
  });
});
