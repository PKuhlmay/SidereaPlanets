<script setup lang="ts">
import { computed } from "vue";
import { runAction } from "../actions";
import { CAMERA_ANGLE, derotationSummary, localInputValue, parseLocalInput, PLANETS, utcText } from "../logic/derotation";
import { atLeast } from "../logic/workflow";
import { session, settings } from "../state";
import NumberField from "./NumberField.vue";
import StepPanel from "./StepPanel.vue";

// Step 5 Stack: the key Stacking options; the others and Create AVI under Advanced. Everything shown here works;
// what the stack cannot do (a larger or smaller result, other video codecs) is not offered (docs/stacking.md, "Nicht umgesetzt").
// De-rotate images opens its settings below the check box; derotation.ts asks the core for the line at the bottom.
const stack = settings.stack;

const hasTimestamps = computed(() => session.info?.hasTimestamps ?? false);
const startTimeIsGuess = computed(() => session.info?.startTimeFromFileDate ?? false);
const summary = computed(() => (stack.derotate && session.derotation ? derotationSummary(session.derotation) : null));

function onStartTime(event: Event) {
  const value = parseLocalInput((event.target as HTMLInputElement).value);
  if (value !== null) stack.startTime = value;
}
</script>

<template>
  <StepPanel id="stack" :more="7">
    <label
      class="row"
      title="How many of the nearest alignpoints decide how a pixel is shifted: more is smoother, fewer is more local."
    >
      Use nearest points <NumberField v-model="stack.nearestPoints" />
    </label>
    <label class="chk" title="Shifts each part of the image by its own movement; off moves every frame as a whole."><input v-model="stack.correctGeometry" type="checkbox" />Correct geometry</label>

    <template #advanced>
      <div class="grp">
        <div class="gh">Stacking Options</div>
        <div class="col">
          <label class="chk" title="Levels the brightness of the frames before stacking; helps when clouds pass by."><input v-model="stack.normalize" type="checkbox" />Even out frame brightness</label>
          <label
            class="chk"
            title="Spreads the brightness of the stack over the full range, from its darkest to its brightest value, the same for all colors. Shows faint detail; the stack is brighter and has more contrast than the frames."
          ><input v-model="stack.stretchHistogram" type="checkbox" />Stretch histogram after stacking</label>
          <label
            class="chk"
            title="Turns every frame back to the middle of the recording by the rotation of the planet, so that details at the edge of the disc stay sharp. Needs the date and time of the recording."
          ><input v-model="stack.derotate" type="checkbox" />De-rotate images</label>
          <div v-if="stack.derotate" class="derot">
            <div class="label">Planet</div>
            <div class="seg">
              <button
                v-for="p in PLANETS"
                :key="p.value"
                type="button"
                :aria-pressed="stack.planet === p.value"
                title="The planet in the recording: it decides how fast it turns and how flattened it is."
                @click="stack.planet = p.value"
              >
                {{ p.title }}
              </button>
            </div>
            <div v-if="!hasTimestamps" class="starttime">
              <label class="row" title="When the first frame was taken, in the time zone of this computer. The file has no time for its frames.">
                Start time
                <input class="when" type="datetime-local" :value="localInputValue(stack.startTime)" @change="onStartTime" />
              </label>
              <div v-if="stack.startTime !== null" class="note">{{ utcText(stack.startTime) }}{{ startTimeIsGuess ? " · taken from the file date, check it" : "" }}</div>
              <div v-else class="note">Enter date and time of the first frame, every part of the field</div>
            </div>
            <label
              class="row"
              title="How far the camera was turned, in degrees counter-clockwise on the screen. 0 means celestial north is up in the picture."
            >
              Camera angle (°)
              <NumberField v-model="stack.cameraAngle" :decimals="1" :min="CAMERA_ANGLE.min" :max="CAMERA_ANGLE.max" label="Camera angle" />
            </label>
            <label class="chk" title="The picture is a mirror image, as a single mirror in the light path makes it: east is on the right when north is up."><input v-model="stack.mirrored" type="checkbox" />Mirrored image</label>
            <div v-if="summary" class="summary">
              <div :class="summary.isProblem ? 'problem' : 'line'">{{ summary.text }}</div>
              <div v-if="summary.hint" class="note">{{ summary.hint }}</div>
            </div>
            <div v-if="hasTimestamps" class="note">The file has a time for every frame.</div>
          </div>
        </div>
        <label class="row" title="Pixels at the edge of each frame that are left out of the stack, in pixels.">
          Ignore edge pixels (px) <NumberField v-model="stack.edgePixels" />
        </label>
      </div>

      <div class="grp">
        <div class="gh" title="Saves the aligned frames as a video, for example for animations or other software.">Create AVI</div>
        <label class="row">Frame rate (fps) <NumberField v-model="stack.framerate" :width="84" /></label>
        <div class="sub">Aligned video</div>
        <button
          type="button"
          class="btn"
          :disabled="!atLeast(session.step, 'aligned')"
          title="Saves the kept frames, aligned, as an AVI video."
          @click="runAction('saveAligned')"
        >
          Save Aligned Video…
        </button>
        <label class="chk" title="Puts the sharpest frames first in the video."><input v-model="stack.sortOnQuality" type="checkbox" />Sort by quality</label>
        <div class="sub">Averaged video</div>
        <button
          type="button"
          class="btn"
          :disabled="!atLeast(session.step, 'aligned')"
          title="Saves a video in which each frame is the average of several aligned frames in a row; the number is set below."
          @click="runAction('saveIntegrated')"
        >
          Save Averaged Video…
        </button>
        <label class="row start" title="Each video frame is the average of this many aligned frames in a row.">Average of <NumberField v-model="stack.averageFrames" :width="56" label="Average of n frames" /> frames</label>
      </div>
    </template>
  </StepPanel>
</template>

<style scoped>
.start {
  justify-content: flex-start;
}
/* De-rotate images: settings below the check box, indented (docs/design.md, "Derotation"). */
.derot {
  display: flex;
  flex-direction: column;
  gap: 6px;
  padding-left: 18px;
  margin: 2px 0 4px;
}
.starttime {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.label,
.note {
  font-size: var(--fs-s);
  color: var(--muted);
}
.line {
  font-size: var(--fs-s);
  color: var(--text);
}
.problem {
  font-size: var(--fs-s);
  color: var(--accent-ink);
}
.summary {
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.when {
  width: 150px;
  min-width: 0;
  height: var(--h-field);
  padding: 0 4px;
  background: var(--field);
  border: 1px solid var(--line-strong);
  border-radius: var(--r-s);
}
.when:focus {
  border-color: var(--accent);
  outline: 0;
}
</style>
