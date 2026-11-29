import { describe, expect, it } from "vitest";
// @ts-expect-error type error without @types/node package
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { AREAS } from "../locales/en";
import { LANGUAGES, type Language, type Message } from "./index";

// The language files (PLANETS-28): the five languages have the same files, the same keys, the same placeholders and the same kinds of
// message. English is the source; a key that is missing or different in another language is a bug of the translation.

type Table = Record<string, Message>;
const dir = (language: string): URL => new URL(`../locales/${language}/`, import.meta.url);
const list = (url: URL): string[] => (readdirSync as (path: URL) => string[])(url);
const read = (url: URL): string => (readFileSync as (path: URL, encoding: "utf8") => string)(url, "utf8");

/** The messages of a language by file. */
function load(language: Language): Record<string, Table> {
  const files: Record<string, Table> = {};
  for (const file of list(dir(language)).filter((f) => f.endsWith(".json"))) {
    files[file.replace(/\.json$/, "")] = JSON.parse(read(new URL(file, dir(language)))) as Table;
  }
  return files;
}

const placeholders = (message: Message): string[] => {
  const texts = typeof message === "string" ? [message] : Object.values(message);
  const found = texts.flatMap((text) => [...text.matchAll(/\{(\w+)\}/g)].map((m) => m[1]));
  // A plural form may spell a one out ("one frame") instead of naming {count}.
  return [...new Set(typeof message === "string" ? found : found.filter((name) => name !== "count"))].sort();
};

const english = load("en");
const others = LANGUAGES.filter((l) => l.code !== "en").map((l) => l.code);

describe("the files of the languages", () => {
  it("are the areas that locales/en.ts imports, in every language", () => {
    for (const { code } of LANGUAGES) {
      expect(list(dir(code)).filter((f) => f.endsWith(".json")).sort(), code).toEqual(AREAS.map((a) => `${a}.json`).sort());
    }
  });

  it("start every key with the name of their file, and use no key twice", () => {
    const seen = new Set<string>();
    for (const [area, table] of Object.entries(english)) {
      for (const key of Object.keys(table)) {
        expect(key.startsWith(`${area}.`), `${key} in ${area}.json`).toBe(true);
        expect(seen.has(key), `${key} twice`).toBe(false);
        seen.add(key);
      }
    }
  });

  it("have no empty message", () => {
    for (const { code } of LANGUAGES) {
      for (const [area, table] of Object.entries(load(code))) {
        for (const [key, message] of Object.entries(table)) {
          const texts = typeof message === "string" ? [message] : Object.values(message);
          expect(texts.every((text) => text.trim() !== ""), `${code}: ${area}.json ${key}`).toBe(true);
        }
      }
    }
  });
});

describe.each(others)("the language %s", (code) => {
  const table = load(code);

  it("has the same keys as English in every file", () => {
    for (const area of AREAS) {
      expect(Object.keys(table[area] ?? {}).sort(), `${code}/${area}.json`).toEqual(Object.keys(english[area]).sort());
    }
  });

  it("has the same placeholders as English in every message", () => {
    for (const area of AREAS) {
      for (const [key, message] of Object.entries(english[area])) {
        expect(placeholders(table[area]?.[key] ?? ""), `${code}: ${key}`).toEqual(placeholders(message));
      }
    }
  });

  it("has a plural where English has one, with forms the language knows", () => {
    const categories = new Intl.PluralRules(code).resolvedOptions().pluralCategories;
    for (const area of AREAS) {
      for (const [key, message] of Object.entries(english[area])) {
        const own = table[area]?.[key];
        expect(typeof own, `${code}: ${key}`).toBe(typeof message);
        if (typeof own === "object") {
          expect(Object.keys(own).every((form) => categories.includes(form as Intl.LDMLPluralRule)), `${code}: ${key}`).toBe(true);
          expect(typeof own.other, `${code}: ${key}`).toBe("string");
        }
      }
    }
  });
});

describe("the block list of names", () => {
  // The block list lives in re-local/ (not in git); without it the test has nothing to read.
  const url = new URL("../../../re-local/forbidden-terms.txt", import.meta.url);
  const present = (existsSync as (path: URL) => boolean)(url);

  it.skipIf(!present)("appears in no language file", () => {
    const terms = read(url)
      .split("\n")
      .filter((line) => line.trim() !== "")
      // One term or regular expression per line; a hit in any language file fails.
      .map((line) => new RegExp(line, "i"));
    for (const { code } of LANGUAGES) {
      for (const [area, table] of Object.entries(load(code))) {
        const text = JSON.stringify(table);
        for (const term of terms) expect(term.test(text), `${code}/${area}.json: ${term}`).toBe(false);
      }
    }
  });
});
