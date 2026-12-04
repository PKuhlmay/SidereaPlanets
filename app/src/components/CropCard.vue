<script setup lang="ts">
import { computed } from "vue";
import { cancelCrop, cropImageSize, finishCrop, resetCrop, setCropFormat } from "../cropTool";
import { t } from "../i18n";
import { CROP_FORMATS, isFull, sizeText } from "../logic/crop";
import { functionLabel } from "../logic/settings";
import { session } from "../state";
import FloatCard from "./FloatCard.vue";

// The card of the crop tool (docs/design.md "Zuschneiden"): Format, the size of the rectangle, Reset, Cancel and Done. Closing
// the card is Cancel. The rectangle itself is drawn by CropOverlay and dragged in ImageViewer.
const wholeImage = computed(() => {
  const draft = session.crop.draft;
  const size = cropImageSize();
  return !draft || !size || isFull(draft, size.width, size.height);
});
const size = computed(() => (session.crop.draft ? sizeText(session.crop.draft) : ""));
</script>

<template>
  <FloatCard class="fixed" :title="functionLabel('Crop')" @close="cancelCrop">
    <template #actions>
      <button type="button" class="link" :title="t('crop.resetTip')" @click="resetCrop">{{ t("cards.reset") }}</button>
    </template>
    <div class="cardbody">
      <div class="sub first">{{ t("crop.format.title") }}</div>
      <div class="seg">
        <button
          v-for="format in CROP_FORMATS"
          :key="format.id"
          type="button"
          :aria-pressed="session.crop.format === format.id"
          :title="format.aspect ? t('crop.format.fixedTip', { format: t(format.labelKey) }) : t('crop.format.freeTip')"
          @click="setCropFormat(format.id)"
        >
          {{ t(format.labelKey) }}
        </button>
      </div>
      <div class="row"><span class="muted">{{ t("crop.size.label") }}</span><span :aria-label="t('crop.size.aria')">{{ size }}</span></div>
      <p class="hint">
        {{
          wholeImage
            ? t("crop.hint.draw")
            : t("crop.hint.edit")
        }}
      </p>
      <div class="buttons">
        <button type="button" class="btn" :title="t('crop.cancelTip')" @click="cancelCrop">{{ t("common.cancel") }}</button>
        <button type="button" class="btn next" :title="t('crop.doneTip')" @click="finishCrop">{{ t("crop.done") }}</button>
      </div>
    </div>
  </FloatCard>
</template>

<style scoped>
.first {
  margin-top: 0;
}
.muted,
.hint {
  font-size: var(--fs-s);
  color: var(--muted);
}
.hint {
  margin: var(--s-2) 0 var(--s-8);
}
.buttons {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: var(--s-8);
}
</style>
