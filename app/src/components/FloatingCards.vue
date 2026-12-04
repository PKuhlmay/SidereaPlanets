<script setup lang="ts">
import { computed } from "vue";
import { canGoToBestFrame, goToBestFrame } from "../align";
import { t } from "../i18n";
import { decimalText } from "../i18n/format";
import { goToBestFrameHelp, rankedFrames } from "../logic/align";
import { seriesPoints } from "../logic/chart";
import { atLeast, imageKind } from "../logic/workflow";
import { session, settings } from "../state";
import FloatCard from "./FloatCard.vue";

// Frame List, Quality Graph (steps up to Best Frames) and Alignpoints Used for Stacking (Stack step) as cards over the image. A
// card is visible while its check mark in the Show menu is set.
const kind = computed(() => imageKind(session.view));
const showFramelist = computed(() => kind.value === "frame" && settings.align.showFramelist && session.step !== "empty");
const showGraph = computed(() => kind.value === "frame" && settings.align.showRegistrationgraph && session.step !== "empty");
const showPoints = computed(() => kind.value === "stack" && settings.stack.showAlignSections && atLeast(session.step, "limited"));

const rated = computed(() => session.frames.some((f) => f.quality !== null));

// After Align the best frame comes first (the ranking of Go to Best Frame).
const listed = computed(() => rankedFrames(session.frames));

const frameName = (index: number) => t("cards.frameList.frame", { index: index + 1 });
const setAll = (checked: boolean) => session.frames.forEach((f) => (f.checked = checked));

const chart = { left: 8, top: 10, width: 198, height: 78 };
const quality = computed(() => seriesPoints(listed.value.map((f) => f.quality ?? 0), chart));
const difference = computed(() => seriesPoints(listed.value.map((f) => f.difference ?? 0), chart));
</script>

<template>
  <FloatCard v-if="showFramelist" class="grow" :title="t('cards.frameList.title')" @close="settings.align.showFramelist = false">
    <div class="tools">
      <button type="button" class="btn" @click="setAll(true)">{{ t("cards.frameList.checkAll") }}</button>
      <button type="button" class="btn" @click="setAll(false)">{{ t("cards.frameList.checkNone") }}</button>
      <button type="button" class="btn" disabled :title="t('common.notAvailableYet')">{{ t("cards.frameList.clearList") }}</button>
    </div>
    <button
      type="button"
      class="btn best"
      :disabled="!canGoToBestFrame()"
      :title="atLeast(session.step, 'aligned') ? goToBestFrameHelp() : t('cards.frameList.runAlignFirst')"
      @click="goToBestFrame"
    >
      {{ t("cards.frameList.goToBest") }}
    </button>
    <div class="list">
      <label v-for="frame in listed" :key="frame.index" class="chk">
        <input v-model="frame.checked" type="checkbox" />{{ frameName(frame.index) }}
        <span v-if="frame.quality !== null" class="q">{{ t("cards.frameList.quality", { value: decimalText(frame.quality, 1) }) }}</span>
        <span v-if="frame.rotation !== null" class="q" :title="t('cards.frameList.rotationTip')">{{ t("cards.frameList.rotation", { value: decimalText(frame.rotation, 2) }) }}</span>
      </label>
    </div>
  </FloatCard>

  <FloatCard v-if="showGraph" :title="t('cards.graph.title')" @close="settings.align.showRegistrationgraph = false">
    <div class="body">
      <svg viewBox="0 0 214 96" width="100%" role="img" :aria-label="t('cards.graph.aria')">
        <text v-if="!rated" x="107" y="52" text-anchor="middle" class="none" fill="currentColor" opacity="0.6">{{ t("cards.graph.empty") }}</text>
        <template v-else>
          <path d="M8 10V88H206" fill="none" stroke="currentColor" opacity="0.25" />
          <polyline class="difference" :points="difference" fill="none" stroke="var(--series-2)" stroke-width="2" stroke-linejoin="round" />
          <polyline :points="quality" fill="none" stroke="var(--accent)" stroke-width="2" stroke-linejoin="round" />
        </template>
      </svg>
      <div class="legend">
        <span :title="t('cards.graph.qualityTip')"><i class="quality" />{{ t("cards.graph.quality") }}</span>
        <span :title="t('cards.graph.differenceTip')">
          <i class="difference" />{{ t("cards.graph.difference") }}
        </span>
      </div>
    </div>
  </FloatCard>

  <FloatCard v-if="showPoints" class="grow" :title="t('cards.alignpoints.title')" @close="settings.stack.showAlignSections = false">
    <div class="list">
      <label v-for="(point, i) in session.alignpoints" :key="i" class="chk">
        <input v-model="point.checked" type="checkbox" />{{ t("cards.alignpoints.point", { index: i + 1 }) }}
      </label>
    </div>
  </FloatCard>
</template>

<style scoped>
svg .none {
  font-size: var(--fs-xs);
}
.grow {
  flex: 0 1 auto;
}
/* three small buttons; where their labels do not fit one line of the card they wrap instead of leaving it */
.tools {
  display: flex;
  flex-wrap: wrap;
  gap: var(--s-4);
  padding: var(--s-6) var(--s-8) var(--s-2);
}
.tools .btn {
  flex: 1;
  height: var(--h-field);
  padding: 0 var(--s-4);
  font-size: var(--fs-s);
}
/* Go to Best Frame: a second row under the three buttons, the full width of the card */
.best {
  width: calc(100% - 16px);
  height: var(--h-field);
  margin: var(--s-4) var(--s-8) var(--s-2);
  padding: 0 var(--s-4);
  font-size: var(--fs-s);
}
.list {
  padding: var(--s-4) var(--s-8) var(--s-8);
  overflow: auto;
}
.list .chk {
  display: flex;
}
.q {
  margin-left: auto;
  font-family: var(--font-mono);
  color: var(--muted);
}
.q + .q {
  margin-left: var(--s-8);
}
.body {
  padding: var(--s-8) var(--s-8) var(--s-8);
}
.legend {
  display: flex;
  gap: var(--s-12);
  margin-top: var(--s-4);
  font-size: var(--fs-s);
  color: var(--muted);
}
.legend i {
  display: inline-block;
  width: 14px;
  height: 2px;
  margin-right: var(--s-6);
  vertical-align: middle;
  border-radius: 1px;
}
.legend i.quality {
  background: var(--accent);
}
.legend i.difference {
  background: var(--series-2);
}
/* Red light knows one hue, so there the second series is told apart by its dashes, in the graph and in the legend. */
[data-theme="redlight"] polyline.difference {
  stroke-dasharray: 4 3;
}
[data-theme="redlight"] .legend i.difference {
  background: repeating-linear-gradient(to right, var(--series-2) 0 var(--s-4), transparent var(--s-4) var(--s-6));
}
</style>
