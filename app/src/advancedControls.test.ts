import { beforeEach, describe, expect, it, vi } from "vitest";
import { nextTick } from "vue";
import { ADVANCED_CONTROLS_KEY, startAdvancedControlsStore } from "./advancedControls";
import { settings } from "./state";
import { advancedOpen } from "./steps";
import { viewSteps } from "./logic/workflow";

// Show Advanced Controls is one setting for all windows: the stored value comes back at the start and a change in another window
// (the `storage` event) is taken over; a change here is stored for the others.

type Listener = (event: { key: string | null }) => void;

const storage = new Map<string, string>();
const listeners: Listener[] = [];

vi.stubGlobal("localStorage", {
  getItem: (key: string) => storage.get(key) ?? null,
  setItem: (key: string, value: string) => void storage.set(key, value),
});
vi.stubGlobal("window", { addEventListener: (type: string, listener: Listener) => type === "storage" && listeners.push(listener) });

/** Another window wrote `value` under the key: the storage holds it and this window gets the event. */
function otherWindowWrites(value: string): void {
  storage.set(ADVANCED_CONTROLS_KEY, value);
  listeners.forEach((listener) => listener({ key: ADVANCED_CONTROLS_KEY }));
}

describe("Show Advanced Controls", () => {
  beforeEach(() => {
    storage.clear();
    listeners.length = 0;
    settings.menu.advancedControls = false;
    viewSteps.forEach((step) => (advancedOpen[step.id] = true));
  });

  it("is off when nothing is stored", () => {
    startAdvancedControlsStore();
    expect(settings.menu.advancedControls).toBe(false);
  });

  it("comes back at the start, so that a new window starts like the others", () => {
    storage.set(ADVANCED_CONTROLS_KEY, "on");
    startAdvancedControlsStore();
    expect(settings.menu.advancedControls).toBe(true);
  });

  it("is stored when it changes, for the other windows", async () => {
    startAdvancedControlsStore();
    settings.menu.advancedControls = true;
    await nextTick();
    expect(storage.get(ADVANCED_CONTROLS_KEY)).toBe("on");
    settings.menu.advancedControls = false;
    await nextTick();
    expect(storage.get(ADVANCED_CONTROLS_KEY)).toBe("off");
  });

  it("follows a change that another window made", () => {
    startAdvancedControlsStore();
    otherWindowWrites("on");
    expect(settings.menu.advancedControls).toBe(true);
    otherWindowWrites("off");
    expect(settings.menu.advancedControls).toBe(false);
  });

  // Only ticking the box in this window opens the sections; the remembered value and a change in another window just set the box.
  it("keeps a section closed by hand when the stored value comes back at the start", async () => {
    storage.set(ADVANCED_CONTROLS_KEY, "on");
    advancedOpen.stack = false;
    startAdvancedControlsStore();
    await nextTick();
    expect(settings.menu.advancedControls).toBe(true);
    expect(advancedOpen.stack).toBe(false);
  });

  it("takes the tick of another window without opening or closing the sections of this one", async () => {
    startAdvancedControlsStore();
    advancedOpen.stack = false;
    otherWindowWrites("on");
    await nextTick();
    expect(settings.menu.advancedControls).toBe(true);
    expect(advancedOpen.stack).toBe(false);
  });

  it("opens every section when the user ticks the box in this window", async () => {
    startAdvancedControlsStore();
    viewSteps.forEach((step) => (advancedOpen[step.id] = false));
    settings.menu.advancedControls = true;
    await nextTick();
    expect(viewSteps.map((step) => advancedOpen[step.id])).toEqual(viewSteps.map(() => true));
  });
});
