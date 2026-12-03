// Play in the frame bar (PLANETS-42): the frames follow each other over the duration of the field, one request at a time,
// and the user taking over the frame, the step or the recording ends the film.

import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

vi.mock("@tauri-apps/api/core", () => ({ invoke: async () => undefined }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => undefined }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(), save: vi.fn() }));

class FakeImageData {
  constructor(
    readonly data: Uint8ClampedArray,
    readonly width: number,
    readonly height: number,
  ) {}
}
vi.stubGlobal("ImageData", FakeImageData);
vi.stubGlobal("window", { setInterval, clearInterval, setTimeout, clearTimeout });

import { playback, startPlayback, stopPlayback, togglePlayback } from "./playback";
import { setFrameReader, showFrame, startSession } from "./recording";
import { session, type RecordingInfo } from "./state";

const info = (frameCount: number, duration: number | null): RecordingInfo => ({
  format: "AVI",
  codec: "DIB",
  width: 2,
  height: 1,
  bitDepth: 8,
  frameCount,
  color: "Mono",
  fps: 25,
  observer: null,
  instrument: null,
  telescope: null,
  hasTimestamps: false,
  startTime: null,
  startTimeFromFileDate: false,
  duration,
  parts: [],
});

let requested: number[] = [];
let inFlight = 0;
let mostInFlight = 0;
let loadTime = 0;
// Only these frames take `loadTime`; all frames when empty.
let slowFrames: number[] = [];

beforeEach(() => {
  vi.useFakeTimers();
  requested = [];
  inFlight = 0;
  mostInFlight = 0;
  loadTime = 0;
  slowFrames = [];
  setFrameReader(async (index) => {
    requested.push(index);
    inFlight++;
    mostInFlight = Math.max(mostInFlight, inFlight);
    if (loadTime > 0 && (slowFrames.length === 0 || slowFrames.includes(index))) await new Promise((resolve) => setTimeout(resolve, loadTime));
    inFlight--;
    return new FakeImageData(new Uint8ClampedArray(8), 2, 1) as unknown as ImageData;
  });
  playback.speed = 1;
  startSession(info(5, 2), "TEST.AVI");
});

afterEach(() => {
  stopPlayback();
  vi.useRealTimers();
});

describe("the duration a recording starts with", () => {
  it("is the real length of the recording", () => {
    startSession(info(100, 4.04), "A.AVI");
    expect(playback.duration).toBe(4);
  });

  it("is the frames at 25 per second without a time of the recording", () => {
    startSession(info(100, null), "A.PNG");
    expect(playback.duration).toBe(4);
  });
});

