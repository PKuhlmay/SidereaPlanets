<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { runCommand, ui } from "../appCommands";
import { cpu } from "../compute";
import { cancelJob, togglePause } from "../jobs";
import { language, LANGUAGES, t, type MessageKey } from "../i18n";
import { chooseLanguage } from "../i18n/native";
import { PROCESSING_AREAS } from "../logic/settings";
import { helpShortcut, newWindowShortcut } from "../logic/keys";
import { chord, isMac } from "../logic/platform";
import { focusAfterRemoval, recentLabel } from "../logic/recent";
import { createFitRunner, isCollapsed, type CollapseItem } from "../logic/toolbarFit";
import { applyTheme } from "../theme";
import { chooseFiles, clearRecent, openRecording, recent, removeRecentEntry } from "../recording";
import { about, session, settings, status, theme } from "../state";
import { openHelp } from "../helpWindow";
import { resourceSettings } from "../resource";
import { openProject, saveProject } from "../saving";
import { checkForUpdates, updates } from "../updater";
import MenuButton from "./MenuButton.vue";
import NumberField from "./NumberField.vue";
import RemoveEntryMenu from "./RemoveEntryMenu.vue";

const loaded = computed(() => session.step !== "empty");

// Help moves the focus into another window. After a mouse click the button gives its focus up, otherwise the main
// window shows the focus ring on it when the help window closes; a keyboard press (detail 0) keeps the focus.
function onHelp(event: MouseEvent) {
  if (event.detail > 0) (event.currentTarget as HTMLElement).blur();
  void openHelp();
}
const busy = computed(() => status.busy !== null);

// At the minimum window width the toolbar is wider than the window in some languages. It then collapses the labels of its
// buttons to icons, the least important first (logic/toolbarFit.ts); the tooltip stays and the label becomes the aria-label.
const toolbar = ref<HTMLElement | null>(null);
const level = ref(0);
const iconOnly = (item: CollapseItem) => isCollapsed(item, level.value);
/** The accessible name of a button that shows only its icon; a button with its label shown needs none. */
const nameWhenIcon = (item: CollapseItem, label: string) => (iconOnly(item) ? label : undefined);

/** Starts from the full labels every time, so that a wider window or a shorter text brings the labels back. */
const fitToolbar = createFitRunner(
  async (candidate) => {
    const el = toolbar.value;
    if (!el) return true;
    level.value = candidate;
    await nextTick();
    return el.scrollWidth <= el.clientWidth;
  },
  (next) => (level.value = next),
);

let observer: ResizeObserver | null = null;
let lastWidth = 0;
onMounted(() => {
  observer = new ResizeObserver(() => {
    const width = toolbar.value?.clientWidth ?? 0;
    if (width === lastWidth) return;
    lastWidth = width;
    void fitToolbar();
  });
  if (toolbar.value) observer.observe(toolbar.value);
});
onBeforeUnmount(() => observer?.disconnect());
// The texts change the widths too: another language, Pause turning into Resume, Cancel turning bold while a calculation runs.
watch(
  () => [language.value, status.busy?.paused, busy.value],
  () => void nextTick(fitToolbar),
);

// Right-click on a recent entry offers Remove from list; the x button at its end does the same. Neither opens or deletes the file.
const recentMenu = ref<{ paths: string[]; index: number; x: number; y: number } | null>(null);
const recentList = ref<HTMLElement | null>(null);

/** Removes the entry at `index` and keeps the focus in the menu: on the entry that took its place, else on the list. */
async function removeRecent(paths: string[], index: number) {
  removeRecentEntry(paths);
  await nextTick();
  const next = focusAfterRemoval(index, recent.list.length);
  const buttons = recentList.value?.querySelectorAll<HTMLElement>(".x");
  (next === null ? recentList.value : buttons?.[next])?.focus();
}
function removeFromMenu() {
  if (recentMenu.value) void removeRecent(recentMenu.value.paths, recentMenu.value.index);
  recentMenu.value = null;
}

