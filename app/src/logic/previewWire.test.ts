import { describe, expect, it } from "vitest";
import { parsePreview, writePreview } from "./wavelet";

/** The answer of wavelet_preview for the area (1, 1, 3, 2): the header, then `pixels`. */
function answer(pixels: number[]): ArrayBuffer {
  const buffer = new ArrayBuffer(16 + pixels.length);
  const view = new DataView(buffer);
  [1, 1, 3, 2].forEach((v, i) => view.setUint32(i * 4, v, true));
  new Uint8Array(buffer, 16).set(pixels);
  return buffer;
}

const gray = [10, 20, 30, 40, 50, 60];
const rgba = gray.flatMap((v) => [v, v, v, 255]);

describe("a preview without colour", () => {
  it("has one byte per pixel and says so", () => {
    const p = parsePreview(answer(gray));
    expect(p.mono).toBe(true);
    expect(p.rgba).toHaveLength(6);
  });

  it("is told from a colour preview by its length", () => {
    expect(parsePreview(answer(rgba)).mono).toBe(false);
  });

  it("puts the same pixels into the image as the RGBA answer for the same area", () => {
    const fromGray = new Uint8ClampedArray(5 * 4 * 4);
    const fromRgba = new Uint8ClampedArray(5 * 4 * 4);
    writePreview(fromGray, 5, parsePreview(answer(gray)));
    writePreview(fromRgba, 5, parsePreview(answer(rgba)));
    expect(fromGray).toEqual(fromRgba);
    expect(fromGray[(1 * 5 + 1) * 4 + 3]).toBe(255);
    expect(fromGray[(2 * 5 + 3) * 4 + 1]).toBe(60);
  });
});

describe("a preview of an empty area", () => {
  /** An answer that is only the 16 byte header of the area (x, y, width, height), no pixels. */
  function header(width: number, height: number): ArrayBuffer {
    const buffer = new ArrayBuffer(16);
    const view = new DataView(buffer);
    [2, 1, width, height].forEach((v, i) => view.setUint32(i * 4, v, true));
    return buffer;
  }

  it.each([
    ["no width", 0, 2],
    ["no height", 3, 0],
    ["neither", 0, 0],
  ])("with %s is read without an error and has no pixels", (_, width, height) => {
    const p = parsePreview(header(width, height));
    expect(p.width).toBe(width);
    expect(p.height).toBe(height);
    expect(p.rgba).toHaveLength(0);
  });

  it.each([
    ["no width", 0, 2],
    ["no height", 3, 0],
  ])("with %s leaves the image as it was", (_, width, height) => {
    const target = new Uint8ClampedArray(5 * 4 * 4).fill(7);
    writePreview(target, 5, parsePreview(header(width, height)));
    expect(target).toEqual(new Uint8ClampedArray(5 * 4 * 4).fill(7));
  });
});
