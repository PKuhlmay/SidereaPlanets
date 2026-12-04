<script setup lang="ts">
import { ref, watch } from "vue";
import { runAction } from "../actions";
import { t } from "../i18n";
import { exportFormats, saveChoice, type ExportFormatInfo, type ImageSource } from "../saving";
import MenuButton from "./MenuButton.vue";

// Save Image: the format is chosen first (the Stack step offers seven, the Save step five), then the file dialog opens.
// In the step panel the button takes the full width and the list opens above it; `filled` makes it the step's action.
const props = defineProps<{ source: ImageSource; disabled: boolean; filled?: boolean }>();

const formats = ref<ExportFormatInfo[]>([]);

watch(
  () => props.source,
  async (source) => {
    try {
      formats.value = await exportFormats(source);
    } catch {
      formats.value = [];
    }
  },
  { immediate: true },
);

function choose(format: ExportFormatInfo, close: () => void) {
  saveChoice.format = format.id;
  close();
  void runAction("saveImage");
}
</script>

<template>
  <MenuButton
    v-slot="{ close }"
    :label="t('save.image.label')"
    plain
    :filled="filled"
    block
    up
    :disabled="disabled"
    :title="t('save.image.tip')"
  >
    <button v-for="format in formats" :key="format.id" type="button" class="mi" @click="choose(format, close)">
      {{ t('save.image.formatItem', { label: format.label, extension: format.extension }) }}
    </button>
  </MenuButton>
</template>

<style scoped>
.mi {
  display: flex;
  gap: var(--s-8);
  align-items: center;
  width: 100%;
  min-height: var(--h-field);
  padding: 0 var(--s-8);
  text-align: left;
  cursor: pointer;
  background: none;
  border: 0;
  border-radius: calc(var(--r) - var(--hairline));
}
.mi:hover {
  background: var(--accent-soft);
}
</style>
