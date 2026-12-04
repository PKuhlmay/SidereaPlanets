<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from "vue";
import { t } from "../i18n";
import { OWNS_ESCAPE } from "../logic/menu";

// The context menu of an entry in the list of Recent Recordings: one item, Remove from list, at the pointer. It closes on
// Escape (which leaves the menu around it open), on a click elsewhere and when the window loses focus; the item takes the focus, so the keyboard reaches it too.
const props = defineProps<{ x: number; y: number }>();
const emit = defineEmits<{ remove: []; close: [] }>();

const root = ref<HTMLElement | null>(null);
const item = ref<HTMLElement | null>(null);

/** The menu is about 170 px wide and 36 px high; it stays inside the window. */
const left = Math.max(0, Math.min(props.x, window.innerWidth - 200));
const top = Math.max(0, Math.min(props.y, window.innerHeight - 48));

const close = () => emit("close");
function onPointer(event: PointerEvent) {
  if (root.value && !root.value.contains(event.target as Node)) close();
}

onMounted(() => {
  document.addEventListener("pointerdown", onPointer, true);
  window.addEventListener("blur", close);
  item.value?.focus();
});
onBeforeUnmount(() => {
  document.removeEventListener("pointerdown", onPointer, true);
  window.removeEventListener("blur", close);
});
</script>

<template>
  <div
    ref="root"
    class="ctx"
    role="menu"
    :[OWNS_ESCAPE]="''"
    :style="{ left: `${left}px`, top: `${top}px` }"
    @keydown.esc.stop="close"
  >
    <button ref="item" type="button" class="ci" role="menuitem" @click="emit('remove')">{{ t("open.recent.remove.menu") }}</button>
  </div>
</template>

<style scoped>
.ctx {
  position: fixed;
  z-index: 40;
  min-width: 160px;
  padding: var(--s-4);
  background: var(--raised);
  border: var(--hairline) solid var(--line-strong);
  border-radius: var(--r-l);
  box-shadow: var(--shadow);
}
.ci {
  display: flex;
  align-items: center;
  width: 100%;
  min-height: var(--h-field);
  padding: 0 var(--s-8);
  text-align: left;
  background: none;
  border: 0;
  border-radius: var(--r);
  cursor: pointer;
}
.ci:hover,
.ci:focus-visible {
  background: var(--accent-soft);
}
</style>
