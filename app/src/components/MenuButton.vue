<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from "vue";
import { openerClass, ownsEscape } from "../logic/menu";

// A button that opens a menu, with an arrow: borderless in the toolbar, the list opens below it. Escape and a click outside close it.
// With `plain` the opener is a standard button instead of a borderless one (a button that offers a choice),
// with `filled` the filled action of a step panel. `block` takes the full width, `up` opens the list above the button
// (foot of the step panel), `end` aligns it to the right edge of the button (Show at the right of the image area).
const props = defineProps<{
  label: string;
  wide?: boolean;
  plain?: boolean;
  filled?: boolean;
  block?: boolean;
  up?: boolean;
  end?: boolean;
  disabled?: boolean;
  /** Tooltip of the opener. */
  title?: string;
}>();

const open = ref(false);
const root = ref<HTMLElement | null>(null);

const close = () => (open.value = false);
// The menu can also be opened from outside (Cmd+, opens Settings).
defineExpose({ show: () => (open.value = true) });

function onDocumentPointer(event: PointerEvent) {
  if (open.value && root.value && !root.value.contains(event.target as Node)) close();
}
function onKey(event: KeyboardEvent) {
  // A menu inside this one (the context menu of a recent entry) closes itself on Escape and leaves this one open.
  if (event.key === "Escape" && open.value && !ownsEscape(event.target instanceof Element ? event.target : null)) {
    event.stopPropagation();
    close();
  }
}

onMounted(() => {
  document.addEventListener("pointerdown", onDocumentPointer);
  window.addEventListener("keydown", onKey, true);
});
onBeforeUnmount(() => {
  document.removeEventListener("pointerdown", onDocumentPointer);
  window.removeEventListener("keydown", onKey, true);
});
</script>

<template>
  <div ref="root" class="mw" :class="{ block }">
    <button
      type="button"
      class="btn"
      :class="openerClass(props)"
      aria-haspopup="menu"
      :aria-expanded="open"
      :disabled="disabled"
      :title="title"
      @click="open = !open"
    >
      {{ label }}
    </button>
    <div v-if="open" class="menu" :class="{ wide, up, end }" role="menu">
      <slot :close="close" />
    </div>
  </div>
</template>

<style scoped>
.mw {
  position: relative;
}
.menu {
  position: absolute;
  top: calc(100% + var(--s-4));
  left: 0;
  z-index: 30;
  min-width: 270px;
  padding: var(--s-4);
  background: var(--raised);
  border: var(--hairline) solid var(--line-strong);
  border-radius: var(--r-l);
  box-shadow: var(--shadow);
}
.menu.wide {
  min-width: 310px;
}
.menu.up {
  top: auto;
  bottom: calc(100% + var(--s-4));
}
.menu.end {
  right: 0;
  left: auto;
}
.block,
.block > .btn {
  width: 100%;
}
</style>
