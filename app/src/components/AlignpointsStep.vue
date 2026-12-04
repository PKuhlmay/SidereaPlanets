<script setup lang="ts">
import { computed } from "vue";
import { runAction } from "../actions";
import { refreshPointRegion, setThreshold } from "../align";
import { t } from "../i18n";
import { bestFrameHint } from "../logic/align";
import { atLeast } from "../logic/workflow";
import { session, settings, status } from "../state";
import CalibrationRow from "./CalibrationRow.vue";
import NumberField from "./NumberField.vue";
import StepPanel from "./StepPanel.vue";

// Step 2 Alignpoints: the Threshold slider moves the weakest points out of `session.alignpoints` through the backend
// (align.ts) and is fixed once Align has run. Draw Region draws the region Set Alignpoints and Align work in.
const align = settings.align;
const hasPoints = computed(() => atLeast(session.step, "points"));
// The region is part of Set Alignpoints and Align, so it only changes before Align.
const canDrawRoi = computed(() => (session.step === "loaded" || session.step === "points") && status.busy === null);
</script>

<template>
  <StepPanel id="alignpoints" :more="6">
    <!-- After Go to Best Frame: which frame is shown, until Set Alignpoints or Align runs again -->
    <p v-if="session.bestFrameHint !== null" class="hint">{{ bestFrameHint(session.bestFrameHint) }}</p>
    <div class="thr" :title="t('alignpoints.threshold.tip')">
      <b>{{ hasPoints ? t("alignpoints.threshold.withCount", { count: session.alignpoints.length }) : t("alignpoints.threshold.label") }}</b>
      <!-- No range before Set Alignpoints: the slider stays at 0 and looks locked -->
      <input
        type="range"
        min="0"
        :max="session.alignpointTotal"
        :value="align.threshold"
        :disabled="session.alignpointTotal === 0 || session.step !== 'points' || status.busy !== null"
        :aria-label="t('alignpoints.threshold.label')"
        @input="setThreshold(Number(($event.target as HTMLInputElement).value))"
      />
      <div class="ends"><span>{{ t("alignpoints.threshold.morePoints") }}</span><span>{{ t("alignpoints.threshold.fewerPoints") }}</span></div>
    </div>
    <label class="row gap" :title="t('alignpoints.minDistance.tip')">
      <span class="wrap">{{ t("alignpoints.minDistance.label") }}</span> <NumberField v-model="align.minDistance" :width="52" />
    </label>
    <label class="row" :title="t('alignpoints.edgeDistance.tip')">
      <span class="wrap">{{ t("alignpoints.edgeDistance.label") }}</span> <NumberField v-model="align.edgeDistance" :width="52" />
    </label>
    <button
      type="button"
      class="btn roi"
      :disabled="!canDrawRoi"
      :aria-pressed="session.roiDrawing"
      :title="t('alignpoints.drawRegion.tip')"
      @click="runAction('regionOfInterest')"
    >
      {{ t("alignpoints.drawRegion.label") }}
    </button>

    <template #advanced>
      <div class="grp">
        <div class="gh">{{ t("alignpoints.placement.heading") }}</div>
        <div class="sub first" :title="t('alignpoints.brightnessMeasure.tip')">{{ t("alignpoints.brightnessMeasure.label") }}</div>
        <div class="col">
          <label class="chk" :title="t('alignpoints.intensity.default.tip')">
            <input v-model="align.intensity" type="radio" name="intensity" value="default" />{{ t("common.default") }}
          </label>
          <label class="chk" :title="t('alignpoints.intensity.area3x3.tip')">
            <input v-model="align.intensity" type="radio" name="intensity" value="area3x3" />{{ t("alignpoints.intensity.area3x3.label") }}
          </label>
          <label class="chk" :title="t('alignpoints.intensity.lowest.tip')">
            <input v-model="align.intensity" type="radio" name="intensity" value="lowest" />{{ t("alignpoints.intensity.lowest.label") }}
          </label>
        </div>
        <label class="row" :title="t('alignpoints.brightnessRange.tip')">
          {{ t("alignpoints.minBrightness.label") }} <NumberField v-model="align.lo" :width="52" />
        </label>
        <label class="row" :title="t('alignpoints.brightnessRange.tip')">
          {{ t("alignpoints.maxBrightness.label") }} <NumberField v-model="align.hi" :width="52" />
        </label>
        <label class="row">{{ t("alignpoints.count.label") }} <NumberField :model-value="session.alignpoints.length" readonly :width="52" /></label>
        <div class="inl" :title="t('alignpoints.keepInside.tip')">
          <label class="chk"><input v-model="align.keepInsideScanFrame" type="checkbox" @change="refreshPointRegion()" />{{ t("alignpoints.keepInside.label") }}</label>
        </div>
      </div>
      <div class="grp">
        <div class="gh">{{ t("alignpoints.reference.heading") }}</div>
        <CalibrationRow
          kind="reference"
          :help="t('alignpoints.reference.help')"
        />
      </div>
    </template>
  </StepPanel>
</template>

<style scoped>
/* the note of docs/design.md, "Hinweis": --accent-soft with a 3 px strip in --accent at the left */
.hint {
  margin: 0 0 var(--s-8);
  padding: var(--s-8) var(--s-8) var(--s-8) var(--s-12);
  font-size: var(--fs-s);
  line-height: var(--lh);
  background: linear-gradient(to right, var(--accent) var(--s-2), var(--accent-soft) var(--s-2));
  border-radius: var(--r);
}
.thr {
  display: flex;
  flex-direction: column;
  gap: var(--s-2);
}
.thr b {
  font-size: var(--fs-s);
  font-weight: var(--fw-strong);
  text-align: center;
}
.gap {
  margin-top: var(--s-6);
}
/* a long label takes two lines instead of pushing its field out of the panel */
.wrap {
  white-space: normal;
}
.roi {
  width: 100%;
  margin-top: var(--s-6);
}
.first {
  margin-top: 0;
}
.inl {
  display: flex;
  flex-wrap: wrap;
  gap: 0 var(--s-6);
  align-items: center;
  min-height: var(--h-row);
}
.factor {
  margin-left: auto;
  font-size: var(--fs-s);
  color: var(--muted);
}
</style>
