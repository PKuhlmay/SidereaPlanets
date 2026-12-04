<script setup lang="ts">
import { emit, listen, type UnlistenFn } from "@tauri-apps/api/event";
import { onBeforeUnmount, onMounted, reactive } from "vue";
import NumberField from "./components/NumberField.vue";
import { language, LANGUAGES, t, isLanguage } from "./i18n";
import { chooseLanguage, keepWindowTitle } from "./i18n/native";
import { PROCESSING_AREAS } from "./logic/settings";
import {
  SETTINGS_CHANGE_EVENT,
  SETTINGS_REQUEST_EVENT,
  SETTINGS_STATE_EVENT,
  type SettingsChange,
  type SettingsSnapshot,
} from "./logic/settingsSync";
import { closeSettings } from "./settingsWindow";
import { theme } from "./state";
import { setRedLight } from "./theme";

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
  keepWindowTitle(() => t("settings.title"));
  window.addEventListener("keydown", onKey);
  if (!inTauri) return;
  unlisten.push(await listen<SettingsSnapshot>(SETTINGS_STATE_EVENT, ({ payload }) => Object.assign(state, payload)));
  await emit(SETTINGS_REQUEST_EVENT);
});
onBeforeUnmount(() => {
  window.removeEventListener("keydown", onKey);
  unlisten.forEach((stop) => stop());
});

const areaLabel = (size: number) => t("settings.previewAreaValue", { size });

function onLanguage(event: Event) {
  const next = (event.target as HTMLSelectElement).value;
  if (isLanguage(next)) void chooseLanguage(next);
}
</script>

<template>
  <main class="settings" :aria-label="t('settings.title')">
    <section class="grp" aria-labelledby="grp-calculation">
      <h2 id="grp-calculation" class="gh">{{ t('settings.calculation') }}</h2>
      <label class="row" :title="t('settings.cpusTip')">
        <span>{{ t('settings.cpus') }}</span>
        <NumberField
          :model-value="state.cpus"
          :min="1"
          :max="state.maxCpus"
          :width="66"
          :label="t('settings.cpusLabel')"
          @update:model-value="change({ key: 'cpus', value: $event })"
        />
      </label>
      <p class="hint">{{ t('settings.cpusHint', { count: state.maxCpus }) }}</p>
      <label class="row" :title="t('settings.previewAreaTip')">
        <span>{{ t('settings.previewArea') }}</span>
        <select
          :value="state.processingArea"
          :aria-label="t('settings.previewArea')"
          @change="change({ key: 'processingArea', value: Number(($event.target as HTMLSelectElement).value) })"
        >
          <option v-for="size in PROCESSING_AREAS" :key="size" :value="size">{{ areaLabel(size) }}</option>
        </select>
      </label>
    </section>

    <section class="grp" aria-labelledby="grp-window">
      <h2 id="grp-window" class="gh">{{ t('settings.window') }}</h2>
      <label class="row" :title="t('settings.languageTip')">
        <span>{{ t('settings.language') }}</span>
        <!-- Every language is named in its own language, so it can be found when the interface is in one that is not read. -->
        <select :value="language" :aria-label="t('settings.language')" @change="onLanguage">
          <option v-for="l in LANGUAGES" :key="l.code" :value="l.code" :lang="l.code">{{ l.name }}</option>
        </select>
      </label>
      <!-- The appearance follows macOS; red light is the one choice. It lives in the storage all windows share (theme.ts). -->
      <label class="chk" :title="t('settings.redLightTip')">
        <input type="checkbox" :checked="theme.current === 'redlight'" @change="setRedLight(checked($event))" />
        {{ t('settings.themeRedLight') }}
      </label>
      <label class="chk" :title="t('settings.advancedControlsTip')">
        <input type="checkbox" :checked="state.advancedControls" @change="change({ key: 'advancedControls', value: checked($event) })" />
        {{ t('settings.advancedControls') }}
      </label>
      <label class="chk" :title="t('settings.showUsageTip')">
        <input type="checkbox" :checked="state.showUsage" @change="change({ key: 'showUsage', value: checked($event) })" />
        {{ t('settings.showUsage') }}
      </label>
    </section>

    <section class="grp" aria-labelledby="grp-updates">
      <h2 id="grp-updates" class="gh">{{ t('settings.updates') }}</h2>
      <label class="chk" :title="t('settings.autoUpdatesTip')">
        <input type="checkbox" :checked="state.autoUpdates" @change="change({ key: 'autoUpdates', value: checked($event) })" />
        {{ t('settings.autoUpdates') }}
      </label>
    </section>
  </main>
</template>

<style scoped>
.settings {
  height: 100vh;
  padding: var(--s-4) var(--s-24) var(--s-24);
  overflow: auto;
  background: var(--panel);
}
.gh {
  margin: 0 0 var(--s-4);
  font-size: var(--fs);
}
/* Every check box on a line of its own, never two side by side */
.chk {
  display: flex;
  margin: var(--s-4) 0;
}
.hint {
  margin: 0 0 var(--s-8);
  font-size: var(--fs-s);
  color: var(--muted);
}
</style>