describe("Play", () => {
  it("shows every frame for the duration shared by all frames and stops at the last one", async () => {
    await showFrame(0);
    void startPlayback();
    expect(playback.playing).toBe(true);
    await vi.advanceTimersByTimeAsync(399);
    expect(session.frame).toBe(0);
    await vi.advanceTimersByTimeAsync(1);
    expect(session.frame).toBe(1);
    await vi.advanceTimersByTimeAsync(1200);
    expect(session.frame).toBe(4);
    expect(playback.playing).toBe(false);
    expect(requested).toEqual([0, 1, 2, 3, 4]);
  });

  it("starts at the frame shown, and at the first frame when the last one is shown", async () => {
    await showFrame(3);
    void startPlayback();
    await vi.advanceTimersByTimeAsync(400);
    expect(session.frame).toBe(4);
    await vi.advanceTimersByTimeAsync(10);
    expect(playback.playing).toBe(false);
    void startPlayback();
    await vi.advanceTimersByTimeAsync(0);
    expect(session.frame).toBe(0);
    expect(playback.playing).toBe(true);
  });

  it("pauses at the frame shown and goes on from there", async () => {
    await showFrame(0);
    togglePlayback();
    await vi.advanceTimersByTimeAsync(800);
    expect(session.frame).toBe(2);
    togglePlayback();
    expect(playback.playing).toBe(false);
    await vi.advanceTimersByTimeAsync(2000);
    expect(session.frame).toBe(2);
    togglePlayback();
    await vi.advanceTimersByTimeAsync(400);
    expect(session.frame).toBe(3);
  });

  it("does not skip frames or pile up requests when a frame loads slower than its time", async () => {
    await showFrame(0);
    loadTime = 1000;
    requested = [];
    void startPlayback();
    await vi.advanceTimersByTimeAsync(10_000);
    expect(requested).toEqual([1, 2, 3, 4]);
    expect(mostInFlight).toBe(1);
    expect(playback.playing).toBe(false);
  });

  it("does not hurry to catch up after a slow frame", async () => {
    await showFrame(0);
    loadTime = 1000;
    slowFrames = [1];
    void startPlayback();
    // Frame 1 is read from the start and arrives at 1000 ms. Frame 2 follows at once (it was due long ago), but the frames after
    // it keep their pace from there instead of coming in a burst.
    await vi.advanceTimersByTimeAsync(990);
    expect(session.frame).toBe(0);
    await vi.advanceTimersByTimeAsync(20);
    expect(session.frame).toBe(2);
    await vi.advanceTimersByTimeAsync(300);
    expect(session.frame).toBe(2);
    await vi.advanceTimersByTimeAsync(100);
    expect(session.frame).toBe(3);
  });

  it("reads the next frame while the current one is on screen", async () => {
    await showFrame(0);
    requested = [];
    // Every frame takes 300 ms to read but is due every 100 ms: reading one ahead keeps each frame 300 ms apart, not 400 ms.
    loadTime = 300;
    playback.duration = 0.5;
    void startPlayback();
    await vi.advanceTimersByTimeAsync(299);
    expect(session.frame).toBe(0);
    await vi.advanceTimersByTimeAsync(11);
    expect(session.frame).toBe(1);
    await vi.advanceTimersByTimeAsync(300);
    expect(session.frame).toBe(2);
  });

  it("stops when the slider, the arrows or Go to frame change the frame", async () => {
    await showFrame(0);
    void startPlayback();
    await vi.advanceTimersByTimeAsync(400);
    void showFrame(3);
    expect(playback.playing).toBe(false);
    await vi.advanceTimersByTimeAsync(2000);
    expect(session.frame).toBe(3);
  });

  it("stops when another step opens and when a new recording opens", async () => {
    await showFrame(0);
    void startPlayback();
    session.view = "align";
    expect(playback.playing).toBe(false);
    void startPlayback();
    startSession(info(5, 2), "OTHER.AVI");
    expect(playback.playing).toBe(false);
  });

  it("follows a change of the duration while it plays", async () => {
    await showFrame(0);
    void startPlayback();
    await vi.advanceTimersByTimeAsync(400);
    playback.duration = 1;
    await vi.advanceTimersByTimeAsync(400);
    expect(session.frame).toBe(2);
    await vi.advanceTimersByTimeAsync(200);
    expect(session.frame).toBe(3);
  });

  it("plays faster with the speed, also when it is changed while it plays", async () => {
    playback.speed = 2;
    await showFrame(0);
    void startPlayback();
    await vi.advanceTimersByTimeAsync(200);
    expect(session.frame).toBe(1);
    // The wait for frame 2 was set at 2×; the frames after it follow at 10×.
    playback.speed = 10;
    await vi.advanceTimersByTimeAsync(200);
    expect(session.frame).toBe(2);
    await vi.advanceTimersByTimeAsync(40);
    expect(session.frame).toBe(3);
  });

  it("keeps the speed when another recording opens", () => {
    playback.speed = 5;
    startSession(info(5, 2), "OTHER.AVI");
    expect(playback.speed).toBe(5);
  });

  it("does nothing for a single frame", async () => {
    startSession(info(1, null), "ONE.PNG");
    void startPlayback();
    expect(playback.playing).toBe(false);
  });
});
