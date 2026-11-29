import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { applyLanguage, initLanguage, isLanguage, language, LANGUAGE_STORAGE_KEY, LANGUAGES, messagesOf, pickLanguage, setLanguage, t } from "./index";
import { dateText, decimalSeparator, decimalText, looseDecimalText, wholeText } from "./format";
import { isMachineTranslated } from "./translation";

afterEach(() => {
  applyLanguage("en");
  vi.unstubAllGlobals();
});

describe("the languages", () => {
  it("are English, German, French, Italian and Spanish, each named in its own language", () => {
    expect(LANGUAGES.map((l) => [l.code, l.name])).toEqual([
      ["en", "English"],
      ["de", "Deutsch"],
      ["fr", "Français"],
      ["it", "Italiano"],
      ["es", "Español"],
    ]);
  });

  it("start in English", () => {
    expect(language.value).toBe("en");
    expect(isLanguage("de")).toBe(true);
    expect(isLanguage("nl")).toBe(false);
  });

  it("mark French, Italian and Spanish as machine translations, not English and German", () => {
    expect(["en", "de", "fr", "it", "es"].map((code) => isMachineTranslated(code as "en"))).toEqual([false, false, true, true, true]);
  });
});

describe("pickLanguage", () => {
  it("takes the first preference the app has, by its main language", () => {
    expect(pickLanguage(["de-DE", "en-US"])).toBe("de");
    expect(pickLanguage(["nl-NL", "fr-CA", "de"])).toBe("fr");
    expect(pickLanguage(["es_MX"])).toBe("es");
    expect(pickLanguage(["IT"])).toBe("it");
  });

  it("falls back to English", () => {
    expect(pickLanguage(["nl-NL", "ja"])).toBe("en");
    expect(pickLanguage([])).toBe("en");
  });
});

describe("t", () => {
  it("fills placeholders and picks the plural form of the language", () => {
    expect(t("common.frames", { count: 1 })).toBe("1 frame");
    expect(t("common.frames", { count: 10 })).toBe("10 frames");
    expect(t("common.failed", { what: "Align", error: "boom" })).toBe("Align failed: boom");
  });

  it("follows the language when it changes", () => {
    const root = { lang: "" };
    vi.stubGlobal("document", { documentElement: root });
    const english = t("toolbar.cancel");
    applyLanguage("de");
    expect(language.value).toBe("de");
    expect(messagesOf("de")["toolbar.cancel"]).toBeDefined();
    expect(root.lang).toBe("de");
    applyLanguage("en");
    expect(t("toolbar.cancel")).toBe(english);
  });

  it("gives a key that exists nowhere back as it is, and leaves a placeholder without a value alone", () => {
    // @ts-expect-error not a key of the language files
    expect(t("no.such.key")).toBe("no.such.key");
    expect(t("common.failed", { what: "Align" })).toBe("Align failed: {error}");
  });
});

describe("setLanguage and initLanguage", () => {
  const store = new Map<string, string>();
  beforeEach(() => {
    store.clear();
    vi.stubGlobal("localStorage", { getItem: (k: string) => store.get(k) ?? null, setItem: (k: string, v: string) => void store.set(k, v) });
  });

  it("remember the choice", () => {
    setLanguage("fr");
    expect(language.value).toBe("fr");
    expect(store.get(LANGUAGE_STORAGE_KEY)).toBe("fr");
    applyLanguage("en");
    expect(initLanguage()).toBe("fr");
  });

  it("follow the language of the system when nothing was chosen, English when it is none of the five", () => {
    vi.stubGlobal("navigator", { languages: ["it-IT", "en"], language: "it-IT" });
    expect(initLanguage()).toBe("it");
    vi.stubGlobal("navigator", { languages: ["nl-NL"], language: "nl-NL" });
    expect(initLanguage()).toBe("en");
  });

  it("ignore a stored value that is not a language", () => {
    store.set(LANGUAGE_STORAGE_KEY, "klingon");
    vi.stubGlobal("navigator", { languages: ["es"], language: "es" });
    expect(initLanguage()).toBe("es");
  });
});

describe("numbers and dates in the language", () => {
  it("use the decimal comma of German and the point of English", () => {
    expect(decimalText(1.5, 2)).toBe("1.50");
    expect(looseDecimalText(2, 2)).toBe("2");
    expect(looseDecimalText(2.5, 2)).toBe("2.5");
    expect(decimalSeparator()).toBe(".");
    applyLanguage("de");
    expect(decimalText(1.5, 2)).toBe("1,50");
    expect(looseDecimalText(2.5, 2)).toBe("2,5");
    expect(decimalSeparator()).toBe(",");
    applyLanguage("fr");
    expect(decimalText(0.5, 1)).toBe("0,5");
  });

  it("group thousands only where asked", () => {
    expect(decimalText(12345.6, 1)).toBe("12345.6");
    expect(wholeText(12345)).toBe("12,345");
    applyLanguage("de");
    expect(wholeText(12345)).toBe("12.345");
  });

  it("write a date the way the language does", () => {
    const seconds = Date.UTC(2026, 10, 29, 12) / 1000;
    expect(dateText(seconds)).toMatch(/Nov(ember)? 29, 2026/);
    applyLanguage("de");
    expect(dateText(seconds)).toBe("29.11.2026");
  });
});