// Ctrl+, opens the Settings menu. The Mac has no such menu in the toolbar: Cmd+, (Settings… in the menu bar) opens a window of its own.
const settingsMenu = ref<InstanceType<typeof MenuButton> | null>(null);
watch(
  () => ui.settingsRequest,
  () => settingsMenu.value?.show(),
);

const areaLabel = (size: number) => t("settings.previewAreaValue", { size });
const themeLabel = computed(() =>
  t(theme.current === "light" ? "settings.themeLight" : theme.current === "redlight" ? "settings.themeRedLight" : "settings.themeDark"),
);

// The entries of the Settings menu that no step reads yet: their values are only stored, so they are locked. Menus
// without any working entry are not shown in the toolbar; their values stay in `settings.menu`.
const lockedSettings: MessageKey[] = [
  "settings.locked.automaticProcessing",
  "settings.locked.autodetectColour",
  "settings.locked.luminance",
  "settings.locked.stretchFit",
  "settings.locked.sounds",
  "settings.locked.swapRedBlue",
  "settings.locked.waitSingleImage",
  "settings.locked.maximize",
  "settings.locked.saveToSubdir",
  "settings.locked.biasSubtract",
];
</script>

<template>
  <header ref="toolbar" class="toolbar">
    <div class="zone">
      <button type="button" class="btn ghost select" :disabled="busy" :title="t('toolbar.selectRecordingTip', { shortcut: chord('O', isMac) })" @click="chooseFiles">
        {{ t('toolbar.selectRecording') }}
      </button>

      <MenuButton v-slot="{ close }" :label="t('toolbar.recent')" :title="t('toolbar.recentTip')">
        <div ref="recentList" tabindex="-1">
          <div v-if="recent.list.length === 0" class="empty">{{ t('toolbar.noRecent') }}</div>
          <div
            v-for="(paths, index) in recent.list"
            :key="paths.join('|')"
            class="mrow"
            @contextmenu.prevent="recentMenu = { paths, index, x: $event.clientX, y: $event.clientY }"
          >
            <button type="button" class="mi" :title="paths.join(', ')" @click="close(), openRecording(paths)">
              {{ recentLabel(paths) }}
            </button>
            <button
              type="button"
              class="x"
              :title="t('open.recent.remove.tip')"
              :aria-label="t('open.recent.remove.label', { name: recentLabel(paths) })"
              @click="removeRecent(paths, index)"
            >
              ×
            </button>
          </div>
        </div>
        <template v-if="recent.list.length > 0">
          <hr />
          <button type="button" class="mi" :title="t('toolbar.clearRecentTip')" @click="close(), clearRecent()">
            {{ t('toolbar.clearRecent') }}
          </button>
        </template>
        <RemoveEntryMenu v-if="recentMenu" :x="recentMenu.x" :y="recentMenu.y" @remove="removeFromMenu" @close="recentMenu = null" />
      </MenuButton>

      <MenuButton v-if="!isMac" ref="settingsMenu" v-slot="{ close }" :label="t('settings.title')" wide :title="t('settings.titleTip', { shortcut: chord(',', isMac) })">
        <div class="sw">
          <button
            type="button"
            class="mi"
            aria-haspopup="menu"
