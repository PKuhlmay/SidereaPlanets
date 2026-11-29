import { describe, expect, it } from "vitest";
import { t } from "../i18n";
// @ts-expect-error type error without @types/node package
import { readdirSync, readFileSync } from "node:fs";

// Buttons of the step panels whose function does not exist yet are locked and say so, like the locked options of the
// Stack step (stack-pages.test.ts). They must not be clickable just to report "not available yet" in the status bar.

const read = (name: string): string => (readFileSync as (file: URL, encoding: "utf8") => string)(new URL(`../components/${name}`, import.meta.url), "utf8");
const waveletsStep = read("WaveletsStep.vue");
const alignStep = read("AlignStep.vue");

/** The lines of a template that hold a button whose label is this message (`{{ t('key') }}`). */
const lines = (source: string, key: string): string[] => source.split("\n").filter((l) => l.includes(`>{{ t('${key}') }}</button>`));

describe("the step panel Wavelets", () => {
  it("locks Realign with Processed and does not run an action for it", () => {
    const [line, ...others] = lines(waveletsStep, "wavelets.realign");
    expect(others).toEqual([]);
    expect(line).toContain("disabled");
    expect(line).not.toContain("@click");
    expect(line).not.toContain(":disabled");
  });

  it("marks Realign with Processed as not available yet, in a tooltip and in a note next to it", () => {
    expect(waveletsStep).toMatch(
      /:title="t\('common\.notAvailableYet'\)">\s*<button[^>]*>\{\{ t\('wavelets\.realign'\) \}\}<\/button>\s*<span class="factor">\{\{ t\('common\.notAvailableYet'\) \}\}<\/span>/,
    );
  });

  it("locks the Preview button of every layer and says why in its tooltip", () => {
    const line = waveletsStep.split("\n").find((l) => l.includes("t('wavelets.layer.previewLocked', { index: i + 1 })"));
    expect(line).toBeDefined();
    expect(line).toContain(" disabled>");
    expect(line).not.toContain("@click");
  });

  it("locks Stack Again and the list of saved schemes with the tooltip Not available yet", () => {
    const [stackAgain] = lines(waveletsStep, "wavelets.stackAgain");
    expect(stackAgain).toContain(`:title="t('common.notAvailableYet')" disabled>`);
    expect(waveletsStep).toMatch(/<select[^>]*:aria-label="t\('wavelets\.schemes\.listAria'\)" :title="t\('common\.notAvailableYet'\)" disabled>/);
  });

  it("leaves the buttons that work clickable", () => {
    for (const key of ["wavelets.schemes.load", "wavelets.schemes.save"]) {
      const [line] = lines(waveletsStep, key);
      expect(line, key).toContain("@click");
      expect(line, key).not.toContain("disabled");
    }
  });
});

describe("the step panel Align", () => {
  // The panel writes its messages as `t("key")` in text and `t('key')` in attributes.
  const text = (key: string): string => `{{ t("${key}") }}`;
  const button = (source: string, key: string): string[] => source.split("\n").filter((l) => l.includes(`>${text(key)}</button>`));

  it("locks No Align for good, not only until Align ran", () => {
    const [line, ...others] = button(alignStep, "align.noAlign.label");
    expect(others).toEqual([]);
    expect(line).toContain(" disabled ");
    expect(line).not.toContain("@click");
    expect(line).not.toContain(":disabled");
  });

  it("marks No Align as not available yet in a tooltip and in a note", () => {
    expect(alignStep).toMatch(/<button type="button" disabled :title="t\('common\.notAvailableYet'\)">\{\{ t\("align\.noAlign\.label"\) \}\}<\/button>/);
    expect(alignStep).toContain(`t("common.unavailableMessage", { action: t("align.noAlign.label") })`);
    expect(t("common.unavailableMessage", { action: t("align.noAlign.label") })).toBe("No Align: not available yet");
  });

  it("leaves Scan Frames clickable before Align, with a tooltip that says what it does", () => {
    const [line, ...others] = button(alignStep, "align.scanFrames.label");
    expect(others).toEqual([]);
    expect(line).toContain(`@click="runAction('scanFrames')"`);
    expect(line).toContain(':disabled="!canScan"');
    expect(line).toContain(':title="scanHelp"');
    expect(line).not.toContain("notAvailableYet");
  });

  it("locks Show alignment with a tooltip and a note, and leaves Estimate rotation free", () => {
    expect(alignStep).toMatch(
      /:title="t\('common\.notAvailableYet'\)">\s*<label class="chk"><input type="checkbox" disabled \/>\{\{ t\("align\.showAlignment\.label"\) \}\}<\/label>\s*<span class="factor">\{\{ t\("common\.notAvailableYet"\) \}\}<\/span>/,
    );
    const line = alignStep.split("\n").find((l) => l.includes(`${text("align.estimateRotation.label")}</label>`));
    expect(line).toContain('v-model="align.estimateRotation"');
    expect(line).not.toContain("disabled");
  });

  it("leaves Align by center of gravity and its Brightness threshold free", () => {
    const line = alignStep.split("\n").find((l) => l.includes(`${text("align.centreOfGravity.label")}</label>`));
    expect(line).toBeDefined();
    expect(line).toContain('v-model="align.centreOfGravity"');
    expect(line).not.toContain("disabled");
    expect(alignStep).not.toMatch(/notAvailableYet[^\n]*\n[^\n]*align\.centreOfGravity\.label/);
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
