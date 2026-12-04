<script setup lang="ts">
import { computed } from "vue";
import { runAction } from "../actions";
import { isMono } from "../colour";
import { t } from "../i18n";
import { defaultLayer, formatPreview, LAYER_RANGE, LAYER_VALUE_RANGE, SHARPEN_MAX } from "../logic/settings";
import { linkedLevels } from "../logic/wavelet";
import { settings } from "../state";
import NumberField from "./NumberField.vue";
import StepPanel from "./StepPanel.vue";

// Step 6 Wavelets: Color, Sharpen brightness only and the six layers; the wavelet settings, the schemes and Realign under
// Advanced. The values live in `settings.wavelet`; wavelet.ts calculates the preview whenever one of them changes.
const wavelet = settings.wavelet;
// Grayscale recordings have no color to process: Color and Sharpen brightness only are locked, the latter also without Color.
const mono = computed(() => isMono());

function resetWavelets() {
  wavelet.layers.forEach((layer) => Object.assign(layer, defaultLayer()));
}

// With Move all sliders together a moved slider takes the others along.
function moveSlider(index: number, event: Event) {
  const next = linkedLevels(
    wavelet.layers.map((l) => l.level),
    index,
    Number((event.target as HTMLInputElement).value),
    wavelet.linked,
  );
  next.forEach((level, i) => (wavelet.layers[i].level = level));
}
</script>

<template>
  <StepPanel id="wavelets" :more="8">
    <div class="colour">
      <label class="chk" :title="mono ? t('wavelets.colour.needsColour') : t('wavelets.colour.tip')">
        <input v-model="settings.colour" type="checkbox" :disabled="mono" />{{ t('wavelets.colour.label') }}
      </label>
      <label class="chk" :title="mono ? t('wavelets.colour.needsColour') : t('wavelets.lrgb.tip')">
        <input v-model="settings.lrgb" type="checkbox" :disabled="mono || !settings.colour" />{{ t('wavelets.lrgb.label') }}
      </label>
    </div>
    <div class="grp">
      <div class="gh">{{ t('wavelets.heading') }} <button type="button" class="link" @click="resetWavelets">{{ t('wavelets.reset') }}</button></div>
      <div class="head">
        <span :title="t('wavelets.head.layerTip')">{{ t('wavelets.head.layer') }}</span>
        <span :title="t('wavelets.head.denoiseTip')">{{ t('wavelets.head.denoise') }}</span>
        <span :title="t('wavelets.head.sharpenTip')">{{ t('wavelets.head.sharpen') }}</span>
        <span>{{ t('wavelets.head.preview') }}</span>
      </div>
      <div v-for="(layer, i) in wavelet.layers" :key="i" class="layer">
        <label class="chk"><input v-model="layer.enabled" type="checkbox" :aria-label="t('wavelets.layer.aria', { index: i + 1 })" />{{ i + 1 }}</label>
        <NumberField v-model="layer.denoise" :decimals="2" :step="0.01" :min="LAYER_VALUE_RANGE.min" :max="LAYER_VALUE_RANGE.max" :label="t('wavelets.layer.denoiseAria', { index: i + 1 })" />
        <NumberField v-model="layer.sharpen" :decimals="3" :step="0.005" :min="LAYER_VALUE_RANGE.min" :max="SHARPEN_MAX[wavelet.filter]" :label="t('wavelets.layer.sharpenAria', { index: i + 1 })" />
        <button type="button" class="btn small eye" :title="t('wavelets.layer.previewLocked', { index: i + 1 })" :aria-label="t('wavelets.layer.previewAria', { index: i + 1 })" disabled><svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M1.5 8s2.4-4.5 6.5-4.5S14.5 8 14.5 8 12.1 12.5 8 12.5 1.5 8 1.5 8z" /><circle cx="8" cy="8" r="2" /></svg></button>
        <input
          :value="layer.level"
          type="range"
          class="level"
          :min="LAYER_RANGE.min"
          :max="LAYER_RANGE.max"
          :aria-label="t('wavelets.layer.aria', { index: i + 1 })"
          :title="t('wavelets.layer.strengthTip', { index: i + 1 })"
          @input="moveSlider(i, $event)"
        />
        <span class="value">{{ formatPreview(layer.level) }}</span>
      </div>
    </div>

    <template #advanced>
      <div class="grp">
        <div class="gh">{{ t('wavelets.settings.heading') }}</div>
        <div class="col">
          <label class="chk" :title="t('wavelets.settings.automatic.tip')">
            <input v-model="wavelet.automatic" type="checkbox" />{{ t('wavelets.settings.automatic.label') }}
          </label>
          <label class="chk" :title="t('wavelets.settings.hold.tip')">
            <input v-model="wavelet.hold" type="checkbox" />{{ t('wavelets.settings.hold.label') }}
          </label>
        </div>
        <div class="sub" :title="t('wavelets.settings.spacing.tip')">{{ t('wavelets.settings.spacing.heading') }}</div>
        <div class="seg">
          <button type="button" :aria-pressed="wavelet.scheme === 'dyadic'" :title="t('wavelets.settings.spacing.dyadicTip')" @click="wavelet.scheme = 'dyadic'">
            {{ t('wavelets.settings.spacing.dyadic') }}
          </button>
          <button type="button" :aria-pressed="wavelet.scheme === 'linear'" :title="t('wavelets.settings.spacing.linearTip')" @click="wavelet.scheme = 'linear'">{{ t('wavelets.settings.spacing.linear') }}</button>
        </div>
        <label class="row gap" :title="t('wavelets.settings.firstLayer.tip')">{{ t('wavelets.settings.firstLayer.label') }} <NumberField v-model="wavelet.initialLayer" :width="52" /></label>
        <label class="row" :title="t('wavelets.settings.sizeStep.tip')">{{ t('wavelets.settings.sizeStep.label') }} <NumberField v-model="wavelet.stepIncrement" :width="52" /></label>
        <div class="sub">{{ t('wavelets.settings.filter.heading') }}</div>
        <div class="seg">
          <button type="button" :aria-pressed="wavelet.filter === 'default'" :title="t('wavelets.settings.filter.defaultTip')" @click="wavelet.filter = 'default'">{{ t('common.default') }}</button>
          <button type="button" :aria-pressed="wavelet.filter === 'gaussian'" :title="t('wavelets.settings.filter.gaussianTip')" @click="wavelet.filter = 'gaussian'">
            {{ t('wavelets.settings.filter.gaussian') }}
          </button>
        </div>
        <label class="chk linked" :title="t('wavelets.settings.linked.tip')">
          <input v-model="wavelet.linked" type="checkbox" />{{ t('wavelets.settings.linked.label') }}
        </label>
      </div>

      <div class="grp">
        <div class="gh">{{ t('wavelets.schemes.heading') }}</div>
        <!-- The list of saved schemes has no function yet; Load Scheme… and Save Scheme… work on a file. -->
        <select class="wide" :aria-label="t('wavelets.schemes.listAria')" :title="t('common.notAvailableYet')" disabled><option /></select>
        <div class="grid2 buttons">
          <button type="button" class="btn" :title="t('wavelets.schemes.loadTip')" @click="runAction('loadScheme')">{{ t('wavelets.schemes.load') }}</button>
          <button type="button" class="btn" :title="t('wavelets.schemes.saveTip')" @click="runAction('saveScheme')">{{ t('wavelets.schemes.save') }}</button>
        </div>
      </div>

      <div class="grp">
        <div class="col buttons">
          <div class="locked" :title="t('common.notAvailableYet')">
            <button type="button" class="btn" disabled>{{ t('wavelets.realign') }}</button>
            <span class="factor">{{ t('common.notAvailableYet') }}</span>
          </div>
          <button type="button" class="btn" :title="t('common.notAvailableYet')" disabled>{{ t('wavelets.stackAgain') }}</button>
        </div>
      </div>
    </template>
  </StepPanel>
