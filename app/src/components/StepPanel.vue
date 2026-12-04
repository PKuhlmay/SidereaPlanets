<script setup lang="ts">
import { computed } from "vue";
import { runAction } from "../actions";
import { t } from "../i18n";
import { chooseFiles } from "../recording";
import { againDiscards, againLabel, stepAfter, stepRunning, stepBefore, stepInfo, stepNumber, viewSteps, type ViewStep } from "../logic/workflow";
import { session, status } from "../state";
import { advancedOpen, nextOpen, progress, resultOf, states, toggleAdvanced } from "../steps";
import SaveImageMenu from "./SaveImageMenu.vue";

// The left panel for one step (docs/design.md, "Schrittpanel"): the result of the step before, the header, the key
// settings (default slot), the rest under Advanced (slot `advanced`, `more` settings) and the foot with the action.
const props = defineProps<{ id: ViewStep; more?: number }>();

const info = computed(() => stepInfo(props.id));
const busy = computed(() => status.busy !== null);
// The action whose calculation runs now shows a spinner; every action stays locked until it is done.
const running = computed(() => stepRunning(props.id, status.busy?.name ?? null));
const previewRunning = computed(() => status.busy?.name === "Update Preview");
const done = computed(() => states.value[props.id].status === "done");
const isNext = computed(() => nextOpen.value === props.id);
// After Save image everything is done and Save stays open with its result.
const finished = computed(() => props.id === "save" && done.value && isNext.value);

const before = computed(() => stepBefore(props.id));
const after = computed(() => stepAfter(props.id));
const advanced = computed(() => advancedOpen[props.id] === true);

function run(id: ViewStep) {
  switch (id) {
    case "open":
      void chooseFiles();
      break;
    case "alignpoints":
      void runAction("setAlignpoints");
      break;
    case "align":
      void runAction("align");
      break;
    case "limit":
      void runAction("limit");
      break;
    case "stack":
      void runAction("stack");
      break;
    case "wavelets":
      void runAction("doAll");
      break;
    case "save":
      break;
  }
}
</script>

<template>
  <aside class="steppanel" :aria-label="info.label">
    <div class="scroll">
      <p v-if="isNext && before" class="prev">{{ t("steps.panel.previousResult", { step: stepInfo(before).label, result: resultOf(before) }) }}</p>
      <header class="head">
        <div class="count">{{ t("steps.panel.count", { number: stepNumber(id), total: viewSteps.length }) }}</div>
        <h2>{{ info.label }}</h2>
        <p>{{ info.sentence }}</p>
      </header>

      <slot />

      <template v-if="more">
        <button type="button" class="adv" :aria-expanded="advanced" @click="toggleAdvanced(id)">
          <span>{{ advanced ? "▾" : "▸" }} {{ t("steps.panel.advanced") }}</span><span class="n">{{ t("steps.panel.moreSettings", { count: more }) }}</span>
        </button>
        <div v-if="advanced" class="advanced"><slot name="advanced" /></div>
      </template>
    </div>

    <footer class="foot">
      <!-- After Save image: the file name, Save Image for another file, then the way to the next recording -->
      <template v-if="finished">
        <p class="result">{{ t("steps.panel.result", { result: resultOf(id) }) }}</p>
        <SaveImageMenu source="wavelet" :disabled="busy" />
        <button
          type="button"
          class="btn next wide"
          :disabled="busy"
          :title="stepInfo('open').actionExplanation"
          @click="chooseFiles"
        >
          {{ againLabel("open") }}
        </button>
      </template>

      <!-- A done step opened again: its result, the action as a standard button, and the way on -->
      <template v-else-if="done">
        <p class="result">{{ t("steps.panel.result", { result: resultOf(id) }) }}</p>
        <div class="line">
          <button
            v-if="id === 'wavelets'"
            type="button"
            class="btn"
            :class="{ running: previewRunning }"
            :aria-busy="previewRunning"
            :disabled="busy"
            :title="t('steps.panel.updatePreviewTip')"
            @click="runAction('process')"
          >
            <span v-if="previewRunning" class="busy-spinner" aria-hidden="true"></span>{{ t("steps.panel.updatePreview") }}
          </button>
          <button type="button" class="btn wide" :class="{ running }" :aria-busy="running" :disabled="busy" :title="info.actionExplanation" @click="run(id)">
            <span v-if="running" class="busy-spinner" aria-hidden="true"></span>{{ againLabel(id) }}
          </button>
        </div>
        <p v-if="againDiscards(id, progress)" class="then">{{ t("steps.panel.discardsLater") }}</p>
        <SaveImageMenu v-if="id === 'stack'" source="stack" :disabled="busy" />
        <button type="button" class="btn next wide" :disabled="busy" @click="session.view = nextOpen">
          {{ t("steps.panel.continue", { step: stepInfo(nextOpen).label }) }}
        </button>
      </template>

      <!-- The open step: its action filled, and what comes then -->
      <template v-else>
        <div class="line">
          <button
            v-if="id === 'wavelets'"
            type="button"
            class="btn"
            :class="{ running: previewRunning }"
            :aria-busy="previewRunning"
            :disabled="busy"
            :title="t('steps.panel.updatePreviewTip')"
            @click="runAction('process')"
          >
            <span v-if="previewRunning" class="busy-spinner" aria-hidden="true"></span>{{ t("steps.panel.updatePreview") }}
          </button>
          <SaveImageMenu v-if="id === 'save'" source="wavelet" filled :disabled="busy" />
          <button v-else type="button" class="btn next wide" :class="{ running }" :aria-busy="running" :disabled="busy" :title="info.actionExplanation" @click="run(id)">
            <span v-if="running" class="busy-spinner" aria-hidden="true"></span>{{ info.action }}
          </button>
        </div>
        <p v-if="after" class="then">{{ t("steps.panel.then", { step: stepInfo(after).label }) }}</p>
      </template>
    </footer>
  </aside>
