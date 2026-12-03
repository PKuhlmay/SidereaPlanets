// Sharpen and the filter: the field takes up to the largest Sharpen the kernel of the filter can use (docs/wavelets.md).
// Switching the filter holds the values to the limit of the new one, so the field never shows a value the core would cut.

import { describe, expect, it, vi } from "vitest";
import { nextTick } from "vue";

vi.mock("@tauri-apps/api/core", () => ({ invoke: async () => undefined }));
vi.mock("@tauri-apps/api/event", () => ({ listen: async () => () => undefined }));
vi.mock("@tauri-apps/plugin-dialog", () => ({ open: vi.fn(), save: vi.fn() }));
// Outside the Tauri window (no `__TAURI_INTERNALS__`) the preview watchers do nothing.
vi.stubGlobal("window", {});

import { settings } from "./state";
import "./wavelet";

describe("Sharpen after a change of the Wavelet filter", () => {
  it("is held to the limit of the new filter, and stays there when the filter changes back", async () => {
    settings.wavelet.filter = "gaussian";
    settings.wavelet.layers[0].sharpen = 0.4;
    settings.wavelet.layers[1].sharpen = 0.12;
    await nextTick();
    expect(settings.wavelet.layers.slice(0, 2).map((l) => l.sharpen)).toEqual([0.4, 0.12]);

    settings.wavelet.filter = "default";
    await nextTick();
    expect(settings.wavelet.layers.slice(0, 2).map((l) => l.sharpen)).toEqual([0.16, 0.12]);

    settings.wavelet.filter = "gaussian";
    await nextTick();
    expect(settings.wavelet.layers.slice(0, 2).map((l) => l.sharpen)).toEqual([0.16, 0.12]);
  });
});
