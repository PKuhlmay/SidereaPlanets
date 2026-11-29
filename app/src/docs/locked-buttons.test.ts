import { describe, expect, it } from "vitest";
// @ts-expect-error type error without @types/node package
import { readdirSync, readFileSync } from "node:fs";

// Buttons of the step panels whose function does not exist yet are locked and say so, like the locked options of the
// Stack step (stack-pages.test.ts). They must not be clickable just to report "not available yet" in the status bar.

const read = (name: string): string => (readFileSync as (file: URL, encoding: "utf8") => string)(new URL(`../components/${name}`, import.meta.url), "utf8");
const waveletsStep = read("WaveletsStep.vue");
const alignStep = read("AlignStep.vue");

/** The lines of a template that hold a button with this label. */
const lines = (source: string, label: string): string[] => source.split("\n").filter((l) => l.includes(`>${label}</button>`));

describe("the step panel Wavelets", () => {
  it("locks Realign with Processed and does not run an action for it", () => {
    const [line, ...others] = lines(waveletsStep, "Realign with Processed");
    expect(others).toEqual([]);
    expect(line).toContain("disabled");
    expect(line).not.toContain("@click");
    expect(line).not.toContain(":disabled");
  });

  it("marks Realign with Processed as not available yet, in a tooltip and in a note next to it", () => {
    expect(waveletsStep).toMatch(/title="Not available yet">\s*<button[^>]*>Realign with Processed<\/button>\s*<span class="factor">Not available yet<\/span>/);
  });

  it("locks the Preview button of every layer and says why in its tooltip", () => {
    const line = waveletsStep.split("\n").find((l) => l.includes("`Preview layer ${i + 1}: Not available yet`"));
    expect(line).toBeDefined();
    expect(line).toContain(" disabled>");
    expect(line).not.toContain("@click");
  });

  it("locks Stack Again and the list of saved schemes with the tooltip Not available yet", () => {
    const [stackAgain] = lines(waveletsStep, "Stack Again");
    expect(stackAgain).toContain(`title="Not available yet" disabled>`);
    expect(waveletsStep).toMatch(/<select[^>]*aria-label="Saved schemes" title="Not available yet" disabled>/);
  });

  it("leaves the buttons that work clickable", () => {
    for (const label of ["Load Scheme…", "Save Scheme…"]) {
      const [line] = lines(waveletsStep, label);
      expect(line, label).toContain("@click");
      expect(line, label).not.toContain("disabled");
    }
  });
});

describe("the step panel Align", () => {
  it("locks No Align for good, not only until Align ran", () => {
    const [line, ...others] = lines(alignStep, "No Align");
    expect(others).toEqual([]);
    expect(line).toContain(" disabled ");
    expect(line).not.toContain("@click");
    expect(line).not.toContain(":disabled");
  });

  it("marks No Align as not available yet in a tooltip and in a note", () => {
    expect(alignStep).toMatch(/<button type="button" disabled title="Not available yet">No Align<\/button>/);
    expect(alignStep).toContain("No Align: not available yet");
  });

  it("leaves Scan Frames clickable before Align, with a tooltip that says what it does", () => {
    const [line, ...others] = lines(alignStep, "Scan Frames");
    expect(others).toEqual([]);
    expect(line).toContain(`@click="runAction('scanFrames')"`);
    expect(line).toContain(':disabled="!canScan"');
    expect(line).toContain(':title="scanHelp"');
    expect(line).not.toContain("Not available yet");
  });

  it("locks Show alignment with a tooltip and a note, and leaves Estimate rotation free", () => {
    expect(alignStep).toMatch(
      /title="Not available yet">\s*<label class="chk"><input type="checkbox" disabled \/>Show alignment<\/label>\s*<span class="factor">Not available yet<\/span>/,
    );
    const line = alignStep.split("\n").find((l) => l.includes("Estimate rotation</label>"));
    expect(line).toContain('v-model="align.estimateRotation"');
    expect(line).not.toContain("disabled");
  });

  it("leaves Align by center of gravity and its Brightness threshold free", () => {
    const line = alignStep.split("\n").find((l) => l.includes("Align by center of gravity</label>"));
    expect(line).toBeDefined();
    expect(line).toContain('v-model="align.centreOfGravity"');
    expect(line).not.toContain("disabled");
    expect(alignStep).not.toMatch(/Not available yet[^\n]*\n[^\n]*Align by center of gravity/);
    expect(alignStep).toMatch(/<NumberField v-model="align.brightnessThreshold" :min="0" :max="255" :disabled="!align.centreOfGravity"/);
  });
});

describe("the actions without a function", () => {
  const components = (readdirSync as (dir: URL) => string[])(new URL("../components/", import.meta.url)).filter((f) => f.endsWith(".vue"));

  it("are not run by any button of the step panels any more", () => {
    for (const id of ["realign", "noAlign", "previewLayer"]) {
      const users = components.filter((f) => read(f).includes(`runAction('${id}')`));
      expect(users, id).toEqual([]);
    }
  });
});
