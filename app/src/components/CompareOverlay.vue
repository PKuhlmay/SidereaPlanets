<script setup lang="ts">
import { compareLabelFits } from "../cropTool";
import { t } from "../i18n";

// The divider and the labels of View Compare over the image area (docs/design.md "Bildbereich"); the two images are drawn by
// ImageViewer. Only the strip around the line takes the pointer, the rest of the area keeps moving the image. The arrow keys move the
// divider too.
const props = defineProps<{ share: number; width: number }>();
const emit = defineEmits<{ move: [share: number] }>();

/** What a label needs between the divider and the edge: its own width and the margin. */
const LABEL_ROOM = 84;

let dragging = false;

function down(event: PointerEvent) {
  dragging = true;
  (event.currentTarget as Element).setPointerCapture(event.pointerId);
}

function move(event: PointerEvent) {
  if (!dragging || props.width <= 0) return;
  const area = (event.currentTarget as HTMLElement).parentElement?.getBoundingClientRect();
  if (area) emit("move", (event.clientX - area.left) / props.width);
}

function key(event: KeyboardEvent) {
  if (event.key !== "ArrowLeft" && event.key !== "ArrowRight") return;
  event.preventDefault();
  event.stopPropagation();
  emit("move", props.share + (event.key === "ArrowRight" ? 0.05 : -0.05));
}
</script>

<template>
  <div class="compare">
    <span v-if="compareLabelFits(share, width, LABEL_ROOM, 'before')" class="side before">{{ t("cards.compare.before") }}</span>
    <span v-if="compareLabelFits(share, width, LABEL_ROOM, 'after')" class="side after">{{ t("cards.compare.after") }}</span>
    <div
      class="divider"
      :style="{ left: `${share * 100}%` }"
      role="slider"
      tabindex="0"
      :aria-label="t('cards.compare.dividerAria')"
      :aria-valuenow="Math.round(share * 100)"
      aria-valuemin="2"
      aria-valuemax="98"
      :title="t('cards.compare.dividerTip')"
      @pointerdown.stop="down"
      @pointermove="move"
      @pointerup="dragging = false"
      @pointercancel="dragging = false"
      @keydown="key"
    >
      <span class="line" />
      <span class="grip" aria-hidden="true">‹ ›</span>
    </div>
  </div>
</template>

<style scoped>
.compare {
  position: absolute;
  inset: 0;
  pointer-events: none;
}
.side {
  position: absolute;
  bottom: var(--s-12);
  display: inline-flex;
  align-items: center;
  height: var(--h-field);
  padding: 0 var(--s-8);
  font: var(--fs-s) var(--font-mono);
  color: var(--on-canvas);
  background: var(--canvas-chrome);
  border: var(--hairline) solid var(--canvas-line);
  border-radius: var(--r-l);
}
.before {
  left: var(--s-12);
}
.after {
  right: var(--s-12);
}
.divider {
  position: absolute;
  top: 0;
  bottom: 0;
  display: grid;
  place-items: center;
  width: var(--s-32);
  cursor: ew-resize;
  pointer-events: auto;
  transform: translateX(-50%);
}
.divider:focus-visible {
  outline: none;
}
.divider:focus-visible .grip {
  box-shadow: 0 0 0 var(--focus-w) var(--accent);
}
.line {
  position: absolute;
  top: 0;
  bottom: 0;
  width: var(--s-2);
  background: var(--on-canvas);
  box-shadow: 0 0 var(--s-2) var(--scrim);
}
/* the image area stays dark in both themes, so the grip uses the colors of the other canvas controls */
.grip {
  position: relative;
  display: grid;
  place-items: center;
  width: var(--h-field);
  height: var(--h-btn);
  font-size: var(--fs-xs);
  font-weight: var(--fw-strong);
  color: var(--accent);
  background: var(--canvas-chrome);
  border: var(--hairline) solid var(--accent);
  border-radius: var(--r);
}
</style>
