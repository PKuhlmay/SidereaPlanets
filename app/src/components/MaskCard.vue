<script setup lang="ts">
import { closeFunction } from "../colour";
import { t } from "../i18n";
import { defaultRefine, functionLabel, REFINE_LIMITS } from "../logic/settings";
import { session, settings } from "../state";
import FloatCard from "./FloatCard.vue";
import RefineSlider from "./RefineSlider.vue";

// Masking card: limits the sharpening to the bright part of the stack (the planet), with a soft edge. Show mask shows the
// mask in the image area while the card is open (colour.ts); it is only a view and never saved.
const refine = settings.refine;

function reset() {
  const d = defaultRefine();
  Object.assign(refine, { maskOn: d.maskOn, threshold: d.threshold, feather: d.feather, invert: d.invert });
  session.showMask = false;
}
</script>

<template>
  <FloatCard class="fixed" :title="functionLabel('Masking')" @close="closeFunction('Masking')">
    <template #actions>
      <button type="button" class="link" @click="reset">{{ t("cards.reset") }}</button>
    </template>
    <div class="cardbody">
      <label class="chk" :title="t('colour.mask.useTip')">
        <input v-model="refine.maskOn" type="checkbox" />{{ t("colour.mask.use") }}
      </label>
      <RefineSlider
        v-model="refine.threshold"
        :title="t('colour.mask.threshold')"
        :label="t('colour.mask.threshold')"
        v-bind="REFINE_LIMITS.threshold"
        :help="t('colour.mask.thresholdHelp')"
      />
      <RefineSlider
        v-model="refine.feather"
        :title="t('colour.mask.feather')"
        :label="t('colour.mask.featherAria')"
        v-bind="REFINE_LIMITS.feather"
        :help="t('colour.mask.featherHelp')"
      />
      <div class="checks">
        <label class="chk" :title="t('colour.mask.invertTip')"><input v-model="refine.invert" type="checkbox" />{{ t("colour.mask.invert") }}</label>
        <label class="chk" :title="t('colour.mask.showTip')">
          <input v-model="session.showMask" type="checkbox" />{{ t("colour.mask.show") }}
        </label>
      </div>
    </div>
  </FloatCard>
</template>

<style scoped>
.checks {
  display: flex;
  gap: var(--s-12);
  margin-top: var(--s-6);
}
</style>
