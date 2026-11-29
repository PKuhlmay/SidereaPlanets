import { compileStyle, parse } from "vue/compiler-sfc";
import { describe, expect, it } from "vitest";

// A scoped style of a component must never style the page root. Vue turns `:global(:root.mac) .spin` into plain `:root.mac` and
// drops the rest, so the rules meant for a small control land on <html>: in 1.1.0 that shrank and turned the whole window into an
// empty page on the Mac.

const components = import.meta.glob("./**/*.vue", { query: "?raw", import: "default", eager: true }) as Record<string, string>;

/** The selectors of the compiled scoped styles of a component that address the root element alone. */
function rootSelectors(file: string, source: string): string[] {
  const { descriptor } = parse(source, { filename: file });
  return descriptor.styles
    .filter((style) => style.scoped)
    .flatMap((style) => {
      const { code } = compileStyle({ source: style.content, filename: file, id: "data-v-test", scoped: true });
      return [...code.matchAll(/(^|})\s*([^{}@]+?)\s*\{/g)]
        .flatMap((match) => match[2].split(","))
        .map((selector) => selector.trim())
        .filter((selector) => /^(:root|html)(\.[\w-]+)*$/.test(selector));
    });
}

describe("scoped component styles", () => {
  it("are found", () => {
    expect(Object.keys(components).length).toBeGreaterThan(10);
  });

  it("never style the root element of the page", () => {
    const offending = Object.entries(components).flatMap(([file, source]) =>
      rootSelectors(file, source).map((selector) => `${file}: ${selector}`),
    );
    expect(offending).toEqual([]);
  });
});
