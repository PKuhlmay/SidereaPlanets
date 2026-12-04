import { afterEach, describe, expect, it } from "vitest";
import { applyLanguage } from "../i18n";
import {
  contrastField,
  contrastSlider,
  createSettings,
  formatPreview,
  functionNames,
  LAYER_COUNT,
  LAYER_RANGE,
  LAYER_VALUE_RANGE,
  parseProcessingArea,
  resolveTheme,
  PROCESSING_AREAS,
} from "./settings";
import { functionHelp, isFunctionBuilt } from "./colour";

// Defaults and ranges from docs/ui.md.
describe("defaults", () => {
  const s = createSettings();

  it("Align tab", () => {
    expect(s.align).toMatchObject({
      minDistance: 30,
      edgeDistance: 20,
      intensity: "default",
      lo: 30,
      hi: 230,
      boxSize: 30,
      maxMovement: 5,
      limitMode: "lowestQuality",
      limitPercent: 80,
      limitCount: 200,
      showAlignment: false,
    });
  });

  it("Stack tab", () => {
    expect(s.stack).toMatchObject({
      nearestPoints: 3,
      normalize: false,
      correctGeometry: true,
      stretchHistogram: false,
      derotate: false,
      edgePixels: 0,
      framerate: 25,
      sortOnQuality: false,
      averageFrames: 5,
    });
  });

  it("keeps no setting for what the Stack step no longer offers", () => {
    const gone = ["stackSize", "resampling", "resampleMethod", "resampleFactor", "drizzling", "drizzleFactor", "codec", "compressQuality", "alignedSize", "usePrefilters", "integratedMethod"];
    for (const key of gone) expect(s.stack, key).not.toHaveProperty(key);
    expect(s.menu).not.toHaveProperty("darkframeFactor");
  });

  it("starts without darkframe, flatfield and reference image", () => {
    expect(s.calibration).toEqual({ darkframe: [], flatfield: [], reference: null });
  });

  it("Wavelet tab", () => {
    expect(s.wavelet).toMatchObject({
      automatic: false,
      hold: false,
      scheme: "linear",
      initialLayer: 1,
      stepIncrement: 0,
      filter: "gaussian",
      linked: false,
      contrast: 250,
      brightness: 0,
    });
    expect(s.wavelet.layers).toHaveLength(LAYER_COUNT);
    for (const layer of s.wavelet.layers) {
      expect(layer).toEqual({ enabled: true, denoise: 0, sharpen: 0.1, level: 10 });
    }
  });

  it("menus", () => {
    expect(s.cpus).toBe(1);
    expect(s.menu).toMatchObject({
      processingArea: 512,
      stretchFit: "ask",
      luminance: { red: 0.299, green: 0.587, blue: 0.114 },
      biasSubtract: 0,
      autodetectColour: false,
    });
    expect(s.menu.automatic).toEqual({ alignToWavelet: false, alignToStack: false, stackToWavelet: false });
  });

  it("gives every call its own layers, so editing one does not change the defaults", () => {
    const other = createSettings();
    other.wavelet.layers[0].level = 99;
    expect(createSettings().wavelet.layers[0].level).toBe(10);
  });
});

describe("wavelet layers", () => {
  it("have the slider range from -50 to 1000", () => {
    expect(LAYER_RANGE).toEqual({ min: -50, max: 1000 });
  });

  afterEach(() => applyLanguage("en"));

  it("write the Preview value with the decimal separator of the language", () => {
    applyLanguage("de");
    expect(formatPreview(32)).toBe("3,2");
  });

  it("show the slider value divided by ten on the Preview button", () => {
    expect(formatPreview(10)).toBe("1.0");
    expect(formatPreview(32)).toBe("3.2");
    expect(formatPreview(-50)).toBe("-5.0");
    expect(formatPreview(1000)).toBe("100.0");
  });
});

