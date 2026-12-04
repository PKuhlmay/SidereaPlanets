<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from "vue";
import { answerDiscard } from "../discard";
import { discardText } from "../logic/discard";
import { t } from "../i18n";
import { discard } from "../state";

// The question before a result is thrown away (PLANETS-30): another recording, closing the window, quitting. Cancel is the default
// (it has the focus, Escape means Cancel); the button that discards names what it goes on with.
const pending = computed(() => discard.pending);
const text = computed(() => (pending.value ? discardText(pending.value.kind, pending.value.sharpened) : null));
const root = ref<HTMLElement | null>(null);

// The listener is on the window and runs first, so the shortcuts behind the dialog do not see these keys. Tab stays inside.
function onKey(event: KeyboardEvent) {
  if (event.key === "Escape") {
    event.stopPropagation();
    answerDiscard(false);
    return;
  }
  if (event.key !== "Tab" || !root.value) return;
  const buttons = [...root.value.querySelectorAll<HTMLButtonElement>("button")];
  const first = buttons[0];
  const last = buttons[buttons.length - 1];
  if (!first) return;
  const outside = !root.value.contains(document.activeElement);
  if (outside || (event.shiftKey && document.activeElement === first)) {
    event.preventDefault();
    (event.shiftKey ? last : first).focus();
  } else if (!event.shiftKey && document.activeElement === last) {
    event.preventDefault();
    first.focus();
  }
}

watch(pending, async (now) => {
  if (!now) {
    window.removeEventListener("keydown", onKey, true);
    return;
  }
  window.addEventListener("keydown", onKey, true);
  await nextTick();
  root.value?.querySelector<HTMLButtonElement>("button")?.focus();
});
onBeforeUnmount(() => window.removeEventListener("keydown", onKey, true));
</script>

<template>
  <div v-if="text" class="backdrop" @pointerdown.self="answerDiscard(false)">
    <section ref="root" class="dialog" role="alertdialog" aria-modal="true" aria-labelledby="discard-title" aria-describedby="discard-body">
      <h2 id="discard-title">{{ text.title }}</h2>
      <p id="discard-body">{{ text.body }}</p>
      <div class="actions">
        <button type="button" class="btn next" @click="answerDiscard(false)">{{ t('common.cancel') }}</button>
        <button type="button" class="btn danger" @click="answerDiscard(true)">{{ text.confirm }}</button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.backdrop {
  position: fixed;
  inset: 0;
  z-index: 110;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: var(--s-16);
  background: var(--scrim);
}
.dialog {
  display: flex;
  flex-direction: column;
  gap: var(--s-8);
  width: var(--w-dialog);
  max-width: 100%;
  padding: var(--s-24) var(--s-24) var(--s-16);
  background: var(--panel);
  border: var(--hairline) solid var(--line-strong);
  border-radius: var(--r-l);
  box-shadow: var(--shadow);
}
h2 {
  margin: 0;
  font-size: var(--fs-l);
  font-weight: var(--fw-strong);
}
p {
  margin: 0;
  color: var(--muted);
  line-height: var(--lh-text);
}
.actions {
  display: flex;
  gap: var(--s-8);
  justify-content: flex-end;
  margin-top: var(--s-16);
}
</style>
