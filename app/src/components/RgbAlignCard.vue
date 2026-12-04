<script setup lang="ts">
import { computed } from "vue";
import { autoAlign, closeFunction, isMono } from "../colour";
import { t } from "../i18n";
import { defaultShifts, functionLabel, TONE_LIMITS } from "../logic/settings";
import { settings } from "../state";
import FloatCard from "./FloatCard.vue";
import NumberField from "./NumberField.vue";

// RGB Align card: shift of each channel in pixels. Auto fills in red and blue so that they lie on green.
const tone = settings.wavelet.tone;
const limit = TONE_LIMITS.shift;
const mono = computed(() => isMono());
const channels = [
  { key: "red", label: "colour.channel.red" },
  { key: "green", label: "colour.channel.green" },
  { key: "blue", label: "colour.channel.blue" },
] as const;
</script>

<template>
  <FloatCard class="fixed" :title="functionLabel('RGB Align')" @close="closeFunction('RGB Align')">
    <template #actions>
      <button type="button" class="link" :disabled="mono" @click="autoAlign">{{ t("colour.auto") }}</button>
      <button type="button" class="link" :disabled="mono" @click="tone.shifts = defaultShifts()">{{ t("cards.reset") }}</button>
    </template>
    <fieldset class="cardbody" :disabled="mono" :title="mono ? t('colour.needsColorImage') : undefined">
      <div class="line heads"><span /><span>{{ t("colour.rgbAlign.x") }}</span><span>{{ t("colour.rgbAlign.y") }}</span></div>
      <div v-for="channel in channels" :key="channel.key" class="line">
        <span>{{ t(channel.label) }}</span>
        <NumberField v-model="tone.shifts[channel.key].x" :decimals="2" :step="0.1" :min="-limit" :max="limit" :width="68" :label="t('colour.rgbAlign.channelX', { channel: t(channel.label) })" />
        <NumberField v-model="tone.shifts[channel.key].y" :decimals="2" :step="0.1" :min="-limit" :max="limit" :width="68" :label="t('colour.rgbAlign.channelY', { channel: t(channel.label) })" />
      </div>
      <label class="row">
        {{ t("colour.rgbAlign.maxShift") }}
        <NumberField v-model="tone.maxShift" :min="TONE_LIMITS.maxShift.min" :max="TONE_LIMITS.maxShift.max" :width="56" :label="t('colour.rgbAlign.maxShiftAria')" />
      </label>
      <p class="hint">{{ t("colour.rgbAlign.hint") }}</p>
    </fieldset>
  </FloatCard>
</template>

<style scoped>
.line {
  display: grid;
  grid-template-columns: 44px 1fr 1fr;
  gap: var(--s-6);
  align-items: center;
  min-height: var(--h-row);
}
.heads {
  min-height: 18px;
  font-size: var(--fs-s);
  color: var(--muted);
  text-align: right;
}
.line :deep(.num) {
  justify-self: end;
}
.hint {
  margin: var(--s-4) 0 0;
  font-size: var(--fs-s);
  color: var(--muted);
}
</style>
