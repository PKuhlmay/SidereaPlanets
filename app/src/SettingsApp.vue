<script setup lang="ts">
import { emit, listen, type UnlistenFn } from "@tauri-apps/api/event";
import { onBeforeUnmount, onMounted, reactive } from "vue";
import NumberField from "./components/NumberField.vue";
import { PROCESSING_AREAS } from "./logic/settings";
import {
  SETTINGS_CHANGE_EVENT,
  SETTINGS_REQUEST_EVENT,
  SETTINGS_STATE_EVENT,
  type SettingsChange,
  type SettingsSnapshot,
} from "./logic/settingsSync";
import { closeSettings } from "./settingsWindow";

// The Settings window of the Mac (Cmd+,). It holds no settings of its own: the main window does. This page shows the last state the
// main window sent and sends every change back (settingsBridge.ts), so that both windows always show the same values.
const inTauri = "__TAURI_INTERNALS__" in window;
const state = reactive<SettingsSnapshot>({ cpus: 1, maxCpus: 1, processingArea: 512, advancedControls: false, showUsage: true, autoUpdates: true });

function change(next: SettingsChange) {
  // The window follows at once; the answer of the main window then confirms it, or corrects a value that was cut.
  Object.assign(state, { [next.key]: next.value });
  if (inTauri) void emit(SETTINGS_CHANGE_EVENT, next);
}

const checked = (event: Event) => (event.target as HTMLInputElement).checked;

const unlisten: UnlistenFn[] = [];
function onKey(event: KeyboardEvent) {
  if (event.key === "Escape") void closeSettings();
}
onMounted(async () => {
  document.title = "Settings";
  window.addEventListener("keydown", onKey);
  if (!inTauri) return;
  unlisten.push(await listen<SettingsSnapshot>(SETTINGS_STATE_EVENT, ({ payload }) => Object.assign(state, payload)));
  await emit(SETTINGS_REQUEST_EVENT);
});
onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKey);
  unlisten.forEach((stop) => stop());
});

const areaLabel = (size: number) => `${size} × ${size} px`;
</script>

<template>
  <main class="settings" aria-label="Settings">
    <section class="grp" aria-labelledby="grp-calculation">
      <h2 id="grp-calculation" class="gh">Calculation</h2>
      <label class="row" title="CPU cores to use for all calculations">
        <span>CPUs</span>
        <NumberField
          :model-value="state.cpus"
          :min="1"
          :max="state.maxCpus"
          :width="66"
          label="CPU cores to use"
          @update:model-value="change({ key: 'cpus', value: $event })"
        />
      </label>
      <p class="hint">At the start all {{ state.maxCpus }} logical cores of this computer are used. A change applies to the next calculation.</p>
      <label class="row" title="Size of the square in the middle of the image that the Wavelets preview calculates. Smaller is faster.">
        <span>Preview Area</span>
        <select
          :value="state.processingArea"
          aria-label="Preview Area"
          @change="change({ key: 'processingArea', value: Number(($event.target as HTMLSelectElement).value) })"
        >
          <option v-for="size in PROCESSING_AREAS" :key="size" :value="size">{{ areaLabel(size) }}</option>
        </select>
      </label>
    </section>

    <section class="grp" aria-labelledby="grp-window">
      <h2 id="grp-window" class="gh">Window</h2>
      <label class="chk" title="Opens the Advanced section of every step">
        <input type="checkbox" :checked="state.advancedControls" @change="change({ key: 'advancedControls', value: checked($event) })" />
        Show Advanced Controls
      </label>
      <label class="chk" title="CPU load of this app as a share of all cores and the memory it holds, at the left end of the status bar">
        <input type="checkbox" :checked="state.showUsage" @change="change({ key: 'showUsage', value: checked($event) })" />
        Show CPU and Memory Usage
      </label>
    </section>

    <section class="grp" aria-labelledby="grp-updates">
      <h2 id="grp-updates" class="gh">Updates</h2>
      <label class="chk" title="Look for a new version when the app starts, at most once a day">
        <input type="checkbox" :checked="state.autoUpdates" @change="change({ key: 'autoUpdates', value: checked($event) })" />
        Check for updates automatically
      </label>
    </section>
  </main>
</template>

<style scoped>
.settings {
  height: 100vh;
  padding: 4px 20px 20px;
  overflow: auto;
  background: var(--panel);
}
.gh {
  margin: 0 0 4px;
  font-size: var(--fs);
}
.hint {
  margin: 0 0 8px;
  font-size: var(--fs-s);
  color: var(--muted);
}
</style>