:title="t('settings.previewAreaTip')"
          >
            {{ t('settings.previewArea') }} <span class="v arrow">{{ areaLabel(settings.menu.processingArea) }}</span>
          </button>
          <div class="menu fly">
            <label v-for="size in PROCESSING_AREAS" :key="size" class="mi">
              <input v-model="settings.menu.processingArea" type="radio" name="processing-area" :value="size" />{{ areaLabel(size) }}
            </label>
          </div>
        </div>
        <!-- The theme switch: dark, light and red light are part of the design (docs/design.md). The Mac follows macOS and has red light in its Settings window. -->
        <div v-if="!isMac" class="sw">
          <button type="button" class="mi" aria-haspopup="menu">
            {{ t('settings.theme') }} <span class="v arrow">{{ themeLabel }}</span>
          </button>
          <div class="menu fly">
            <label class="mi"><input type="radio" name="theme" :checked="theme.current === 'dark'" @change="applyTheme('dark')" />{{ t('settings.themeDark') }}</label>
            <label class="mi"><input type="radio" name="theme" :checked="theme.current === 'light'" @change="applyTheme('light')" />{{ t('settings.themeLight') }}</label>
            <label class="mi" :title="t('settings.redLightTip')">
              <input type="radio" name="theme" :checked="theme.current === 'redlight'" @change="applyTheme('redlight')" />{{ t('settings.themeRedLight') }}
            </label>
          </div>
        </div>
        <!-- Every language is named in its own language, so it can be found when the interface is in one that is not read. -->
        <div class="sw">
          <button type="button" class="mi" aria-haspopup="menu" :title="t('settings.languageTip')">
            {{ t('settings.language') }} <span class="v arrow">{{ LANGUAGES.find((l) => l.code === language)?.name }}</span>
          </button>
          <div class="menu fly">
            <label v-for="l in LANGUAGES" :key="l.code" class="mi" :lang="l.code">
              <input type="radio" name="language" :checked="language === l.code" @change="chooseLanguage(l.code)" />{{ l.name }}
            </label>
          </div>
        </div>
        <label class="mi" :title="t('settings.advancedControlsTip')">
          <input v-model="settings.menu.advancedControls" type="checkbox" />{{ t('settings.advancedControls') }}
        </label>
        <label class="mi" :title="t('settings.showUsageTip')">
          <input v-model="resourceSettings.shown" type="checkbox" />{{ t('settings.showUsage') }}
        </label>
        <label class="mi" :title="t('settings.autoUpdatesTip')">
          <input type="checkbox" :checked="updates.state.auto" @change="updates.setAuto(($event.target as HTMLInputElement).checked)" />{{ t('settings.autoUpdates') }}
        </label>
        <!-- The Mac has this item in the menu bar, under Siderea Planets. -->
        <button
          v-if="!isMac"
          type="button"
          class="mi"
          :disabled="busy || updates.state.checking"
          :title="t('settings.checkForUpdatesTip')"
          @click="close(), checkForUpdates()"
        >
          {{ t('settings.checkForUpdates') }}
        </button>
        <hr />
        <div class="cap">{{ t('common.notAvailableYet') }}</div>
        <div v-for="name in lockedSettings" :key="name" class="mi off" :title="t('common.notAvailableYet')">{{ t(name) }}</div>
      </MenuButton>

      <button
        type="button"
        class="btn ghost"
        :class="{ icon: iconOnly('new') }"
        :aria-label="nameWhenIcon('new', t('menu.newProject'))"
        :title="t('toolbar.newProjectTip', { shortcut: chord('N', isMac) })"
        :disabled="!loaded || busy"
        @click="runCommand('newProject')"
      >
        <svg class="ico" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
          <path d="M3.5 2.5h6l3 3v8h-9zM9.5 2.5v3h3M8 7.5v4M6 9.5h4" />
        </svg>
        <span class="lbl">{{ t('menu.newProject') }}</span>
      </button>
      <!-- Another window with its own recording and results; always possible. -->
      <button
        type="button"
        class="btn ghost"
        :class="{ icon: iconOnly('window') }"
        :aria-label="nameWhenIcon('window', t('menu.newWindow'))"
        :title="t('toolbar.newWindowTip', { shortcut: newWindowShortcut(isMac) })"
        @click="runCommand('newWindow')"
      >
        <svg class="ico" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
          <path d="M1.5 3.5h9v9h-9zM1.5 5.5h9M13 6v4M11 8h4" />
        </svg>
        <span class="lbl">{{ t('menu.newWindow') }}</span>
      </button>
      <!-- The project file keeps the recording and the settings of a session (docs/formats.md). -->
      <button
        type="button"
        class="btn ghost"
        :class="{ icon: iconOnly('open') }"
        :aria-label="nameWhenIcon('open', t('toolbar.openProject'))"
        :title="t('toolbar.openProjectTip')"
        :disabled="busy"
        @click="openProject"
      >
        <svg class="ico" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
          <path d="M1.5 3.5h4l1.5 1.5h7.5v7.5h-13z" />
        </svg>
        <span class="lbl">{{ t('toolbar.openProject') }}</span>
      </button>
      <button
        type="button"
        class="btn ghost"
        :class="{ icon: iconOnly('save') }"
        :aria-label="nameWhenIcon('save', t('toolbar.saveProject'))"
        :title="t('toolbar.saveProjectTip')"
        :disabled="!loaded || busy"
        @click="saveProject"
      >
        <svg class="ico" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
          <path d="M2.5 2.5h8l3 3v8h-11zM5 2.5v3.5h5V2.5M5 13.5v-4h6v4" />
        </svg>
        <span class="lbl">{{ t('toolbar.saveProject') }}</span>
      </button>
    </div>

    <div class="zone mid">
      <button
        type="button"
        class="btn"
        :class="{ next: busy, icon: iconOnly('run') }"
        :aria-label="nameWhenIcon('run', t('toolbar.cancel'))"
        :disabled="!busy"
        :title="t('toolbar.cancelTip', { shortcut: chord('.', isMac) })"
        @click="cancelJob"
      >
        <svg v-if="iconOnly('run')" class="ico solid" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
          <path d="M4 4l8 8M12 4l-8 8" />
        </svg>
        <span class="lbl">{{ t('toolbar.cancel') }}</span>
      </button>
      <button
        type="button"
        class="btn"
        :class="{ icon: iconOnly('run') }"
        :aria-label="nameWhenIcon('run', status.busy?.paused ? t('toolbar.resume') : t('toolbar.pause'))"
        :disabled="!busy"
        :title="t('toolbar.pauseTip', { shortcut: chord('P', isMac) })"
        @click="togglePause"
      >
        <svg v-if="iconOnly('run')" class="ico solid" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
          <path v-if="status.busy?.paused" d="M5 3.5v9l7-4.5z" />
          <path v-else d="M5.5 3.5v9M10.5 3.5v9" />
        </svg>
        <span class="lbl">{{ status.busy?.paused ? t('toolbar.resume') : t('toolbar.pause') }}</span>
      </button>
    </div>

    <div class="zone right">
      <button
        type="button"
        class="btn ghost"
        :class="{ icon: iconOnly('help') }"
        :aria-label="nameWhenIcon('help', t('toolbar.help'))"
        :title="t('toolbar.helpTip', { shortcut: helpShortcut(isMac) })"
        @click="onHelp"
      >
        <svg class="ico" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
          <path d="M8 3.5C6.5 2.5 4.5 2.3 1.5 2.5v10c3-.2 5 0 6.5 1zm0 0c1.5-1 3.5-1.2 6.5-1v10c-3-.2-5 0-6.5 1" />
        </svg>
        <span class="lbl">{{ t('toolbar.help') }}</span>
      </button>
      <button
        type="button"
        class="btn ghost"
        :class="{ icon: iconOnly('about') }"
        :aria-label="nameWhenIcon('about', t('toolbar.about'))"
        :title="t('toolbar.aboutTip')"
        @click="about.open = true"
      >
        <svg v-if="iconOnly('about')" class="ico" viewBox="0 0 16 16" width="16" height="16" aria-hidden="true">
          <path d="M8 1.5a6.5 6.5 0 100 13 6.5 6.5 0 000-13zM8 7.2v4M8 4.9v.1" />
        </svg>
        <span class="lbl">{{ t('toolbar.about') }}</span>
      </button>
      <label v-if="!isMac" class="cpus" :title="t('settings.cpusTip')">
        <span v-if="!iconOnly('cpus')">{{ t('settings.cpus') }}</span> <NumberField v-model="settings.cpus" :min="1" :max="cpu.max" :width="52" :label="t('settings.cpusLabel')" />
      </label>
    </div>
  </header>
