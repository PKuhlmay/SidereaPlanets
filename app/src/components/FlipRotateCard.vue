<script setup lang="ts">
import { computed } from "vue";
import { closeFunction } from "../colour";
import { t } from "../i18n";
import { editOrientation, pictureSize } from "../geometryView";
import {
  ANGLE_LIMITS,
  defaultOrientation,
  flipHorizontally,
  flipVertically,
  rotate,
  ROTATION_METHODS,
  setAngle,
  sizeLabel,
  type RotationMethod,
} from "../logic/geometry";
import { functionLabel } from "../logic/settings";
import { session, settings } from "../state";
import FloatCard from "./FloatCard.vue";
import NumberField from "./NumberField.vue";

// Flip and Rotate card: mirrors the picture, turns it by 90° or by any angle, and chooses
// how the pixels in between are calculated. The image area shows the result; while the crop tool is open nothing here can change.
const o = settings.geometry.orientation;
const canEdit = computed(() => !session.crop.editing);
const isDefault = computed(() => JSON.stringify(o) === JSON.stringify(defaultOrientation()));
const size = computed(() => {
  const s = pictureSize();
  return s ? sizeLabel(s) : "";
});

const angle = computed({
  get: () => o.angle,
  set: (degrees: number) => editOrientation((v) => setAngle(v, degrees)),
});
const setMethod = (method: RotationMethod) => editOrientation((v) => (v.method = method));
const setCropToFit = (on: boolean) => editOrientation((v) => (v.cropToFit = on));
const reset = () => editOrientation((v) => Object.assign(v, defaultOrientation()));
</script>

<template>
  <FloatCard class="fixed" :title="functionLabel('Flip and Rotate')" @close="closeFunction('Flip and Rotate')">
    <template #actions>
      <button type="button" class="link" :disabled="!canEdit || isDefault" :title="t('geometry.resetTip')" @click="reset">{{ t("cards.reset") }}</button>
    </template>
    <div class="cardbody">
      <div class="sub first">{{ t("geometry.flip.title") }}</div>
      <div class="seg">
        <button
          type="button"
          :aria-pressed="o.flipHorizontal"
          :disabled="!canEdit"
          :title="t('geometry.flip.horizontalTip')"
          @click="editOrientation(flipHorizontally)"
        >
          {{ t("geometry.flip.horizontal") }}
        </button>
        <button
          type="button"
          :aria-pressed="o.flipVertical"
          :disabled="!canEdit"
          :title="t('geometry.flip.verticalTip')"
          @click="editOrientation(flipVertically)"
        >
          {{ t("geometry.flip.vertical") }}
        </button>
      </div>
      <div class="sub">{{ t("geometry.rotate.title") }}</div>
      <div class="seg">
        <button type="button" :disabled="!canEdit" :title="t('geometry.rotate.left90Tip')" @click="editOrientation((v) => rotate(v, -90))">
          {{ t("geometry.rotate.left90") }}
        </button>
        <button type="button" :disabled="!canEdit" :title="t('geometry.rotate.right90Tip')" @click="editOrientation((v) => rotate(v, 90))">
          {{ t("geometry.rotate.right90") }}
        </button>
        <button type="button" :disabled="!canEdit" :title="t('geometry.rotate.turn180Tip')" @click="editOrientation((v) => rotate(v, 180))">{{ t("geometry.rotate.turn180") }}</button>
      </div>
      <label class="row gap" :title="t('geometry.angle.tip')">
        {{ t("geometry.angle.label") }}
        <NumberField
          v-model="angle"
          :decimals="1"
          :step="ANGLE_LIMITS.step"
          :min="ANGLE_LIMITS.min"
          :max="ANGLE_LIMITS.max"
          :width="64"
          :disabled="!canEdit"
          :label="t('geometry.angle.fieldAria')"
        />
      </label>
      <input
        :value="o.angle"
        type="range"
        :min="ANGLE_LIMITS.min"
        :max="ANGLE_LIMITS.max"
        :step="ANGLE_LIMITS.step"
        :disabled="!canEdit"
        :aria-label="t('geometry.angle.sliderAria')"
        @input="angle = Number(($event.target as HTMLInputElement).value)"
      />
      <div class="row" :title="t('geometry.interpolation.tip')">
        {{ t("geometry.interpolation.label") }}
        <div class="seg small">
          <button
            v-for="method in ROTATION_METHODS"
            :key="method.id"
            type="button"
            :aria-pressed="o.method === method.id"
            :disabled="!canEdit"
            @click="setMethod(method.id)"
          >
            {{ t(method.labelKey) }}
          </button>
        </div>
      </div>
      <label class="chk" :title="t('geometry.cropToFit.tip')">
        <input
          type="checkbox"
          :checked="o.cropToFit"
          :disabled="!canEdit"
          @change="setCropToFit(($event.target as HTMLInputElement).checked)"
        />{{ t("geometry.cropToFit.label") }}
      </label>
      <div class="row"><span class="muted">{{ t("geometry.picture.label") }}</span><span :aria-label="t('geometry.picture.aria')">{{ size }}</span></div>
      <p v-if="!canEdit" class="muted note">{{ t("geometry.finishCropFirst") }}</p>
    </div>
  </FloatCard>
</template>

<style scoped>
.first {
  margin-top: 0;
}
.gap {
  margin-top: var(--s-6);
}
.small {
  width: 140px;
}
.muted {
  font-size: var(--fs-s);
  color: var(--muted);
}
.note {
  margin: var(--s-2) 0 0;
}
</style>
