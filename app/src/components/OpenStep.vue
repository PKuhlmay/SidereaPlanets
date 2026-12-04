<script setup lang="ts">
import { computed, nextTick, ref } from "vue";
import { t } from "../i18n";
import { directoryOf } from "../logic/exporting";
import { focusAfterRemoval, recentLabel } from "../logic/recent";
import { recordingName, recordingRows, rowExplanation } from "../logic/recordingDetails";
import { framesText } from "../logic/text";
import { clearRecent, opening, openRecording, recent, removeRecentEntry } from "../recording";
import { session, status } from "../state";
import CalibrationRow from "./CalibrationRow.vue";
import RemoveEntryMenu from "./RemoveEntryMenu.vue";
import StepPanel from "./StepPanel.vue";

// Step 1 Open: the loaded recording with its file info, the Calibration group (darkframe and flatfield, docs/stacking.md) and the
// files opened last; a click on one opens it (like Recent Recordings in the toolbar).
const rows = computed(() => (session.info ? recordingRows(session.info) : []));
const name = computed(() => recordingName(session.info, session.fileName));

// Right-click on an entry offers Remove from list; the x button at its end does the same. Neither opens or deletes the file.
const menu = ref<{ paths: string[]; index: number; x: number; y: number } | null>(null);
const group = ref<HTMLElement | null>(null);

/** Removes the entry at `index` and keeps the focus in the list: on the entry that took its place, else on the group. */
async function remove(paths: string[], index: number) {
  removeRecentEntry(paths);
  await nextTick();
  const next = focusAfterRemoval(index, recent.list.length);
  const buttons = group.value?.querySelectorAll<HTMLElement>(".x");
  (next === null ? group.value : buttons?.[next])?.focus();
}
function removeFromMenu() {
  if (menu.value) void remove(menu.value.paths, menu.value.index);
  menu.value = null;
}
</script>

<template>
  <StepPanel id="open">
    <div v-if="session.info" class="loaded">
      <b :title="name">{{ name }}</b>
      <dl class="info">
        <template v-for="row in rows" :key="row.label">
          <dt :title="rowExplanation(row.label)">{{ row.label }}</dt>
          <dd>{{ row.value }}</dd>
        </template>
        <template v-if="session.info.parts.length > 0">
          <dt>{{ t("recording.row.files") }}</dt>
          <dd>
            <ol class="parts">
              <li v-for="part in session.info.parts" :key="part.name">
                {{ part.name }} <span class="part-frames">· {{ framesText(part.frameCount) }}</span>
              </li>
            </ol>
          </dd>
        </template>
      </dl>
    </div>
    <div v-if="session.info" class="grp">
      <div class="gh" :title="t('open.calibration.tip')">{{ t("open.calibration.heading") }}</div>
      <CalibrationRow
        kind="darkframe"
        :help="t('open.darkframe.help')"
      />
      <CalibrationRow
        kind="flatfield"
        :help="t('open.flatfield.help')"
      />
    </div>
    <div ref="group" class="grp" tabindex="-1">
      <div class="gh">{{ t("open.recent.heading") }}</div>
      <p v-if="recent.list.length === 0" class="none">{{ t("open.recent.none") }}</p>
      <div
        v-for="(paths, index) in recent.list"
        :key="paths.join('|')"
        class="row"
        @contextmenu.prevent="menu = { paths, index, x: $event.clientX, y: $event.clientY }"
      >
        <button
          type="button"
          class="file"
          :title="paths.join(', ')"
          :disabled="status.busy !== null || opening"
          @click="openRecording(paths)"
        >
          <span>{{ recentLabel(paths) }}</span>
          <small>{{ directoryOf(paths[0]) }}</small>
        </button>
        <button
          type="button"
          class="x"
          :title="t('open.recent.remove.tip')"
          :aria-label="t('open.recent.remove.label', { name: recentLabel(paths) })"
          @click="remove(paths, index)"
        >
          ×
        </button>
      </div>
      <button
        v-if="recent.list.length > 0"
        type="button"
        class="btn ghost small clear"
        :title="t('open.recent.clear.tip')"
        @click="clearRecent"
      >
        {{ t("open.recent.clear.label") }}
      </button>
    </div>
    <RemoveEntryMenu v-if="menu" :x="menu.x" :y="menu.y" @remove="removeFromMenu" @close="menu = null" />
  </StepPanel>
</template>

<style scoped>
.loaded {
  display: flex;
  flex-direction: column;
  gap: var(--s-6);
  padding-bottom: var(--s-8);
  border-bottom: var(--hairline) solid var(--line);
}
.loaded b {
  overflow: hidden;
  font-weight: var(--fw-strong);
  text-overflow: ellipsis;
  white-space: nowrap;
}
/* label and value side by side, 12 px: the label muted, the value in the text colour */
.info {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: var(--s-2) var(--s-8);
  margin: 0;
  font-size: var(--fs-s);
}
.info dt {
  color: var(--muted);
}
.info dd {
  min-width: 0;
  margin: 0;
  font-family: var(--font-mono);
  overflow-wrap: anywhere;
  user-select: text;
}
.parts {
  margin: 0;
  padding-left: 1.4em;
}
.part-frames {
  color: var(--muted);
  white-space: nowrap;
}
.none,
.file small {
  font-size: var(--fs-s);
  color: var(--muted);
}
.none {
  margin: 0;
}
.row {
  display: flex;
  gap: var(--s-2);
  align-items: center;
  border-radius: var(--r);
}
.row:hover {
  background: var(--raised-h);
}
.file {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
  padding: var(--s-4) var(--s-6);
  text-align: left;
  background: none;
  border: 0;
  border-radius: var(--r);
  cursor: pointer;
}
.clear {
  align-self: flex-start;
  margin-top: var(--s-4);
}
.x {
  flex: none;
  width: var(--h-field);
  height: var(--h-field);
  margin-right: var(--s-4);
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
.file:disabled {
  color: var(--off);
  cursor: default;
}
.file span,
.file small {
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
