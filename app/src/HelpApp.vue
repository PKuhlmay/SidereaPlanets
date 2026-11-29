<script setup lang="ts">
import { onMounted } from "vue";
import DocsView from "./docs/DocsView.vue";
import { t } from "./i18n";
import { keepWindowTitle } from "./i18n/native";
import { closeHelp } from "./helpWindow";

onMounted(() => {
  keepWindowTitle(() => t("docs.windowTitle"));
});
</script>

<template>
  <DocsView class="help" @close="closeHelp" />
</template>

<style scoped>
.help {
  height: 100vh;
}
</style>
