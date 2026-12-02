import { parse } from "vue/compiler-sfc";
import { describe, expect, it } from "vitest";
// @ts-expect-error node:fs has no types in the frontend project; the tests run in Node.
import { readFileSync } from "node:fs";

const globalStyles = (readFileSync as (file: URL, encoding: "utf8") => string)(new URL("./styles.css", import.meta.url), "utf8");

// A class that the global stylesheet animates must not be the name of a component's own element as well: the global rule reaches
// that element too. The step panel's busy spinner was called `.spin` like the arrow box of the number fields, so every number field
// turned round and round.

const components = import.meta.glob("./**/*.vue", { query: "?raw", import: "default", eager: true }) as Record<string, string>;

/** The classes of the global stylesheet whose rules carry an animation. */
function animatedGlobalClasses(css: string): Set<string> {
  const classes = new Set<string>();
  for (const [, selectors, body] of css.matchAll(/([^{}]+)\{([^{}]*)\}/g)) {
    if (!/\banimation(-name)?\s*:/.test(body)) continue;
    for (const [, name] of selectors.matchAll(/\.([\w-]+)/g)) classes.add(name);
  }
  return classes;
}

/** The classes a component styles in its own scoped style blocks. */
function scopedClasses(file: string, source: string): string[] {
  const { descriptor } = parse(source, { filename: file });
  return descriptor.styles
    .filter((style) => style.scoped)
    .flatMap((style) => [...style.content.matchAll(/\.([a-zA-Z][\w-]*)/g)].map((match) => match[1]));
}

describe("animated global classes", () => {
  it("are found", () => {
    expect(animatedGlobalClasses(globalStyles).size).toBeGreaterThan(0);
  });

  it("are not reused as class names of a component's own elements", () => {
    const animated = animatedGlobalClasses(globalStyles);
    const clashes = Object.entries(components).flatMap(([file, source]) =>
      [...new Set(scopedClasses(file, source))].filter((name) => animated.has(name)).map((name) => `${file}: .${name}`),
    );
    expect(clashes).toEqual([]);
  });
});
