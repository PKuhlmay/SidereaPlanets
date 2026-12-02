// What one window stores in localStorage reaches the others through the `storage` event (PLANETS-33): the recent recordings, the
// preview area, the usage readout, the theme and the update setting stay in step across windows.

import { afterEach, describe, expect, it, vi } from "vitest";
import { onStorageChange } from "./storageSync";

type Listener = (event: { key: string | null }) => void;

function fakeWindow() {
  const listeners: Listener[] = [];
  vi.stubGlobal("window", { addEventListener: (type: string, listener: Listener) => type === "storage" && listeners.push(listener) });
  return { fire: (key: string | null) => listeners.forEach((listener) => listener({ key })) };
}

afterEach(() => vi.unstubAllGlobals());

describe("onStorageChange", () => {
  it("runs the handler when another window changed that key", () => {
    const win = fakeWindow();
    const handler = vi.fn();
    onStorageChange("sp-recent", handler);
    win.fire("sp-recent");
    expect(handler).toHaveBeenCalledTimes(1);
  });

  it("ignores the other keys", () => {
    const win = fakeWindow();
    const handler = vi.fn();
    onStorageChange("sp-recent", handler);
    win.fire("sp-theme");
    expect(handler).not.toHaveBeenCalled();
  });

  it("runs the handler when the whole storage was cleared (key null)", () => {
    const win = fakeWindow();
    const handler = vi.fn();
    onStorageChange("sp-recent", handler);
    win.fire(null);
    expect(handler).toHaveBeenCalledTimes(1);
  });

  it("does nothing where there is no window to listen on", () => {
    vi.stubGlobal("window", {});
    expect(() => onStorageChange("sp-recent", vi.fn())).not.toThrow();
  });
});
