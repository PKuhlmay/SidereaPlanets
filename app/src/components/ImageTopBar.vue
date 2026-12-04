<script setup lang="ts">
import { computed } from "vue";
import { showGroup } from "../appCommands";
import { t } from "../i18n";
import { showItems } from "../logic/menu";
import { imageKind } from "../logic/workflow";
import { session, settings } from "../state";
import MenuButton from "./MenuButton.vue";

// The row at the top of the image area (docs/design.md, "Show am Bild"): what the image shows at the left; Adjust ›
// (Wavelets) and the Show menu with the check boxes of the former action row at the right. The check marks that change
// nothing on screen yet are dimmed under "Not available yet".
defineProps<{ caption: string }>();

const kind = computed(() => imageKind(session.view));
const items = computed(() => showItems(kind.value));
const available = computed(() => items.value.filter((item) => item.available));
const locked = computed(() => items.value.filter((item) => !item.available));
// The check marks of a kind of image live in their own settings group; the keys come from `showItems`.
const group = computed(() => showGroup(kind.value));
</script>

<template>
  <div class="topbar">
    <span v-if="caption" class="chip">{{ caption }}</span>
    <span class="gap" />
    <button
      v-if="session.info && session.view === 'wavelets'"
      type="button"
      class="chip ctl"
      :aria-pressed="settings.wavelet.functionsOpen"
      :title="t('viewer.topbar.adjustTip')"
      @click="settings.wavelet.functionsOpen = !settings.wavelet.functionsOpen"
    >
      {{ t("viewer.topbar.adjust") }}
    </button>
    <MenuButton v-if="session.info && session.view !== 'open'" class="show" :label="t('viewer.topbar.show')" end :title="t('viewer.topbar.showTip')">
      <label v-for="item in available" :key="item.key" class="mi">
        <input v-model="group[item.key]" type="checkbox" :disabled="item.key === 'showRoi' && !session.roi" />{{ item.title }}
      </label>
      <template v-if="locked.length > 0">
        <hr />
        <div class="cap">{{ t("common.notAvailableYet") }}</div>
        <label v-for="item in locked" :key="item.key" class="mi" :title="t('common.notAvailableYet')">
          <input type="checkbox" :checked="false" disabled />{{ item.title }}
        </label>
      </template>
    </MenuButton>
  </div>
</template>

<style scoped>
.topbar {
  position: absolute;
  top: var(--s-8);
  right: var(--s-8);
  left: var(--s-8);
  z-index: 2;
  display: flex;
  gap: var(--s-6);
  align-items: center;
  pointer-events: none;
}
.gap {
  flex: 1;
}
.chip,
.show :deep(.btn) {
  display: inline-flex;
  align-items: center;
  height: var(--h-btn);
  padding: 0 var(--s-8);
  font-size: var(--fs-s);
  font-weight: var(--fw-strong);
  color: var(--on-canvas);
  white-space: nowrap;
  background: var(--canvas-chrome);
  border: var(--hairline) solid var(--canvas-line);
  border-radius: var(--r-l);
  backdrop-filter: blur(var(--blur));
}
/* the caption is a plate over the image: what it tells stands in the mono font, as every plate does */
.chip:not(.ctl) {
  font-family: var(--font-mono);
  font-weight: var(--fw);
}
.ctl,
.show {
  pointer-events: auto;
}
.ctl {
  cursor: pointer;
}
/* on the always dark image area the accent itself reads in both themes */
.ctl[aria-pressed="true"] {
  color: var(--accent);
  background: var(--accent-soft);
  border-color: var(--accent);
}
.show :deep(.btn:hover),
.ctl:not([aria-pressed="true"]):hover {
  background: var(--canvas-line);
}
.mi {
  display: flex;
  gap: var(--s-8);
  align-items: center;
  width: 100%;
  min-height: var(--h-field);
  padding: 0 var(--s-8);
  border-radius: var(--r);
  cursor: pointer;
}
.mi:hover:not(:has(input:disabled)) {
  background: var(--accent-soft);
}
.mi:has(input:disabled) {
  color: var(--off);
  cursor: default;
}
hr {
  margin: var(--s-4) 0;
  border: 0;
  border-top: var(--hairline) solid var(--line);
}
.cap {
  padding: var(--s-4) var(--s-8) var(--s-2);
  font-size: var(--fs-s);
  color: var(--muted);
}
</style>
