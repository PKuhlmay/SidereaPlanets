<script setup lang="ts">
import { computed, onBeforeUnmount } from "vue";
import { t } from "../i18n";
import { playback, stopPlayback, togglePlayback } from "../playback";
import { MIN_PLAY_DURATION, PLAY_SPEEDS } from "../logic/playback";
import { showFrame, showNextFrame } from "../recording";
import { atLeast } from "../logic/workflow";
import { session } from "../state";
import NumberField from "./NumberField.vue";

// Frame bar of the Alignpoints, Align and Best Frames steps: status, Go to frame, previous and next frame (← and →), Play with its
// duration, a slider over all frames and the position. Empty before a recording is open.
const count = computed(() => session.info?.frameCount ?? 0);
const aligned = computed(() => atLeast(session.step, "aligned"));

// Go to frame counts from 1, the slider and the backend from 0.
const goto = computed({
  get: () => session.frame + 1,
  set: (frame: number) => void showFrame(frame - 1),
});

// Without the bar there is nobody to pause the film.
onBeforeUnmount(stopPlayback);
</script>

<template>
  <div class="framebar">
    <template v-if="session.info">
      <span class="state" :class="{ on: aligned }"><i />{{ aligned ? t("frames.aligned") : t("frames.loaded") }}</span>
      <label class="goto">{{ t("frames.goto") }} <NumberField v-model="goto" :min="1" :max="count" :label="t('frames.goto')" /></label>
      <span class="steps">
        <button
          type="button"
          class="nav"
          :disabled="session.frame <= 0"
          :title="t('frames.previous.tip')"
          :aria-label="t('frames.previous.label')"
          @click="showNextFrame(-1)"
        >
          <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M10 3.5 5.5 8l4.5 4.5" /></svg>
        </button>
        <button
          type="button"
          class="nav"
          :disabled="session.frame >= count - 1"
          :title="t('frames.next.tip')"
          :aria-label="t('frames.next.label')"
          @click="showNextFrame(1)"
        >
          <svg viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M6 3.5 10.5 8 6 12.5" /></svg>
        </button>
        <button
          type="button"
          class="nav play"
          :disabled="count < 2"
          :title="playback.playing ? t('frames.pause.tip') : t('frames.play.tip')"
          :aria-label="playback.playing ? t('frames.pause.label') : t('frames.play.label')"
          :aria-pressed="playback.playing"
          @click="togglePlayback()"
        >
          <svg v-if="playback.playing" viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M5.5 3.5v9M10.5 3.5v9" /></svg>
          <svg v-else viewBox="0 0 16 16" width="14" height="14" aria-hidden="true"><path d="M5 3.2v9.6L12.6 8z" /></svg>
        </button>
      </span>
      <label class="duration" :title="t('frames.duration.tip')">
        {{ t("frames.duration") }}
        <NumberField v-model="playback.duration" :decimals="1" :step="0.5" :min="MIN_PLAY_DURATION" :label="t('frames.duration')" />
      </label>
      <select v-model.number="playback.speed" class="speed" :title="t('frames.speed.tip')" :aria-label="t('frames.speed')">
        <option v-for="speed in PLAY_SPEEDS" :key="speed" :value="speed">{{ speed }}×</option>
      </select>
      <input
        type="range"
        min="0"
        :max="Math.max(0, count - 1)"
        :value="session.frame"
        :aria-label="t('frames.slider')"
        @input="showFrame(Number(($event.target as HTMLInputElement).value))"
      />
      <span class="position">{{ t("frames.position", { index: session.frame + 1, total: count }) }}</span>
    </template>
  </div>
</template>

<style scoped>
.framebar {
  display: flex;
  gap: var(--s-12);
  align-items: center;
  height: var(--bar);
  padding: 0 var(--s-12);
  background: var(--chrome);
  border-top: var(--hairline) solid var(--line);
}
.state {
  display: inline-flex;
  gap: var(--s-6);
  align-items: center;
  flex: none;
  min-width: 76px;
  white-space: nowrap;
  font-size: var(--fs-s);
  color: var(--muted);
}
.state i {
  width: var(--s-8);
  height: var(--s-8);
  background: var(--ok);
  border-radius: 50%;
  opacity: var(--o-disabled);
}
.state.on i {
  opacity: 1;
}
.state.on {
  font-weight: var(--fw-strong);
  color: var(--ok);
}
.goto,
.duration {
  display: flex;
  gap: var(--s-8);
  align-items: center;
  white-space: nowrap;
}
.steps {
  display: flex;
  gap: var(--s-2);
}
.nav {
  display: grid;
  place-items: center;
  width: var(--h-field);
  height: var(--h-field);
  padding: 0;
  color: var(--text);
  background: none;
  border: 0;
  border-radius: var(--r);
  cursor: pointer;
}
.nav:hover:not(:disabled) {
  background: var(--raised-h);
}
.nav:disabled {
  color: var(--off);
  cursor: default;
}
.nav svg {
  fill: none;
  stroke: currentColor;
  stroke-width: var(--icon-stroke);
  stroke-linecap: round;
  stroke-linejoin: round;
}
.play svg {
  fill: currentColor;
}
.position {
  min-width: 118px;
  text-align: right;
}
</style>
