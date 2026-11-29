<script setup lang="ts">
import { computed } from "vue";
import { runAction } from "../actions";
import { session, settings, status } from "../state";
import NumberField from "./NumberField.vue";
import StepPanel from "./StepPanel.vue";

// Step 3 Align: the two sizes; under Advanced the alignment modes (No Align is locked, Scan Frames draws the scan frame) and the
// rest of Alignment Setup with Align by center of gravity and Estimate rotation.
const align = settings.align;
// Like Draw Region, the scan frame is part of Align, so it only changes before Align.
const canScan = computed(() => (session.step === "loaded" || session.step === "points") && status.busy === null);
const scanning = computed(() => session.scanFrameDrawing || session.scanFrame !== null);
const scanHelp = computed(() =>
  scanning.value
    ? "Remove the scan frame: the whole image is searched for the movement of the frames again."
    : "Drag a rectangle on the image around the planet: only inside it the frames are searched for their movement. For a planet that wanders far, or a bright moon or star that would pull the search away.",
);
const rotationHelp =
  "Looks for a turn of the frames about the middle of the alignpoints, as it happens when the mount does not follow the sky, and follows it. It stops the alignpoints at the rim of the planet from getting lost, and each frame gets its angle (see the Frame List).";
const gravityHelp =
  "Follows the planet by the centre of its brightness, however far it jumps between frames. For a whole planet against a dark sky; leave it off for the Moon or the Sun in close-up.";
const thresholdHelp =
  "Pixels up to this brightness (0–255) do not count towards the centre: the sky and its noise. Raise it if a moon or a bright edge pulls the planet off.";
const thresholdOffHelp = "Turn on Align by center of gravity to use it.";
</script>

<template>
  <StepPanel id="align" :more="5">
    <label class="row" title="Edge length of the square around each alignpoint that is searched for in the other frames, in pixels.">
      Box size per point (px) <NumberField v-model="align.boxSize" />
    </label>
    <label class="row" title="How far an alignpoint may move from one frame to the next, in pixels.">
      Max. point shift (px) <NumberField v-model="align.maxMovement" />
    </label>

    <template #advanced>
      <div class="grp">
        <div class="gh">Alignment Setup</div>
        <div class="sub first">Alignment mode</div>
        <div class="seg">
          <button type="button" disabled title="Not available yet">No Align</button>
          <button type="button" :disabled="!canScan" :aria-pressed="scanning" :title="scanHelp" @click="runAction('scanFrames')">Scan Frames</button>
        </div>
        <span class="factor">{{ session.scanFrameDrawing ? "Drag a rectangle in the image" : "No Align: not available yet" }}</span>
        <!-- Locked: the window does not draw the alignment yet -->
        <div class="inl" title="Not available yet">
          <label class="chk"><input type="checkbox" disabled />Show alignment</label>
          <span class="factor">Not available yet</span>
        </div>
        <div class="inl" :title="gravityHelp">
          <label class="chk"><input v-model="align.centreOfGravity" type="checkbox" />Align by center of gravity</label>
        </div>
        <label class="row indent" :title="align.centreOfGravity ? thresholdHelp : thresholdOffHelp">
          Brightness threshold
          <NumberField v-model="align.brightnessThreshold" :min="0" :max="255" :disabled="!align.centreOfGravity" :class="{ dim: !align.centreOfGravity }" label="Brightness threshold" />
        </label>
        <div class="inl" :title="rotationHelp">
          <label class="chk"><input v-model="align.estimateRotation" type="checkbox" />Estimate rotation</label>
        </div>
      </div>
    </template>
  </StepPanel>
</template>

<style scoped>
.factor {
  display: block;
  margin-top: 2px;
  font-size: var(--fs-s);
  color: var(--muted);
}
.first {
  margin-top: 0;
}
.indent {
  padding-left: 20px;
}
.dim {
  opacity: 0.45;
}
.inl {
  display: flex;
  gap: 0 6px;
  align-items: center;
  min-height: 29px;
}
.inl .factor {
  margin: 0 0 0 auto;
}
</style>