</template>

<style scoped>
.steppanel {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  background: var(--panel);
  border-right: var(--hairline) solid var(--line);
}
.scroll {
  flex: 1;
  min-height: 0;
  padding: var(--s-12) var(--s-12) var(--s-12);
  overflow: auto;
}
/* the panel is fixed at 320 px and the rows are built for one line, but a long label (German, French) wraps onto a second line
   instead of being cut off; the field keeps its place at the right */
.scroll :deep(.row) {
  white-space: normal;
}
.scroll :deep(.row > .num),
.scroll :deep(.row > select) {
  flex: none;
}
.prev,
.result {
  margin: 0 0 var(--s-8);
  font-size: var(--fs-s);
  color: var(--ok);
}
.result {
  margin-bottom: var(--s-8);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.head {
  margin-bottom: var(--s-8);
}
.count {
  font-size: var(--fs-s);
  color: var(--muted);
}
.head h2 {
  margin: var(--s-2) 0 var(--s-4);
  font-size: var(--fs-l);
  font-weight: var(--fw-strong);
}
.head p {
  margin: 0;
  font-size: var(--fs-s);
  line-height: var(--lh);
  color: var(--muted);
}
.adv {
  display: flex;
  align-items: center;
  justify-content: space-between;
  width: 100%;
  min-height: var(--h-row);
  margin-top: var(--s-8);
  padding: 0;
  font-weight: var(--fw-strong);
  text-align: left;
  background: none;
  border: 0;
  border-top: var(--hairline) solid var(--line);
  cursor: pointer;
}
.adv .n {
  font-size: var(--fs-s);
  font-weight: var(--fw);
  color: var(--muted);
}
.adv:hover span:first-child {
  color: var(--accent-ink);
}
.foot {
  display: flex;
  flex-direction: column;
  gap: var(--s-6);
  padding: var(--s-12);
  border-top: var(--hairline) solid var(--line);
}
.foot .result {
  margin: 0;
}
/* Two actions side by side in a panel of fixed width. Both share the line; a pair that is too long in one language takes two lines
   instead of leaving the panel. */
.line {
  display: flex;
  flex-wrap: wrap;
  gap: var(--s-6);
}
.line > .btn {
  flex: 1 1 auto;
  width: auto;
  padding: 0 var(--s-8);
}
.wide {
  flex: 1;
  width: 100%;
}
.line > :deep(.mw) {
  flex: 1;
}
.then {
  margin: 0;
  font-size: var(--fs-s);
  color: var(--muted);
}
</style>
