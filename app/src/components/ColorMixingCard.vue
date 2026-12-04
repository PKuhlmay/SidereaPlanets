<script setup lang="ts">
import { computed } from "vue";
import { closeFunction } from "../colour";
import { t } from "../i18n";
import { clampWeight, mixPresets } from "../logic/colour";
import { functionLabel, IDENTITY_MIX, TONE_LIMITS } from "../logic/settings";
import { settings } from "../state";
import FloatCard from "./FloatCard.vue";
import MenuButton from "./MenuButton.vue";
import NumberField from "./NumberField.vue";

// Color Mixing card: every output channel is the sum of red, green and blue times three weights, in percent. Neutral is
// 100 on the diagonal. It works on gray images too, where all three input channels are equal.
const mix = settings.wavelet.tone.mix;
const { min, max } = TONE_LIMITS.mix;
// The channel names are translated at render; `key` selects the message of the channel and of the lower case name in aria labels.
const channels = [
  { key: "red", label: "colour.channel.red", lower: "colour.mix.outputName.red" },
  { key: "green", label: "colour.channel.green", lower: "colour.mix.outputName.green" },
  { key: "blue", label: "colour.channel.blue", lower: "colour.mix.outputName.blue" },
] as const;
const isIdentity = computed(() => mix.matrix.every((w, i) => w === IDENTITY_MIX[i]));

const at = (output: number, input: number) => output * 3 + input;
const setWeight = (output: number, input: number, value: number) => (mix.matrix[at(output, input)] = clampWeight(value));

function choose(matrix: number[], close: () => void) {
  close();
  mix.matrix = [...matrix];
}
</script>

<template>
  <FloatCard class="fixed" :title="functionLabel('Color Mixing')" @close="closeFunction('Color Mixing')">
    <template #actions>
      <button type="button" class="link" :disabled="isIdentity" @click="mix.matrix = [...IDENTITY_MIX]">{{ t("cards.reset") }}</button>
    </template>
    <div class="cardbody">
      <div class="row">
        {{ t("colour.mix.preset") }}
        <MenuButton v-slot="{ close }" :label="t('colour.mix.choose')" plain end :title="t('colour.mix.chooseTip')">
          <button v-for="preset in mixPresets" :key="preset.id" type="button" class="mi" @click="choose(preset.matrix, close)">
            {{ t(preset.labelKey) }}
          </button>
        </MenuButton>
      </div>
      <div v-for="(output, o) in channels" :key="output.key">
        <div class="sub">{{ t("colour.mix.outputHeading", { channel: t(output.label) }) }}</div>
        <div v-for="(input, i) in channels" :key="input.key" class="line">
          <span>{{ t(input.label) }}</span>
          <input
            :value="mix.matrix[at(o, i)]"
            type="range"
            :min="min"
            :max="max"
            :aria-label="t('colour.mix.weightAria', { input: t(input.label), output: t(output.lower) })"
            @input="setWeight(o, i, Number(($event.target as HTMLInputElement).value))"
          />
          <span class="pct">
            <NumberField
              :model-value="mix.matrix[at(o, i)]"
              :min="min"
              :max="max"
              :width="56"
              :label="t('colour.mix.weightPercentAria', { input: t(input.label), output: t(output.lower) })"
              @update:model-value="setWeight(o, i, $event)"
            />%
          </span>
        </div>
      </div>
      <label class="chk keep" :title="t('colour.mix.preserveTip')">
        <input v-model="mix.preserveBrightness" type="checkbox" />{{ t("colour.mix.preserve") }}
      </label>
    </div>
  </FloatCard>
</template>

<style scoped>
.sub {
  margin: var(--s-6) 0 0;
}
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
.keep {
  margin-top: var(--s-6);
}
.mi {
  display: flex;
  align-items: center;
  width: 100%;
  min-height: var(--h-row);
  padding: 0 var(--s-8);
  text-align: left;
  white-space: nowrap;
  cursor: pointer;
  background: none;
  border: 0;
  border-radius: var(--r);
}
.mi:hover {
  background: var(--accent-soft);
}
</style>
