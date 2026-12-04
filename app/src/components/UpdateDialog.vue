<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from "vue";
import { t } from "../i18n";
import { installBlock, RELEASES_URL } from "../logic/updates";
import { about, status } from "../state";
import { updates } from "../updater";

// The dialog of a new version (PLANETS-13): what is new, then Install and Restart, Later or Skip This Version. The release notes
// are shown as plain text; they come from the release page and are never interpreted as HTML.
const state = updates.state;
const update = computed(() => state.update);
// The About dialog has the window first: a version found while it is open is shown after it closes.
const visible = computed(() => update.value !== null && !about.open);
const block = computed(() => (update.value ? installBlock(status.busy !== null, update.value.canInstall) : null));
const working = computed(() => state.installing);
const progressText = computed(() => {
  if (state.waiting) return t("update.waiting");
  if (state.progress === null) return t("update.downloading");
  return state.progress >= 1 ? t("update.installing") : t("update.downloadingPercent", { percent: Math.round(state.progress * 100) });
});

const root = ref<HTMLElement | null>(null);
const current = __APP_VERSION__;

// While the dialog is open, Escape means Later and Tab stays inside it. The listener is on the window and runs first, so the
// shortcuts behind the dialog do not see these keys.
function onKey(event: KeyboardEvent) {
  if (event.key === "Escape") {
    event.stopPropagation();
    updates.later();
    return;
  }
  if (event.key !== "Tab" || !root.value) return;
  const buttons = [...root.value.querySelectorAll<HTMLButtonElement>("button:not(:disabled)")];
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

// The focus goes to the first button that works when the dialog opens: Install and Restart, else Later.
watch(visible, async (shown) => {
  if (!shown) {
    window.removeEventListener("keydown", onKey, true);
    return;
  }
  window.addEventListener("keydown", onKey, true);
  await nextTick();
  const buttons = [...(root.value?.querySelectorAll<HTMLButtonElement>("button:not(:disabled)") ?? [])];
  (buttons.find((button) => button.classList.contains("next")) ?? buttons[0])?.focus();
});
onBeforeUnmount(() => window.removeEventListener("keydown", onKey, true));
</script>

<template>
  <div v-if="update && visible" class="backdrop">
    <section ref="root" class="dialog" role="dialog" aria-modal="true" aria-labelledby="update-title">
      <h2 id="update-title">{{ t('update.available', { version: update.version }) }}</h2>
      <p class="sub">{{ t('update.current', { version: current }) }}</p>

      <div class="cap">{{ t('update.whatsNew') }}</div>
      <div class="notes" tabindex="0" :aria-label="t('update.notesLabel')">
        <template v-if="update.notes">{{ update.notes }}</template>
        <span v-else class="none">{{ t('update.noNotes') }}</span>
      </div>

      <p v-if="!update.canInstall" class="hint">
        {{ t('update.cannotInstall', { url: RELEASES_URL }) }}
      </p>
      <p v-if="state.error" class="hint failed">{{ state.error }}</p>

      <div v-if="working" class="prog" role="status">
        <span>{{ progressText }}</span>
        <div v-if="!state.waiting" class="bar"><i :style="{ width: `${(state.progress ?? 0) * 100}%` }" /></div>
      </div>

      <div class="actions">
        <button type="button" class="btn ghost skip" :disabled="working" :title="t('update.skipTip')" @click="updates.skip()">
          {{ t('update.skip') }}
        </button>
        <button type="button" class="btn" :disabled="working" :title="t('update.laterTip')" @click="updates.later()">{{ t('update.later') }}</button>
        <button
          type="button"
          class="btn next"
          :disabled="working || block !== null"
          :title="block ?? t('update.installTip')"
          @click="updates.install()"
        >
          {{ t('update.install') }}
        </button>
      </div>
    </section>
  </div>
</template>

<style scoped>
.backdrop {
  position: fixed;
  inset: 0;
  z-index: 100;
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
  max-height: 100%;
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
.sub {
  margin: 0;
  color: var(--muted);
}
.cap {
  margin-top: var(--s-4);
  font-size: var(--fs-s);
  color: var(--muted);
}
.notes {
  min-height: 48px;
  max-height: 220px;
  padding: var(--s-8) var(--s-8);
  overflow-y: auto;
  line-height: var(--lh-text);
  white-space: pre-wrap;
  overflow-wrap: anywhere;
  background: var(--field);
  border: var(--hairline) solid var(--line);
  border-radius: var(--r);
}
.none {
  color: var(--muted);
}
.hint {
  margin: 0;
  padding: var(--s-8) var(--s-8) var(--s-8) var(--s-12);
  font-size: var(--fs-s);
  line-height: var(--lh);
  overflow-wrap: anywhere;
  background: linear-gradient(to right, var(--accent) var(--s-2), var(--accent-soft) var(--s-2));
  border-radius: var(--r);
}
/* the failed installation: the text says what failed, stripe and text carry the danger colour */
.hint.failed {
  color: var(--danger);
  background: linear-gradient(to right, var(--danger) var(--s-2), transparent var(--s-2));
}
.prog {
  display: flex;
  flex-direction: column;
  gap: var(--s-4);
  font-size: var(--fs-s);
  color: var(--muted);
}
.bar {
  height: var(--s-6);
  overflow: hidden;
  background: var(--raised);
  border-radius: var(--r);
}
.bar i {
  display: block;
  height: 100%;
  background: var(--accent);
  border-radius: var(--r);
}
/* The three actions fit one line in English; where a language needs more room the line wraps instead of pushing a button out of the dialog. */
.actions {
  display: flex;
  flex-wrap: wrap;
  gap: var(--s-8);
  justify-content: flex-end;
  margin-top: var(--s-16);
}
/* a locked Install and Restart must not keep the amber fill */
.btn.next:disabled {
  color: var(--off);
  background: transparent;
  border-color: var(--line);
}
.skip {
  margin-right: auto;
}
</style>
