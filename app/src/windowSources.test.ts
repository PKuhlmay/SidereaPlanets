import { beforeEach, describe, expect, it, vi } from "vitest";
import { nextTick } from "vue";
// @ts-expect-error type error without @types/node package
import { readFileSync } from "node:fs";
import { PREVIEW_AREA_KEY, startPreviewAreaStore } from "./previewArea";
import { SHARPEN_MAX } from "./logic/settings";
import { settings } from "./state";

// Fixes of the 1.0.1 test run that live in templates and styles: the tests read the source of the component, as
// docs/locked-buttons.test.ts does, because the window itself only runs in the app.

const read = (path: string): string => (readFileSync as (file: URL, encoding: "utf8") => string)(new URL(path, import.meta.url), "utf8");

describe("the minimum window", () => {
  it("does not force the page to be 600 px high: the window minimum includes the title bar, so the status bar would fall out", () => {
    const shell = /\.shell\s*\{([^}]*)\}/.exec(read("./App.vue"))?.[1] ?? "";
    expect(shell).toContain("height: 100vh");
    expect(shell).not.toMatch(/min-height:\s*\d+px/);
  });

  it("fits the toolbar into 1120 px: the CPUs field keeps its arrows", () => {
    const toolbar = read("./components/Toolbar.vue");
    expect(toolbar).toMatch(/\.select\s*\{[^}]*margin-right:\s*var\(--s-4\);[^}]*padding:\s*0 var\(--s-12\);/);
  });
});

describe("Denoise and Sharpen of the layers", () => {
  const lines = read("./components/WaveletsStep.vue").split("\n");
  const fieldLine = (field: string) => lines.find((l) => l.includes(`:label="t('${field}'`));

  it("take only the range of the docs: Denoise 0 to 100, Sharpen up to what the kernel of the filter can use", () => {
    const denoise = fieldLine("wavelets.layer.denoiseAria");
    expect(denoise).toContain(`:min="LAYER_VALUE_RANGE.min"`);
    expect(denoise).toContain(`:max="LAYER_VALUE_RANGE.max"`);
    const sharpen = fieldLine("wavelets.layer.sharpenAria");
    expect(sharpen).toContain(`:min="LAYER_VALUE_RANGE.min"`);
    expect(sharpen).toContain(`:max="SHARPEN_MAX[wavelet.filter]"`);
  });

  it("stop where the core stops: the limits of the field are the ones of crates/core", () => {
    const core = read("../../crates/core/src/wavelet/settings.rs");
    const constant = (name: string): number => Number(new RegExp(`pub const ${name}: f32 = ([0-9.]+);`).exec(core)?.[1]);
    expect(SHARPEN_MAX).toEqual({ default: constant("MAX_SHARPEN_DEFAULT"), gaussian: constant("MAX_SHARPEN_GAUSSIAN") });
  });
});

describe("the Adjustments buttons", () => {
  it("lock RGB Align and RGB Balance for a grayscale recording", () => {
    const panel = read("./components/FunctionsPanel.vue");
    expect(panel).toContain(`:disabled="isFunctionLocked(name, mono)"`);
    expect(panel).toMatch(/const mono = computed\(\(\) => isMono\(\)\)/);
  });
});

describe("the foot of the Save step after saving", () => {
  it("still offers Save Image, above the way to the next recording", () => {
    const panel = read("./components/StepPanel.vue");
    const finished = /<template v-if="finished">([\s\S]*?)<\/template>/.exec(panel)?.[1] ?? "";
    expect(finished).toContain(`<SaveImageMenu source="wavelet"`);
    expect(finished.indexOf("<SaveImageMenu")).toBeLessThan(finished.indexOf(`againLabel("open")`));
  });
});

describe("Preview Area", () => {
  const storage = new Map<string, string>();
  vi.stubGlobal("localStorage", {
    getItem: (key: string) => storage.get(key) ?? null,
    setItem: (key: string, value: string) => void storage.set(key, value),
  });

  beforeEach(() => {
    storage.clear();
    settings.menu.processingArea = 512;
  });

  it("is remembered when it changes", async () => {
    startPreviewAreaStore();
    settings.menu.processingArea = 256;
    await nextTick();
    expect(storage.get(PREVIEW_AREA_KEY)).toBe("256");
  });

  it("comes back at the start", () => {
    storage.set(PREVIEW_AREA_KEY, "128");
    startPreviewAreaStore();
    expect(settings.menu.processingArea).toBe(128);
  });
});
