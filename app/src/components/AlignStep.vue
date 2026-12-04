<script setup lang="ts">
import { computed } from "vue";
import { runAction } from "../actions";
import { t } from "../i18n";
import { session, settings, status } from "../state";
import NumberField from "./NumberField.vue";
import StepPanel from "./StepPanel.vue";

// Step 3 Align: the two sizes; under Advanced the alignment modes (No Align is locked, Scan Frames draws the scan frame) and the
// rest of Alignment Setup with Align by center of gravity and Estimate rotation.
const align = settings.align;
// Like Draw Region, the scan frame is part of Align, so it only changes before Align.
const canScan = computed(() => (session.step === "loaded" || session.step === "points") && status.busy === null);
const scanning = computed(() => session.scanFrameDrawing || session.scanFrame !== null);
const scanHelp = computed(() => (scanning.value ? t("align.scanFrames.removeTip") : t("align.scanFrames.drawTip")));
</script>

<template>
  <StepPanel id="align" :more="5">
    <label class="row" :title="t('align.boxSize.tip')">
      {{ t("align.boxSize.label") }} <NumberField v-model="align.boxSize" />
    </label>
    <label class="row" :title="t('align.maxShift.tip')">
      {{ t("align.maxShift.label") }} <NumberField v-model="align.maxMovement" />
    </label>

    <template #advanced>
      <div class="grp">
        <div class="gh">{{ t("align.setup.heading") }}</div>
        <div class="sub first">{{ t("align.mode.label") }}</div>
        <div class="seg">
          <button type="button" disabled :title="t('common.notAvailableYet')">{{ t("align.noAlign.label") }}</button>
          <button type="button" :disabled="!canScan" :aria-pressed="scanning" :title="scanHelp" @click="runAction('scanFrames')">{{ t("align.scanFrames.label") }}</button>
        </div>
        <span class="factor">{{ session.scanFrameDrawing ? t("align.scanFrames.dragNote") : t("common.unavailableMessage", { action: t("align.noAlign.label") }) }}</span>
        <!-- Locked: the window does not draw the alignment yet -->
        <div class="inl" :title="t('common.notAvailableYet')">
          <label class="chk"><input type="checkbox" disabled />{{ t("align.showAlignment.label") }}</label>
          <span class="factor">{{ t("common.notAvailableYet") }}</span>
        </div>
        <div class="inl" :title="t('align.centreOfGravity.tip')">
          <label class="chk"><input v-model="align.centreOfGravity" type="checkbox" />{{ t("align.centreOfGravity.label") }}</label>
        </div>
        <label class="row indent" :title="align.centreOfGravity ? t('align.brightnessThreshold.tip') : t('align.brightnessThreshold.offTip')">
          {{ t("align.brightnessThreshold.label") }}
          <NumberField v-model="align.brightnessThreshold" :min="0" :max="255" :disabled="!align.centreOfGravity" :class="{ dim: !align.centreOfGravity }" :label="t('align.brightnessThreshold.label')" />
        </label>
        <div class="inl" :title="t('align.estimateRotation.tip')">
          <label class="chk"><input v-model="align.estimateRotation" type="checkbox" />{{ t("align.estimateRotation.label") }}</label>
        </div>
      </div>
    </template>
  </StepPanel>
</template>

<style scoped>
.factor {
  display: block;
  margin-top: var(--s-2);
  font-size: var(--fs-s);
  color: var(--muted);
}
.first {
  margin-top: 0;
}
.indent {
  padding-left: calc(var(--icon-size) + var(--s-6));
}
.dim {
  opacity: var(--o-disabled);
}
.inl {
  display: flex;
  gap: 0 var(--s-6);
  align-items: center;
  min-height: var(--h-row);
}
.inl .factor {
  margin: 0 0 0 auto;
}
</style>
