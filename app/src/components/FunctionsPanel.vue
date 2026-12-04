<script setup lang="ts">
import { computed } from "vue";
import { runAction } from "../actions";
import { isMono, toggleFunction } from "../colour";
import { t } from "../i18n";
import { functionHelp, isFunctionLocked } from "../logic/colour";
import {
  BRIGHTNESS_RANGE,
  CONTRAST_RANGE,
  contrastField,
  contrastSlider,
  functionLabel,
  functionNames,
} from "../logic/settings";
import { session, settings } from "../state";
import NumberField from "./NumberField.vue";

// Right panel of the Wavelets step (Adjustments). Every button is a switch for its own card over the image
// (FunctionCards.vue); the buttons whose card does not exist yet are dimmed and locked. Contrast/Brightness and
// Remember · Restore · Difference live here.
const wavelet = settings.wavelet;
const hasImage = computed(() => (session.processedImage ?? session.stackImage) !== null);
// Grayscale recordings have no color channels to align or balance: those two buttons are locked.
const mono = computed(() => isMono());
const hasCopy = computed(() => session.clipboardImage !== null);

const contrast = computed({
  get: () => contrastField(wavelet.contrast),
  set: (field: number) => (wavelet.contrast = contrastSlider(field)),
});

// A name with a slash may wrap after it ("Denoise/" over "Deringing"); the button is a third of the panel wide.
const breakable = (name: string) => name.replace("/", "/\u200b");

function resetContrast() {
  wavelet.contrast = 250;
  wavelet.brightness = 0;
}
</script>

<template>
  <aside class="side right" :aria-label="t('cards.panel.title')">
    <div class="grp">
      <div class="gh">{{ t("cards.panel.title") }}</div>
      <div class="fx">
        <button
          v-for="name in functionNames"
          :key="name"
          type="button"
          class="btn wrap"
          :aria-pressed="name === 'Crop' ? session.crop.editing : wavelet.functions.includes(name)"
          :disabled="isFunctionLocked(name, mono)"
          :title="functionHelp(name, mono)"
          @click="toggleFunction(name)"
        >
          {{ breakable(functionLabel(name)) }}
        </button>
      </div>
    </div>

    <div class="grp">
      <div class="gh">
        {{ t("cards.panel.contrastBrightness") }}
        <span>
          <!-- Keep has no effect yet (the state is only stored), so it is locked. -->
          <button type="button" class="link" disabled :title="t('common.notAvailableYet')">{{ t("cards.panel.keep") }}</button>
          <button type="button" class="link" @click="resetContrast">{{ t("cards.reset") }}</button>
        </span>
      </div>
      <!-- Each slider has its label and its field right above it. -->
      <label class="row">{{ t("cards.panel.contrast") }} <NumberField v-model="contrast" :width="62" /></label>
      <input v-model.number="wavelet.contrast" type="range" :min="CONTRAST_RANGE.min" :max="CONTRAST_RANGE.max" :aria-label="t('cards.panel.contrast')" />
      <label class="row gap">{{ t("cards.panel.brightness") }} <NumberField v-model="wavelet.brightness" :width="62" /></label>
      <input v-model.number="wavelet.brightness" type="range" :min="BRIGHTNESS_RANGE.min" :max="BRIGHTNESS_RANGE.max" :aria-label="t('cards.panel.brightness')" />
    </div>

    <div class="grp">
      <div class="seg">
        <button type="button" :disabled="!hasImage" :title="t('cards.panel.rememberTip')" @click="runAction('copyTo')">
          {{ t("cards.panel.remember") }}
        </button>
        <button type="button" :disabled="!hasCopy" :title="t('cards.panel.restoreTip')" @click="runAction('loadTo')">{{ t("cards.panel.restore") }}</button>
        <button
          type="button"
          :disabled="!hasCopy"
          :aria-pressed="session.toneView === 'difference'"
          :title="t('cards.panel.differenceTip')"
          @click="runAction('difference')"
        >
          {{ t("cards.panel.difference") }}
        </button>
      </div>
      <div class="sub">{{ t("cards.panel.show") }}</div>
      <div class="col">
        <label class="chk"><input v-model="session.toneView" type="radio" name="toggle" value="current" />{{ t("cards.panel.currentImage") }}</label>
        <label class="chk"><input v-model="session.toneView" type="radio" name="toggle" value="clipboard" :disabled="!hasCopy" />{{ t("cards.panel.rememberedImage") }}</label>
      </div>
    </div>
  </aside>
</template>

<style scoped>
.fx {
  display: grid;
  grid-template-columns: repeat(3, minmax(0, 1fr));
  gap: var(--s-6);
}
.wrap {
  height: auto;
  min-height: calc(var(--h-btn) + var(--s-8));
  padding: var(--s-2);
  font-size: var(--fs-s);
  line-height: var(--lh);
  white-space: normal;
  /* a long word (German, French) breaks at a syllable or, failing that, anywhere, instead of leaving the button */
  overflow-wrap: anywhere;
  hyphens: auto;
}
.gap {
  margin-top: var(--s-4);
}
</style>
