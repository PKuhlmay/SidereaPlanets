import { describe, expect, it } from "vitest";
import { t, type MessageKey } from "../i18n";
import { parsePage, renderBody } from "./docs";
// @ts-expect-error type error without @types/node package
import { readFileSync } from "node:fs";

const files = import.meta.glob("./pages/en/step-stack.md", { query: "?raw", import: "default", eager: true }) as Record<string, string>;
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
  // The line of the template that holds the label of an option, written as the message `{{ t('key') }}`.
  const line = (key: string): string => {
    const found = stackStep.split("\n").find((l) => l.includes(`>{{ t('${key}') }}</label>`));
    if (!found) throw new Error(`No line for ${key}`);
    return found;
  };

  it("offers no locked option and none of what was taken out", () => {
    expect(stackStep).not.toContain("Not available yet");
    expect(stackStep).not.toContain("notAvailableYet");
    // A static `disabled` attribute; `:disabled="…"` on the video buttons depends on the Align step and is fine.
    expect(stackStep).not.toMatch(/\sdisabled[\s/>]/);
    for (const word of removed) expect(stackStep, word).not.toContain(word);
    expect(stackStep).not.toContain("stackSize");
    expect(stackStep).not.toContain("compressQuality");
  });

  it("has Stretch histogram after stacking as a working check box", () => {
    expect(line("stack.stretch.label")).toContain(`v-model="stack.stretchHistogram"`);
    expect(t("stack.stretch.label")).toBe("Stretch histogram after stacking");
  });

  it("has De-rotate images as a working check box with its settings", () => {
    expect(line("derotation.enable.label")).toContain(`v-model="stack.derotate"`);
    expect(line("derotation.enable.label")).not.toContain("disabled");
    expect(line("derotation.mirrored.label")).toContain(`v-model="stack.mirrored"`);
    // The panel shows these messages; their English text is what the user reads.
    const shown: [MessageKey, string][] = [
      ["derotation.enable.tip", "Turns every frame back to the middle of the recording by the rotation of the planet, so that details at the edge of the disk stay sharp. Needs the date and time of the recording."],
      ["derotation.planet.label", "Planet"],
      ["derotation.planet.tip", "The planet in the recording: it decides how fast it turns and how flattened it is."],
      ["derotation.startTime.label", "Start time"],
      ["derotation.startTime.tip", "When the first frame was taken, in the time zone of this computer. The file has no time for its frames."],
      ["derotation.startTime.prompt", "Enter date and time of the first frame, every part of the field"],
      ["derotation.cameraAngle.label", "Camera angle (°)"],
      ["derotation.cameraAngle.tip", "How far the camera was turned, in degrees counter-clockwise on the screen. 0 means celestial north is up in the picture."],
      ["derotation.mirrored.tip", "The picture is a mirror image, as a single mirror in the light path makes it: east is on the right when north is up."],
      ["derotation.timestamps.note", "The file has a time for every frame."],
    ];
    for (const [key, english] of shown) {
      expect(stackStep, key).toContain(`t('${key}')`);
      expect(t(key), key).toBe(english);
    }
    expect(stackStep).toContain("'derotation.startTime.utcGuess'");
    expect(t("derotation.startTime.utcGuess", { time: "2026-11-12 08:38 UTC" })).toBe("2026-11-12 08:38 UTC · taken from the file date, check it");
  });

  it("leaves the options that work switchable", () => {
    for (const key of ["stack.correctGeometry.label", "stack.normalize.label", "stack.stretch.label", "stack.avi.sortQuality.label"]) {
      expect(line(key), key).not.toContain("disabled");
      expect(line(key), key).toContain("v-model");
    }
  });
});
