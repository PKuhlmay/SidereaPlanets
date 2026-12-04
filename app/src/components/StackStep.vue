<script setup lang="ts">
import { computed } from "vue";
import { runAction } from "../actions";
import { t } from "../i18n";
import { CAMERA_ANGLE, derotationSummary, localInputValue, parseLocalInput, PLANETS, utcText } from "../logic/derotation";
import { atLeast } from "../logic/workflow";
import { session, settings } from "../state";
import NumberField from "./NumberField.vue";
import StepPanel from "./StepPanel.vue";

// Step 5 Stack: the key Stacking options; the others and Create AVI under Advanced. Everything shown here works;
// what the stack cannot do (a larger or smaller result, other video codecs) is not offered (docs/stacking.md, "Nicht umgesetzt").
// De-rotate images opens its settings below the check box; derotation.ts asks the core for the line at the bottom.
const stack = settings.stack;

const hasTimestamps = computed(() => session.info?.hasTimestamps ?? false);
const startTimeIsGuess = computed(() => session.info?.startTimeFromFileDate ?? false);
const summary = computed(() => (stack.derotate && session.derotation ? derotationSummary(session.derotation) : null));

// "Average of [field] frames": the message holds the whole sentence, the field takes the place of the marker.
const FIELD_MARK = "\u0001";
const averageParts = computed(() => t("stack.avi.averaged.average", { field: FIELD_MARK }).split(FIELD_MARK));

function onStartTime(event: Event) {
  const value = parseLocalInput((event.target as HTMLInputElement).value);
  if (value !== null) stack.startTime = value;
}
</script>

<template>
  <StepPanel id="stack" :more="7">
    <label class="row" :title="t('stack.nearestPoints.tip')">
      {{ t('stack.nearestPoints.label') }} <NumberField v-model="stack.nearestPoints" />
    </label>
    <label class="chk" :title="t('stack.correctGeometry.tip')"><input v-model="stack.correctGeometry" type="checkbox" />{{ t('stack.correctGeometry.label') }}</label>

    <template #advanced>
      <div class="grp">
        <div class="gh">{{ t('stack.options.heading') }}</div>
        <div class="col">
          <label class="chk" :title="t('stack.normalize.tip')"><input v-model="stack.normalize" type="checkbox" />{{ t('stack.normalize.label') }}</label>
          <label class="chk" :title="t('stack.stretch.tip')"><input v-model="stack.stretchHistogram" type="checkbox" />{{ t('stack.stretch.label') }}</label>
          <label class="chk" :title="t('derotation.enable.tip')"><input v-model="stack.derotate" type="checkbox" />{{ t('derotation.enable.label') }}</label>
          <div v-if="stack.derotate" class="derot">
            <div class="label">{{ t('derotation.planet.label') }}</div>
            <div class="seg">
              <button
                v-for="p in PLANETS"
                :key="p.value"
                type="button"
                :aria-pressed="stack.planet === p.value"
                :title="t('derotation.planet.tip')"
                @click="stack.planet = p.value"
              >
                {{ t(p.titleKey) }}
              </button>
            </div>
            <div v-if="!hasTimestamps" class="starttime">
              <label class="row" :title="t('derotation.startTime.tip')">
                {{ t('derotation.startTime.label') }}
                <input class="when" type="datetime-local" :value="localInputValue(stack.startTime)" @change="onStartTime" />
              </label>
              <div v-if="stack.startTime !== null" class="note">{{ t(startTimeIsGuess ? 'derotation.startTime.utcGuess' : 'derotation.startTime.utc', { time: utcText(stack.startTime) }) }}</div>
              <div v-else class="note">{{ t('derotation.startTime.prompt') }}</div>
            </div>
            <label class="row" :title="t('derotation.cameraAngle.tip')">
              {{ t('derotation.cameraAngle.label') }}
              <NumberField v-model="stack.cameraAngle" :decimals="1" :min="CAMERA_ANGLE.min" :max="CAMERA_ANGLE.max" :label="t('derotation.cameraAngle.aria')" />
            </label>
            <label class="chk" :title="t('derotation.mirrored.tip')"><input v-model="stack.mirrored" type="checkbox" />{{ t('derotation.mirrored.label') }}</label>
            <div v-if="summary" class="summary">
              <div :class="summary.isProblem ? 'problem' : 'line'">{{ summary.text }}</div>
              <div v-if="summary.hint" class="note">{{ summary.hint }}</div>
            </div>
            <div v-if="hasTimestamps" class="note">{{ t('derotation.timestamps.note') }}</div>
          </div>
        </div>
        <label class="row" :title="t('stack.edge.tip')">
          {{ t('stack.edge.label') }} <NumberField v-model="stack.edgePixels" />
        </label>
      </div>

      <div class="grp">
        <div class="gh" :title="t('stack.avi.tip')">{{ t('stack.avi.heading') }}</div>
        <label class="row">{{ t('stack.avi.framerate') }} <NumberField v-model="stack.framerate" :width="84" /></label>
        <div class="sub">{{ t('stack.avi.aligned.heading') }}</div>
        <button
          type="button"
          class="btn"
          :disabled="!atLeast(session.step, 'aligned')"
          :title="t('stack.avi.aligned.saveTip')"
          @click="runAction('saveAligned')"
        >
          {{ t('stack.avi.aligned.save') }}
        </button>
        <label class="chk" :title="t('stack.avi.sortQuality.tip')"><input v-model="stack.sortOnQuality" type="checkbox" />{{ t('stack.avi.sortQuality.label') }}</label>
        <div class="sub">{{ t('stack.avi.averaged.heading') }}</div>
        <button
          type="button"
          class="btn"
          :disabled="!atLeast(session.step, 'aligned')"
          :title="t('stack.avi.averaged.saveTip')"
          @click="runAction('saveIntegrated')"
        >
          {{ t('stack.avi.averaged.save') }}
        </button>
        <label class="row start" :title="t('stack.avi.averaged.averageTip')">{{ averageParts[0] }}<NumberField v-model="stack.averageFrames" :width="56" :label="t('stack.avi.averaged.averageAria')" />{{ averageParts[1] }}</label>
      </div>
    </template>
  </StepPanel>
</template>

<style scoped>
.start {
  justify-content: flex-start;
}
/* De-rotate images: settings below the check box, indented (docs/design.md, "Derotation"). */
.derot {
  display: flex;
  flex-direction: column;
  gap: var(--s-6);
  padding-left: calc(var(--icon-size) + var(--s-6));
  margin: var(--s-2) 0 var(--s-4);
}
.starttime {
  display: flex;
  flex-direction: column;
  gap: var(--s-2);
}
.label,
.note {
  font-size: var(--fs-s);
  color: var(--muted);
}
.line {
  font-size: var(--fs-s);
  color: var(--text);
}
.problem {
  font-size: var(--fs-s);
  color: var(--accent-ink);
}
.summary {
  display: flex;
  flex-direction: column;
  gap: var(--s-2);
}
.when {
  width: 150px;
  min-width: 0;
  height: var(--h-field);
  padding: 0 var(--s-4);
  background: var(--field);
  border: var(--hairline) solid var(--line-strong);
  border-radius: var(--r);
}
.when:focus {
  border-color: var(--accent);
  outline: 0;
}
</style>
