import { beforeEach, describe, expect, it, vi } from "vitest";
import { nextTick } from "vue";
import { ADVANCED_CONTROLS_KEY, startAdvancedControlsStore } from "./advancedControls";
import { settings } from "./state";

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
});
