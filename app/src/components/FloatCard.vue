<script setup lang="ts">
// A floating card over the image (Framelist, Registrationgraph, Alignmentpoints, the Functions cards); the cross
// removes its check mark. Actions such as Reset go into the `actions` slot, at the left of the cross.
import { t } from "../i18n";

defineProps<{ title: string }>();
const emit = defineEmits<{ close: [] }>();
</script>

<template>
  <section class="float" :aria-label="title" @wheel.stop>
    <header>
      {{ title }}
      <span class="acts">
        <slot name="actions" />
        <button type="button" :aria-label="t('common.close')" @click="emit('close')">×</button>
      </span>
    </header>
    <slot />
  </section>
</template>

<style scoped>
.float.fixed {
  flex: none;
}
.float {
  display: flex;
  flex-direction: column;
  min-height: 0;
  cursor: default;
  background: color-mix(in srgb, var(--panel) 94%, transparent);
  border: var(--hairline) solid var(--line-strong);
  border-radius: var(--r-l);
  box-shadow: var(--shadow);
  backdrop-filter: blur(var(--blur));
  pointer-events: auto;
}
header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: var(--s-6) var(--s-6) var(--s-6) var(--s-8);
  font-weight: var(--fw-strong);
  border-bottom: var(--hairline) solid var(--line);
}
.acts {
  display: flex;
  gap: var(--s-2);
  align-items: center;
}
header button.link {
  width: auto;
  height: auto;
  padding: var(--s-2) var(--s-4);
  font-size: var(--fs);
  color: var(--accent-ink);
}
header button.link:hover {
  background: var(--accent-soft);
}
header button {
  width: var(--h-field);
  height: var(--h-field);
  font-size: var(--fs-l);
  line-height: 1;
  color: var(--muted);
  cursor: pointer;
  background: none;
  border: 0;
  border-radius: var(--r);
}
header button:hover {
  color: var(--text);
  background: var(--raised-h);
}
</style>
