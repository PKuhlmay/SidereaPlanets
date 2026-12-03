import { describe, expect, it } from "vitest";
import { DEFAULT_PLAY_FPS, MIN_PLAY_DURATION, PLAY_SPEEDS, frameWait, startDuration } from "./playback";

describe("startDuration", () => {
  it("is the length of the recording to a tenth of a second", () => {
    expect(startDuration(12.34, 300)).toBe(12.3);
  });

  it("falls back to the frames at 25 per second without a time, or with one that is not usable", () => {
    expect(DEFAULT_PLAY_FPS).toBe(25);
    expect(startDuration(null, 500)).toBe(20);
    expect(startDuration(0, 500)).toBe(20);
    expect(startDuration(Number.NaN, 500)).toBe(20);
  });

  it("never goes below the shortest duration", () => {
    expect(startDuration(null, 1)).toBe(MIN_PLAY_DURATION);
  });
});

describe("frameWait", () => {
  it("shares the duration between the frames, in milliseconds", () => {
    expect(frameWait(2, 5)).toBe(400);
    expect(frameWait(10, 250)).toBe(40);
  });

  it("shortens each frame by the speed", () => {
    expect(PLAY_SPEEDS).toEqual([1, 2, 5, 10]);
    expect(frameWait(2, 5, 2)).toBe(200);
    expect(frameWait(2, 5, 5)).toBe(80);
    expect(frameWait(2, 5, 10)).toBe(40);
  });

  it("guards against no frames and a duration below the minimum", () => {
    expect(frameWait(2, 0)).toBe(2000);
    expect(frameWait(0, 10)).toBe(10);
  });
});
