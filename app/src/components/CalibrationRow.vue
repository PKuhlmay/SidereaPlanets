<script setup lang="ts">
import { computed } from "vue";
import { canLoadCalibration, chooseCalibration, removeCalibration } from "../calibration";
import { t } from "../i18n";
import { calibrationLabel, fileText, type CalibrationKind } from "../logic/calibration";
import { session } from "../state";

// One row of the Calibration group (Open step) or of the Reference Image group (Alignpoints step): what is loaded, and the
// buttons to load a file and to take it out again. The loading itself is in calibration.ts.
const props = defineProps<{ kind: CalibrationKind; help: string }>();

const label = computed(() => calibrationLabel(props.kind));
const file = computed(() => session.calibration[props.kind]);
// Pressable with a recording open and nothing running.
const can = computed(() => canLoadCalibration());
</script>

<template>
  <div class="cal">
    <div class="head" :title="help">
      <span class="name">{{ label }}</span>
      <span class="file" :class="{ none: !file }" :title="file ? file.name : undefined">{{ fileText(file) }}</span>
    </div>
    <div class="buttons">
      <button type="button" class="btn small" :disabled="!can" :aria-label="t(`calibration.loadAria.${kind}`)" :title="help" @click="chooseCalibration(kind)">
        {{ file ? t("common.replace") : t("common.load") }}
      </button>
      <button type="button" class="btn small" :disabled="!can || !file" :aria-label="t(`calibration.removeAria.${kind}`)" @click="removeCalibration(kind)">
        {{ t("common.remove") }}
      </button>
    </div>
  </div>
</template>

<style scoped>
.cal {
  display: flex;
  flex-direction: column;
  gap: var(--s-4);
  padding: var(--s-6) 0;
}
.head {
  display: flex;
  flex-direction: column;
  gap: var(--s-2);
  min-width: 0;
}
.name {
  font-weight: var(--fw-strong);
}
.file {
  overflow: hidden;
  font-size: var(--fs-s);
  font-family: var(--font-mono);
  text-overflow: ellipsis;
  white-space: nowrap;
}
.none {
  color: var(--muted);
}
.buttons {
  display: flex;
  gap: var(--s-6);
}
</style>
