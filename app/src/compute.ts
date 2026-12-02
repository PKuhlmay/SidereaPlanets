// The CPUs field of the toolbar: the number of threads for all calculations. The backend (crates/session, compute.rs)
// holds the thread pool, one for all windows; this module reads the number of cores at the start, makes it the upper end
// of the field, starts the field at the number the pool uses now (all cores in the first window), and tells the backend whenever
// the value changes. The other windows are told by the backend and show the new value. The value is not saved in the project file:
// the number of cores belongs to the computer.

import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { reactive, watch } from "vue";
import { clampCpus, coreCount } from "./logic/cpus";
import { settings } from "./state";

// The design preview of dev builds runs in a plain browser; there is no backend to ask.
const inTauri = (): boolean => "__TAURI_INTERNALS__" in window;

/** The upper end of the CPUs field: the number of logical cores, once the backend has told it. */
export const cpu = reactive({ max: 1 });

/** Reads the number of cores, sets the field to all of them and keeps the backend in step with it from then on. */
export async function initCpus(): Promise<void> {
  if (!inTauri()) return;
  cpu.max = coreCount(await invoke<number>("cpu_count"));
  const inUse = clampCpus(await invoke<number>("cpus_in_use"), cpu.max);
  watch(
    () => settings.cpus,
    (value) => {
      // The field cuts typed values already; this catches everything else that sets the value.
      const clamped = clampCpus(value, cpu.max);
      if (clamped !== value) settings.cpus = clamped;
      else void invoke("set_cpus", { count: clamped });
    },
  );
  // Another window changed the number: the pool is shared, so this field follows.
  void listen<unknown>("cpus-changed", ({ payload }) => {
    if (typeof payload === "number" && Number.isInteger(payload)) settings.cpus = clampCpus(payload, cpu.max);
  });
  // The backend starts with all cores; a window that opens later finds the number a window set before.
  settings.cpus = inUse;
}
