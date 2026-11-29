import { describe, expect, it } from "vitest";
import { parsePage, renderBody } from "./docs";
// @ts-expect-error type error without @types/node package
import { readFileSync } from "node:fs";

const files = import.meta.glob("./pages/step-stack.md", { query: "?raw", import: "default", eager: true }) as Record<string, string>;
const page = parsePage("step-stack", Object.values(files)[0]);
const stackStep = (readFileSync as (file: URL, encoding: "utf8") => string)(new URL("../components/StackStep.vue", import.meta.url), "utf8");

/** Options that work: the stack reads them (`StackSettings` in stack_commands.rs). */
const works = ["Use nearest points", "Correct geometry", "Even out frame brightness", "Stretch histogram after stacking", "Ignore edge pixels \\(px\\)"];
/** What the Stack step no longer offers (docs/stacking.md, "Nicht umgesetzt"): neither in the panel nor in the page. */
const removed = ["Resampling", "Drizzling", "Output size", "Smallest common area", "Largest area", "Use prefilters", "Codec", "Compression quality", "Frame size", "Compressed", "Method"];

describe("documentation of the step Stack", () => {
  it("lists the options that work as table rows that are not greyed out, Stretch histogram after stacking among them", () => {
    const html = renderBody(page.body);
    for (const name of works) {
      expect(html, name).toMatch(new RegExp(String.raw`<tr>\s*<td>${name}</td>`));
    }
    expect(html).not.toContain('<tr class="off">');
  });

  it("no longer mentions what was taken out of the step", () => {
    for (const word of removed) expect(page.body, word).not.toContain(word);
  });

  it("describes De-rotate images as working, not as a locked option", () => {
    const html = renderBody(page.body);
    expect(html).toMatch(/<tr>\s*<td>De-rotate images<\/td>\s*<td>off<\/td>\s*<td>Works\./);
    expect(page.body).not.toContain("locked for now");
    expect(page.body).not.toContain("Mac version");
    expect(page.body).not.toContain("the Windows version ignores it");
    expect(html).toContain("<h2");
    expect(page.body).toContain("## De-rotate images");
    for (const word of ["Planet", "Start time", "Camera angle (°)", "Mirrored image", "Too short to matter", "Span 3 min 12 s"]) {
      expect(page.body, word).toContain(word);
    }
  });

  it("no longer tells the reader that Resampling and Drizzling can be set", () => {
    expect(page.body).not.toContain("Resampling and Drizzling can be set");
    expect(page.body).not.toContain("appear next to it");
  });
});

describe("the step panel Stack", () => {
  // The line of the template that holds the label of an option.
  const line = (label: string): string => {
    const found = stackStep.split("\n").find((l) => l.includes(`>${label}</label>`));
    if (!found) throw new Error(`No line for ${label}`);
    return found;
  };

  it("offers no locked option and none of what was taken out", () => {
    expect(stackStep).not.toContain("Not available yet");
    // A static `disabled` attribute; `:disabled="…"` on the video buttons depends on the Align step and is fine.
    expect(stackStep).not.toMatch(/\sdisabled[\s/>]/);
    for (const word of removed) expect(stackStep, word).not.toContain(word);
    expect(stackStep).not.toContain("stackSize");
    expect(stackStep).not.toContain("compressQuality");
  });

  it("has Stretch histogram after stacking as a working check box", () => {
    expect(line("Stretch histogram after stacking")).toContain(`v-model="stack.stretchHistogram"`);
  });

  it("has De-rotate images as a working check box with its settings", () => {
    expect(line("De-rotate images")).toContain(`v-model="stack.derotate"`);
    expect(line("De-rotate images")).not.toContain("disabled");
    expect(line("Mirrored image")).toContain(`v-model="stack.mirrored"`);
    for (const text of [
      "Turns every frame back to the middle of the recording by the rotation of the planet, so that details at the edge of the disc stay sharp. Needs the date and time of the recording.",
      ">Planet<",
      "The planet in the recording: it decides how fast it turns and how flattened it is.",
      "Start time",
      "When the first frame was taken, in the time zone of this computer. The file has no time for its frames.",
      " · taken from the file date, check it",
      "Enter date and time of the first frame, every part of the field",
      "Camera angle (°)",
      "How far the camera was turned, in degrees counter-clockwise on the screen. 0 means celestial north is up in the picture.",
      "The picture is a mirror image, as a single mirror in the light path makes it: east is on the right when north is up.",
      "The file has a time for every frame.",
    ]) {
      expect(stackStep, text).toContain(text);
    }
  });

  it("leaves the options that work switchable", () => {
    for (const label of ["Correct geometry", "Even out frame brightness", "Stretch histogram after stacking", "Sort by quality"]) {
      expect(line(label), label).not.toContain("disabled");
      expect(line(label), label).toContain("v-model");
    }
  });
});
