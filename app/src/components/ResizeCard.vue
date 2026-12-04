<script setup lang="ts">
import { computed } from "vue";
import { closeFunction } from "../colour";
import { t } from "../i18n";
import { resizeSource, resultSize } from "../geometryView";
import {
  defaultResize,
  RESIZE_LIMITS,
  RESIZE_METHODS,
  setResizeHeight,
  setResizeLock,
  setResizeWidth,
  sizeLabel,
  switchToPixels,
} from "../logic/geometry";
import { functionLabel } from "../logic/settings";
import { settings } from "../state";
import FloatCard from "./FloatCard.vue";
import MenuButton from "./MenuButton.vue";
import NumberField from "./NumberField.vue";

// Resize Image card: scales the picture by a percentage or to a size in pixels when it is saved. It does not change the
// preview; the card tells the size that is written.
const r = settings.geometry.resize;
const isDefault = computed(() => JSON.stringify(r) === JSON.stringify(defaultResize()));
const result = computed(() => resultSize());
const methodTitle = computed(() => {
  const method = RESIZE_METHODS.find((m) => m.id === r.method);
  return method ? t(method.labelKey) : "";
});

function setMode(mode: "percent" | "pixels") {
  const source = resizeSource();
  if (mode === "pixels" && source) switchToPixels(r, source);
  else r.mode = "percent";
}

const percent = computed({
  get: () => r.percent,
  set: (value: number) => (r.percent = Math.min(RESIZE_LIMITS.percent.max, Math.max(RESIZE_LIMITS.percent.min, Math.round(value)))),
});
const width = computed({
  get: () => result.value?.width ?? 0,
  set: (value: number) => {
    const source = resizeSource();
    if (source) setResizeWidth(r, value, source);
  },
});
const height = computed({
  get: () => result.value?.height ?? 0,
  set: (value: number) => {
    const source = resizeSource();
    if (source) setResizeHeight(r, value, source);
  },
});
function setLock(on: boolean) {
  const source = resizeSource();
  if (source) setResizeLock(r, on, source);
}
</script>

<template>
  <FloatCard class="fixed" :title="functionLabel('Resize Image')" @close="closeFunction('Resize Image')">
    <template #actions>
      <button type="button" class="link" :disabled="isDefault" :title="t('geometry.resize.resetTip')" @click="Object.assign(r, defaultResize())">{{ t("cards.reset") }}</button>
    </template>
    <div class="cardbody">
      <div class="seg">
        <button type="button" :aria-pressed="r.mode === 'percent'" :title="t('geometry.resize.percentTip')" @click="setMode('percent')">{{ t("geometry.resize.percent") }}</button>
        <button type="button" :aria-pressed="r.mode === 'pixels'" :title="t('geometry.resize.pixelsTip')" @click="setMode('pixels')">{{ t("geometry.resize.pixels") }}</button>
      </div>
      <template v-if="r.mode === 'percent'">
        <label class="row gap">
          {{ t("geometry.resize.sizePercent") }} <NumberField v-model="percent" :min="RESIZE_LIMITS.percent.min" :max="RESIZE_LIMITS.percent.max" :width="56" :label="t('geometry.resize.sizePercentAria')" />
        </label>
        <input v-model.number="percent" type="range" :min="RESIZE_LIMITS.percent.min" :max="RESIZE_LIMITS.percent.max" :aria-label="t('geometry.resize.sizeSliderAria')" />
      </template>
      <template v-else>
        <label class="row gap">
          {{ t("geometry.resize.width") }} <NumberField v-model="width" :min="RESIZE_LIMITS.side.min" :max="RESIZE_LIMITS.side.max" :width="64" :label="t('geometry.resize.widthAria')" />
        </label>
        <label class="row">
          {{ t("geometry.resize.height") }} <NumberField v-model="height" :min="RESIZE_LIMITS.side.min" :max="RESIZE_LIMITS.side.max" :width="64" :label="t('geometry.resize.heightAria')" />
        </label>
        <label class="chk" :title="t('geometry.resize.lockTip')">
          <input type="checkbox" :checked="r.lockAspect" @change="setLock(($event.target as HTMLInputElement).checked)" />{{ t("geometry.resize.lock") }}
        </label>
      </template>
      <div class="row" :title="t('geometry.resize.methodTip')">
        {{ t("geometry.resize.method") }}
        <MenuButton v-slot="{ close }" :label="methodTitle" plain end :title="t('geometry.resize.methodMenuTip')">
          <button v-for="method in RESIZE_METHODS" :key="method.id" type="button" class="mi" @click="close(), (r.method = method.id)">
            {{ t(method.labelKey) }}
          </button>
        </MenuButton>
      </div>
      <div class="row"><span class="muted">{{ t("geometry.resize.result") }}</span><span :aria-label="t('geometry.resize.resultAria')">{{ result ? sizeLabel(result) : "" }}</span></div>
      <p class="muted note">{{ t("geometry.resize.note") }}</p>
    </div>
  </FloatCard>
</template>

<style scoped>
.gap {
  margin-top: var(--s-6);
}
.muted {
  font-size: var(--fs-s);
  color: var(--muted);
}
.note {
  margin: var(--s-2) 0 0;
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
