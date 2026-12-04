<script setup lang="ts">
import { computed } from "vue";
import { autoBalance, closeFunction, isMono } from "../colour";
import { t } from "../i18n";
import { functionLabel, TONE_LIMITS } from "../logic/settings";
import { settings } from "../state";
import FloatCard from "./FloatCard.vue";
import NumberField from "./NumberField.vue";

// RGB Balance card: a slider and a field per channel, in percent. The channels are told apart by their labels.
// Auto puts red and blue on the level of green over the lit part of the image.
const tone = settings.wavelet.tone;
const { min, max } = TONE_LIMITS.balance;
const mono = computed(() => isMono());
const channels = [
  { key: "red", label: "colour.channel.red" },
  { key: "green", label: "colour.channel.green" },
  { key: "blue", label: "colour.channel.blue" },
] as const;

function reset() {
  tone.red = tone.green = tone.blue = 100;
}
</script>

<template>
  <FloatCard class="fixed" :title="functionLabel('RGB Balance')" @close="closeFunction('RGB Balance')">
    <template #actions>
      <button type="button" class="link" :disabled="mono" :title="t('colour.rgbBalance.autoTip')" @click="autoBalance">{{ t("colour.auto") }}</button>
      <button type="button" class="link" :disabled="mono" @click="reset">{{ t("cards.reset") }}</button>
    </template>
    <fieldset class="cardbody" :disabled="mono" :title="mono ? t('colour.needsColorImage') : undefined">
      <div v-for="channel in channels" :key="channel.key" class="line">
        <span>{{ t(channel.label) }}</span>
        <input v-model.number="tone[channel.key]" type="range" :min="min" :max="max" :aria-label="t(channel.label)" />
        <span class="pct"><NumberField v-model="tone[channel.key]" :min="min" :max="max" :width="56" :label="t('colour.rgbBalance.percentAria', { channel: t(channel.label) })" />%</span>
      </div>
    </fieldset>
  </FloatCard>
</template>

<style scoped>
.line {
  display: grid;
  grid-template-columns: 40px 1fr auto;
  gap: var(--s-8);
  align-items: center;
  min-height: var(--h-row);
}
.pct {
  display: inline-flex;
  gap: var(--s-4);
  align-items: center;
  font-size: var(--fs-s);
  color: var(--muted);
}
</style>
