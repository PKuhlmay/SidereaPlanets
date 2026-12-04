<script setup lang="ts">
import { computed } from "vue";
import { cpu } from "../compute";
import { t } from "../i18n";
import { appBuildLabel } from "../logic/buildInfo";
import { byteText, cpuReading, isHigh } from "../logic/processUsage";
import { showsFailure } from "../logic/text";
import { formatDuration } from "../logic/workflow";
import { resourceSettings, usage } from "../resource";
import { status } from "../state";

// Five fields: progress, current action, result, position under the pointer (Wavelets and Save steps), time. In front of them,
// while it is switched on in Settings, the CPU load and the memory of the app.
const cores = computed(() => cpu.max);
const cpuText = computed(() => cpuReading(usage.cpuPercent, cores.value) ?? "–");
const ramText = computed(() => (usage.memoryBytes === null ? "–" : byteText(usage.memoryBytes)));
const high = computed(() => isHigh(usage.cpuPercent, cores.value));
// Version, commit and build time, as in Siderea.
const build = appBuildLabel();
</script>

<template>
  <footer class="statusbar" :class="{ usage: resourceSettings.shown }" :aria-label="t('statusbar.label')">
    <div v-if="resourceSettings.shown" class="usage-field">
      <!-- The number of cores in brackets says what 100 % stands for. -->
      <span :title="t('statusbar.cpu.tip', { cores })"
        >{{ t("statusbar.cpu.label", { cores }) }} <b :class="{ high }">{{ cpuText }}</b></span
      >
      <span class="ram" :title="t('statusbar.ram.tip')">{{ t("statusbar.ram.label") }} <b>{{ ramText }}</b></span>
    </div>
    <div class="prog">
      <div
        class="bar"
        role="progressbar"
        :aria-label="t('statusbar.progress.label')"
        aria-valuemin="0"
        aria-valuemax="100"
        :aria-valuenow="Math.round(status.progress * 100)"
      >
        <i :style="{ width: `${status.progress * 100}%` }" />
      </div>
      <span>{{ t("statusbar.progress.value", { value: Math.round(status.progress * 100) }) }}</span>
    </div>
    <div class="msg action" :title="status.action">{{ status.action }}</div>
    <div class="msg result" :class="{ failed: showsFailure(status.result, status.failure) }" role="status" :title="status.result">
      {{ status.result }}
    </div>
    <div v-if="status.position" class="pos">{{ status.position }}</div>
    <div class="time">{{ t("statusbar.time", { used: formatDuration(status.timeUsed), left: formatDuration(status.timeLeft) }) }}</div>
    <div class="build" :title="t('statusbar.build.tip')">{{ build }}</div>
  </footer>
</template>

<style scoped>
/* A row of fields. The result is the message to read, so it keeps the width of its text; when the window is narrow the less important
   fields give way first, each cut with an ellipsis: the action, then the version, then the time. The progress and the readout keep theirs. */
.statusbar {
  display: flex;
  align-items: center;
  height: var(--status);
  font: var(--fs-s) var(--font-mono);
  color: var(--muted);
  background: var(--chrome);
  border-top: var(--hairline) solid var(--line);
}
.statusbar.usage {
  container-type: inline-size;
}
.statusbar > .usage-field {
  display: flex;
  flex: none;
  gap: var(--s-12);
}
.usage-field b {
  display: inline-block;
  min-width: 50px;
  font-weight: var(--fw);
  color: var(--text);
  text-align: right;
  white-space: pre;
}
/* a high load is marked twice: in the accent colour and bold */
.usage-field b.high {
  font-weight: var(--fw-strong);
  color: var(--accent-ink);
}
/* when the bar gets narrow the memory goes first; nothing wraps */
@container (max-width: 1000px) {
  .ram {
    display: none;
  }
}
.statusbar > * {
  flex: 0 1 auto;
  min-width: 0;
  padding: 0 var(--s-8);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.statusbar > * + * {
  border-left: var(--hairline) solid var(--line);
}
.msg {
  color: var(--text);
}
/* the action shrinks first and takes free room; the result keeps its text */
.action {
  flex: 1 4 auto;
}
/* in full up to 60 % of the bar; a longer error is cut */
.result {
  flex: 1 0 auto;
  max-width: 60%;
}
/* a failure names itself in words ("… failed: …"); the colour only adds to that */
.result.failed {
  color: var(--danger);
}
.pos {
  flex: none;
}
.time {
  flex: 0 2 auto;
}
.build {
  flex: 0 3 auto;
}
/* narrower than it used to be: the mono font of the bar needs the room for the texts next to it */
.prog {
  flex: none;
  width: 176px;
  box-sizing: border-box;
  display: flex;
  gap: var(--s-8);
  align-items: center;
}
.bar {
  flex: 1;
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
.prog span {
  min-width: 34px;
  white-space: nowrap;
  color: var(--text);
  text-align: right;
}
</style>
