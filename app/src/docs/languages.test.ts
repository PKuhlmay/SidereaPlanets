import { describe, expect, it } from "vitest";
import { LANGUAGES, messagesOf } from "../i18n";
import { groupPages, pagesFor, parsePage, renderBody, type DocPage } from "./docs";

// The help pages exist in every language (PLANETS-28): the same pages, in the same order, with the same structure, and they link only to
// pages that exist. English is the source; the Help falls back to it for a page a language does not have.

const files = import.meta.glob("./pages/*/*.md", { query: "?raw", import: "default", eager: true }) as Record<string, string>;

/** The pages of one language as they sit in its folder, without the fallback to English. */
function own(language: string): DocPage[] {
  return Object.entries(files)
    .filter(([path]) => path.startsWith(`./pages/${language}/`))
    .map(([path, raw]) => parsePage(path.replace(/^.*\/(.+)\.md$/, "$1"), raw));
}

const english = own("en");
const slugs = english.map((p) => p.slug).sort();
const others = LANGUAGES.filter((l) => l.code !== "en").map((l) => l.code);

const count = (text: string, pattern: RegExp): number => text.match(pattern)?.length ?? 0;

describe("the help pages in English", () => {
  it("are the source: every other language has the same pages", () => {
    expect(slugs.length).toBeGreaterThanOrEqual(17);
  });
});

describe.each(others)("the help pages in %s", (code) => {
  const pages = own(code);
  const bySlug = new Map(pages.map((p) => [p.slug, p]));

  it("exist for every English page, and for no other", () => {
    expect(pages.map((p) => p.slug).sort()).toEqual(slugs);
  });

  it("keep the order of the English pages and name each group the same way", () => {
    const groups = new Map<string, string>();
    for (const en of english) {
      const page = bySlug.get(en.slug);
      expect(page?.order, `${code}/${en.slug}`).toBe(en.order);
      expect(page?.title.trim(), `${code}/${en.slug} title`).not.toBe("");
      const seen = groups.get(en.group);
      if (seen === undefined) groups.set(en.group, page?.group ?? "");
      else expect(page?.group, `${code}/${en.slug} group`).toBe(seen);
    }
    expect(new Set(groups.values()).size).toBe(groups.size);
  });

  it("link only to pages that exist and have the same links as English", () => {
    for (const en of english) {
      const body = bySlug.get(en.slug)?.body ?? "";
      const links = (text: string) => [...text.matchAll(/\]\(([a-z0-9-]+)\)/g)].map((m) => m[1]).sort();
      expect(body, `${code}/${en.slug}`).not.toContain("](#");
      expect(links(body), `${code}/${en.slug}`).toEqual(links(en.body));
      for (const slug of links(body)) expect(bySlug.has(slug), `${code}/${en.slug} links to ${slug}`).toBe(true);
    }
  });

  it("have the structure of the English page: headings, table rows, list items", () => {
    for (const en of english) {
      const body = bySlug.get(en.slug)?.body ?? "";
      expect(count(body, /^## /gm), `${code}/${en.slug} headings`).toBe(count(en.body, /^## /gm));
      expect(count(body, /^\|/gm), `${code}/${en.slug} table rows`).toBe(count(en.body, /^\|/gm));
      expect(count(body, /^(\d+\.|-) /gm), `${code}/${en.slug} list items`).toBe(count(en.body, /^(\d+\.|-) /gm));
    }
  });

  it("grey out the same table rows as English, with the phrase of the language", () => {
    const phrases = [String(messagesOf(code)["common.notAvailableYet"])];
    for (const en of english) {
      const body = bySlug.get(en.slug)?.body ?? "";
      const off = (html: string) => count(html, /<tr class="off">/g);
      expect(off(renderBody(body, phrases)), `${code}/${en.slug}`).toBe(off(renderBody(en.body)));
    }
  });
});

describe("pagesFor", () => {
  it("gives the page of the language, the English one where a language has none", () => {
    const sample = {
      "./pages/en/a.md": "---\ntitle: A\ngroup: G\norder: 1\n---\nEnglish a",
      "./pages/en/b.md": "---\ntitle: B\ngroup: G\norder: 2\n---\nEnglish b",
      "./pages/de/a.md": "---\ntitle: Ah\ngroup: Gr\norder: 1\n---\nDeutsch a",
      "./pages/de/orphan.md": "---\ntitle: X\ngroup: Gr\norder: 9\n---\nno English page",
    };
    const de = pagesFor(sample, "de");
    expect(de.map((p) => [p.slug, p.title])).toEqual([
      ["a", "Ah"],
      ["b", "B"],
    ]);
    expect(pagesFor(sample, "fr").map((p) => p.title)).toEqual(["A", "B"]);
    expect(groupPages(de).map((g) => g.name)).toEqual(["Gr", "G"]);
  });

  it("shows every page of every language the app has", () => {
    for (const { code } of LANGUAGES) expect(pagesFor(files, code).map((p) => p.slug).sort()).toEqual(slugs);
  });
});
