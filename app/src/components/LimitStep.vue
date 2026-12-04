<script setup lang="ts">
import { computed } from "vue";
import { canGoToBestFrame, goToBestFrame } from "../align";
import { t } from "../i18n";
import { goToBestFrameHelp } from "../logic/align";
import { atLeast } from "../logic/workflow";
import { session, settings } from "../state";
import NumberField from "./NumberField.vue";
import QualityChart from "./QualityChart.vue";
import StepPanel from "./StepPanel.vue";

// Step 4 Best Frames: the whole Limit Setup, the quality of the frames and Go to Best Frame; nothing under Advanced.
const align = settings.align;
const countMode = computed(() => align.limitMode === "framesPerPoint" || align.limitMode === "bestCount");
</script>

<template>
  <StepPanel id="limit">
    <!-- The one group of the step, Limit Setup, without its heading (docs/design.md, "Schrittpanel"). The field of each kind of
         mode sits in the row of its first mode and is locked while the other kind is chosen. -->
    <div class="mode">
      <label class="chk" :title="t('limit.mode.lowestQuality.tip')">
        <input v-model="align.limitMode" type="radio" name="limit" value="lowestQuality" />{{ t("limit.mode.lowestQuality.label") }}
      </label>
      <NumberField v-model="align.limitPercent" :disabled="countMode" :width="52" :label="t('limit.percent.aria')" />
    </div>
    <div class="mode">
      <label class="chk" :title="t('limit.mode.bestPercent.tip')">
        <input v-model="align.limitMode" type="radio" name="limit" value="bestPercent" />{{ t("limit.mode.bestPercent.label") }}
      </label>
    </div>
    <div class="mode">
      <label class="chk" :title="t('limit.mode.framesPerPoint.tip')">
        <input v-model="align.limitMode" type="radio" name="limit" value="framesPerPoint" />{{ t("limit.mode.framesPerPoint.label") }}
      </label>
      <NumberField v-model="align.limitCount" :disabled="!countMode" :width="52" :label="t('limit.count.aria')" />
    </div>
    <div class="mode">
      <label class="chk" :title="t('limit.mode.bestCount.tip')">
        <input v-model="align.limitMode" type="radio" name="limit" value="bestCount" />{{ t("limit.mode.bestCount.label") }}
      </label>
    </div>
    <QualityChart />
    <button
      type="button"
      class="btn best"
      :disabled="!canGoToBestFrame()"
      :title="atLeast(session.step, 'aligned') ? goToBestFrameHelp() : t('limit.goToBest.needAlign')"
      @click="goToBestFrame"
    >
      {{ t("limit.goToBest.label") }}
    </button>
  </StepPanel>
</template>

<style scoped>
.mode {
  display: flex;
  gap: var(--s-8);
  align-items: center;
  justify-content: space-between;
  min-height: var(--h-row);
}
/* The label may wrap so that the row never gets wider than the panel (a scroll bar takes room from it on Windows); the field
   keeps its size and the radio button its round shape. */
.mode .chk {
  flex: 1;
  min-width: 0;
  white-space: normal;
}
.mode .chk input {
  flex: none;
}
.best {
  width: 100%;
  margin-top: var(--s-8);
}
</style>