</template>

<style scoped>
.toolbar {
  display: grid;
  grid-template-columns: auto 1fr auto;
  gap: var(--s-12);
  align-items: center;
  height: var(--toolbar);
  padding: 0 var(--s-12);
  background: var(--chrome);
  border-bottom: var(--hairline) solid var(--line);
}
.zone {
  display: flex;
  gap: var(--s-4);
  align-items: center;
}
.zone.mid {
  justify-content: center;
}
.zone.right {
  justify-content: flex-end;
  gap: var(--s-8);
}
/* The frameless buttons of the toolbar get an outline, so it is clear which icon and text belong to which button. */
.toolbar :deep(.btn.ghost) {
  border-color: var(--line-strong);
}
.toolbar :deep(.btn.ghost:disabled) {
  border-color: var(--line);
}
/* A collapsed button shows only its icon (42 px wide); the label stays out of the layout. */
.btn.icon .lbl {
  display: none;
}
/* the icons of Cancel and Pause follow the text colour, also on the filled Cancel */
.ico.solid {
  stroke: currentColor;
}
.select {
  margin-right: var(--s-4);
  padding: 0 var(--s-12);
}
.cpus {
  display: flex;
  gap: var(--s-8);
  align-items: center;
}

/* menu entries (the list itself is styled in MenuButton) */
.mi {
  display: flex;
  gap: var(--s-8);
  align-items: center;
  width: 100%;
  min-height: var(--h-field);
  padding: 0 var(--s-8);
  text-align: left;
  background: none;
  border: 0;
  border-radius: calc(var(--r) - var(--hairline));
  cursor: pointer;
}
.mi:hover:not(:disabled),
.sw:focus-within > .mi {
  background: var(--accent-soft);
}
/* a recent recording: the entry and the x button that removes it from the list */
.mrow {
  display: flex;
  align-items: center;
  border-radius: var(--r);
}
.mrow:hover {
  background: var(--accent-soft);
}
.mrow .mi {
  flex: 1;
  min-width: 0;
}
.mrow .mi:hover {
  background: none;
}
.x {
  flex: none;
  width: var(--h-field);
  height: var(--h-field);
  padding: 0;
  font-size: var(--fs-l);
  line-height: 1;
  color: var(--muted);
  background: none;
  border: 0;
  border-radius: var(--r);
  cursor: pointer;
}
.x:hover {
  color: var(--text);
  background: var(--line);
}
.mi:disabled,
.mi.off,
.mi:has(input:disabled) {
  color: var(--off);
  cursor: default;
}
.mi:disabled:hover,
.mi.off:hover,
.mi:has(input:disabled):hover {
  background: none;
}
.mi .v {
  margin-left: auto;
  padding-left: var(--s-16);
  color: var(--muted);
}
.mi .arrow::after {
  content: " ›";
}
hr {
  margin: var(--s-4) 0;
  border: 0;
  border-top: var(--hairline) solid var(--line);
}
.empty {
  padding: var(--s-8);
  color: var(--muted);
}
.cap {
  padding: var(--s-4) var(--s-8) var(--s-2);
  font-size: var(--fs-s);
  color: var(--muted);
}

/* submenus open to the right of their entry on hover or focus */
.sw {
  position: relative;
}
.fly {
  position: absolute;
  top: calc(-1 * (var(--s-4) + var(--hairline)));
  left: calc(100% - var(--s-2));
  z-index: 31;
  display: none;
  min-width: 220px;
  padding: var(--s-4);
  background: var(--raised);
  border: var(--hairline) solid var(--line-strong);
  border-radius: var(--r-l);
  box-shadow: var(--shadow);
}
.sw:hover > .fly,
.sw:focus-within > .fly {
  display: block;
}
</style>
