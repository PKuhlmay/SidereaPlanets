<script setup lang="ts">
import { closeFunction } from "../colour";
import { t } from "../i18n";
import { defaultRefine, functionLabel, REFINE_LIMITS } from "../logic/settings";
import { settings } from "../state";
import FloatCard from "./FloatCard.vue";
import RefineSlider from "./RefineSlider.vue";

// Denoise/Deringing card: edge-preserving smoothing, and the dark ring next to bright edges lifted back to the level of the
// stack. Both start from the sharpened image and the stack it was made from (crates/core/src/refine.rs).
const refine = settings.refine;

function reset() {
  const d = defaultRefine();
  Object.assign(refine, { denoise: d.denoise, deringing: d.deringing, radius: d.radius });
}
</script>

<template>
  <FloatCard class="fixed" :title="functionLabel('Denoise/Deringing')" @close="closeFunction('Denoise/Deringing')">
    <template #actions>
      <button type="button" class="link" @click="reset">{{ t("cards.reset") }}</button>
    </template>
    <div class="cardbody">
      <RefineSlider
        v-model="refine.denoise"
        :title="t('colour.denoise.denoise')"
        :label="t('colour.denoise.denoiseAria')"
        v-bind="REFINE_LIMITS.percent"
        :help="t('colour.denoise.denoiseHelp')"
      />
      <RefineSlider
        v-model="refine.deringing"
        :title="t('colour.denoise.deringing')"
        :label="t('colour.denoise.deringingAria')"
        v-bind="REFINE_LIMITS.percent"
        :help="t('colour.denoise.deringingHelp')"
      />
      <RefineSlider
        v-model="refine.radius"
        :title="t('colour.denoise.radius')"
        :label="t('colour.denoise.radiusAria')"
        v-bind="REFINE_LIMITS.radius"
        :help="t('colour.denoise.radiusHelp')"
      />
      <p class="hint">{{ t("colour.denoise.hint") }}</p>
    </div>
  </FloatCard>
</template>

<style scoped>
.hint {
  margin: var(--s-6) 0 0;
  font-size: var(--fs-s);
  color: var(--muted);
}
</style>