describe("Functions", () => {
  it("lists the fifteen buttons in the fixed order (three columns), in US English and Title Case", () => {
    expect(functionNames).toEqual([
      "Histogram", "Gamma", "Color Mixing",
      "View Zoomed", "View Compare", "View Stack Size",
      "Flip and Rotate", "RGB Align", "RGB Balance",
      "Resize Image", "Denoise/Deringing", "Wavelet Filter",
      "Masking", "Show Line Graph", "Crop",
    ]);
  });

  it("locks the four buttons without a card and explains the others in their tooltip", () => {
    expect(functionNames.filter((name) => !isFunctionBuilt(name))).toEqual(["View Zoomed", "View Stack Size", "Wavelet Filter", "Show Line Graph"]);
    expect(functionHelp("Flip and Rotate")).toBe("Mirrors the picture or turns it, by 90° or by any angle.");
    expect(functionHelp("Resize Image")).toBe("Makes the picture bigger or smaller when it is saved, by a percentage or to a size in pixels.");
    expect(functionHelp("View Compare")).toBe("Splits the image: the stack on the left, the result on the right.");
    expect(functionHelp("Crop")).toBe("Cuts the picture to a rectangle when it is saved.");
    expect(functionHelp("Gamma")).toBe("Brightens or darkens the midtones.");
    expect(functionHelp("Masking")).toBe("Limits the sharpening to the planet, so the sky stays untouched.");
    expect(functionHelp("View Zoomed")).toBe("Not available yet");
  });

  it("starts Denoise/Deringing and Masking at the values of the core", () => {
    expect(createSettings().refine).toEqual({ denoise: 0, deringing: 0, radius: 4, maskOn: false, threshold: 20, feather: 4, invert: false });
    expect(createSettings().wavelet.tone.mix).toEqual({ matrix: [100, 0, 0, 0, 100, 0, 0, 0, 100], preserveBrightness: false });
  });
});

describe("Contrast/Brightness", () => {
  it("maps the default slider position 250 to the field value 100", () => {
    expect(contrastField(250)).toBe(100);
    expect(contrastSlider(100)).toBe(250);
  });

  it("keeps the slider within 1 to 1000", () => {
    expect(contrastSlider(0)).toBe(1);
    expect(contrastSlider(1000)).toBe(1000);
  });
});

describe("the field Denoise of a layer", () => {
  it("takes 0 to 100, as the page Wavelet sharpening says", () => {
    expect(LAYER_VALUE_RANGE).toEqual({ min: 0, max: 100 });
  });
});

describe("the remembered Preview Area", () => {
  it("is every size of the menu as it was stored", () => {
    for (const size of PROCESSING_AREAS) expect(parseProcessingArea(String(size))).toBe(size);
  });

  it("is 512 for nothing stored and for anything that is not a size of the menu", () => {
    expect(parseProcessingArea(null)).toBe(512);
    expect(parseProcessingArea("")).toBe(512);
    expect(parseProcessingArea("300")).toBe(512);
    expect(parseProcessingArea("256.5")).toBe(512);
    expect(parseProcessingArea("big")).toBe(512);
  });
});

describe("resolveTheme", () => {
  it("shows the remembered choice outside the Mac and dark when nothing is remembered", () => {
    expect(resolveTheme("light", false, true)).toBe("light");
    expect(resolveTheme("redlight", false, false)).toBe("redlight");
    expect(resolveTheme("dark", false, false)).toBe("dark");
    expect(resolveTheme(null, false, false)).toBe("dark");
    expect(resolveTheme("something", false, false)).toBe("dark");
  });

  it("follows macOS on the Mac unless red light is on", () => {
    expect(resolveTheme(null, true, true)).toBe("dark");
    expect(resolveTheme(null, true, false)).toBe("light");
    // A remembered dark or light is no choice on the Mac: the system decides.
    expect(resolveTheme("dark", true, false)).toBe("light");
    expect(resolveTheme("redlight", true, false)).toBe("redlight");
    expect(resolveTheme("redlight", true, true)).toBe("redlight");
  });
});
