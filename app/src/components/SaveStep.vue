<script setup lang="ts">
import { computed, onMounted } from "vue";
import { canCrop, removeCrop, startCrop } from "../cropTool";
import { t } from "../i18n";
import { sizeText } from "../logic/crop";
import { resultSize } from "../geometryView";
import { orientationSummary, sizeLabel } from "../logic/geometry";
import { isMac } from "../logic/platform";
import { session, settings, status } from "../state";
import { siderea, refreshSidereaFolder } from "../siderea";
import { progress } from "../steps";
import StepPanel from "./StepPanel.vue";

// Step 7 Save: what Save Image writes, the group Crop that opens the crop tool and the group Size. The action with the menu of file types is
// in the foot of the panel.
// The group Size: what Save Image writes after Flip and Rotate, Crop and Resize Image.
const result = computed(() => resultSize());
const turned = computed(() => orientationSummary(settings.geometry.orientation));
// The group Siderea (macOS only): Save Image also sends the picture to the iCloud folder of Siderea. The folder is looked for when the step opens.
onMounted(() => void refreshSidereaFolder());
const sending = computed(() => siderea.send && siderea.available);
const summary = computed(() => (session.crop.applied ? t("save.crop.summaryApplied", { size: sizeText(session.crop.applied) }) : t("save.crop.summaryWhole")));
</script>

<template>
  <StepPanel id="save">
    <p class="note">{{ t('save.note.saves') }}</p>
    <p v-if="!progress.waveletsDone" class="note">{{ t('save.note.doAllFirst') }}</p>
    <div class="grp">
      <div class="gh" :title="t('save.crop.tip')">{{ t('save.crop.heading') }}</div>
      <p class="note">{{ summary }}</p>
      <div class="line">
        <button
          type="button"
          class="btn"
          :disabled="!canCrop() || session.crop.editing"
          :title="t('save.crop.buttonTip')"
          @click="startCrop"
        >
          {{ t('save.crop.button') }}
        </button>
        <button
          v-if="session.crop.applied"
          type="button"
          class="link"
          :disabled="status.busy !== null"
          :title="t('save.crop.removeTip')"
          @click="removeCrop"
        >
          {{ t('save.crop.remove') }}
        </button>
      </div>
    </div>
    <div v-if="result" class="grp">
      <div class="gh" :title="t('save.size.tip')">{{ t('save.size.heading') }}</div>
      <p class="note">{{ t('save.size.saved', { size: sizeLabel(result) }) }}</p>
      <p v-if="turned" class="note">{{ t('save.size.turned', { orientation: turned }) }}</p>
      <p class="note">{{ t('save.size.where') }}</p>
    </div>
    <div v-if="isMac" class="grp">
      <div class="gh" :title="t('save.siderea.tip')">{{ t('save.siderea.heading') }}</div>
      <label class="chk" :title="t('save.siderea.sendTip')">
        <input type="checkbox" :checked="sending" :disabled="!siderea.available" @change="siderea.send = ($event.target as HTMLInputElement).checked" />
        {{ t('save.siderea.send') }}
      </label>
      <p class="note">{{ siderea.available ? t('save.siderea.note') : t('save.siderea.missing') }}</p>
    </div>
  </StepPanel>
</template>

<style scoped>
.note {
  margin: 0 0 var(--s-4);
  font-size: var(--fs-s);
  color: var(--muted);
}
.grp {
  margin-top: var(--s-8);
  border-top: var(--hairline) solid var(--line);
}
.line {
  display: flex;
  gap: var(--s-8);
  align-items: center;
  margin-top: var(--s-4);
}
</style>
