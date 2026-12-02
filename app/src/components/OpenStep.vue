<script setup lang="ts">
import { computed } from "vue";
import { t } from "../i18n";
import { directoryOf } from "../logic/exporting";
import { recentLabel } from "../logic/recent";
import { recordingName, recordingRows, rowExplanation } from "../logic/recordingDetails";
import { framesText } from "../logic/text";
import { clearRecent, opening, openRecording, recent } from "../recording";
import { session, status } from "../state";
import CalibrationRow from "./CalibrationRow.vue";
import StepPanel from "./StepPanel.vue";

// Step 1 Open: the loaded recording with its file info, the Calibration group (darkframe and flatfield, docs/stacking.md) and the
// files opened last; a click on one opens it (like Recent Recordings in the toolbar).
const rows = computed(() => (session.info ? recordingRows(session.info) : []));
const name = computed(() => recordingName(session.info, session.fileName));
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
    <div class="grp">
      <div class="gh">{{ t("open.recent.heading") }}</div>
      <p v-if="recent.list.length === 0" class="none">{{ t("open.recent.none") }}</p>
      <button
        v-for="paths in recent.list"
        :key="paths.join('|')"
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
        v-if="recent.list.length > 0"
        type="button"
        class="btn ghost small clear"
        :title="t('open.recent.clear.tip')"
        @click="clearRecent"
      >
        {{ t("open.recent.clear.label") }}
      </button>
    </div>
  </StepPanel>
</template>

<style scoped>
.loaded {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding-bottom: 10px;
  font-variant-numeric: tabular-nums;
  border-bottom: 1px solid var(--line);
}
.loaded b {
  overflow: hidden;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}
/* label and value side by side, 12 px: the label muted, the value in the text colour */
.info {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 3px 10px;
  margin: 0;
  font-size: var(--fs-s);
}
.info dt {
  color: var(--muted);
}
.info dd {
  min-width: 0;
  margin: 0;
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
.file {
  display: flex;
  flex-direction: column;
  width: 100%;
  padding: 5px 6px;
  text-align: left;
  background: none;
  border: 0;
  border-radius: var(--r-s);
  cursor: pointer;
}
.clear {
  align-self: flex-start;
  margin-top: 4px;
}
.file:hover:not(:disabled) {
  background: var(--raised-h);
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