</template>

<style scoped>
.colour {
  display: flex;
  gap: var(--s-16);
}
.gap {
  margin-top: var(--s-6);
}
.linked {
  margin-top: var(--s-6);
}
.head,
.layer {
  display: grid;
  grid-template-columns: 44px 1fr 1fr 60px;
  gap: var(--s-2) var(--s-8);
  align-items: center;
}
.head {
  font-size: var(--fs-s);
  color: var(--muted);
}
.layer {
  padding: var(--s-2) 0 var(--s-2);
}
.layer :deep(.num) {
  width: auto;
}
/* the slider takes the first three columns, its value stands right of it under the Preview button */
.layer .level {
  grid-column: 1 / 4;
}
.value {
  font-size: var(--fs-s);
  font-family: var(--font-mono);
  color: var(--muted);
  text-align: right;
}
.eye svg {
  display: block;
  margin: 0 auto;
  fill: none;
  stroke: currentColor;
  stroke-width: var(--icon-stroke);
}
.wide {
  width: 100%;
}
/* Load and save side by side; labels that are too long for half the panel in one language take a line each */
.buttons {
  display: flex;
  flex-wrap: wrap;
  gap: var(--s-6);
  margin-top: var(--s-8);
}
.buttons .btn {
  flex: 1 1 auto;
}
.locked {
  display: flex;
  flex-direction: column;
  gap: var(--s-2);
}
.factor {
  font-size: var(--fs-s);
  color: var(--muted);
}
</style>
