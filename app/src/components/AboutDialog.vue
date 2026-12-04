<script setup lang="ts">
import { nextTick, onBeforeUnmount, ref, watch } from "vue";
import { openUrl } from "@tauri-apps/plugin-opener";
import { LICENSE_ID, NOTICE_URL, SOURCE_URL, themedNotice, TRANSLATIONS_URL } from "../logic/about";
import { appBuildLabel } from "../logic/buildInfo";
import { language, t } from "../i18n";
import { isMachineTranslated } from "../i18n/translation";
import { about, theme } from "../state";

// About: version, license and the way to the source code (PLANETS-7), and the licenses of the components the app contains. The
// notice is app/public/third-party-licenses.html, written by `pnpm gen:licenses`; it is shown in a frame without scripts.
const build = appBuildLabel();
const view = ref<"about" | "licenses">("about");
// null: loading; "": there is no generated notice in this build.
const notice = ref<string | null>(null);
const dialog = ref<HTMLElement | null>(null);

function close() {
  about.open = false;
}

async function showLicenses() {
  view.value = "licenses";
  notice.value = null;
  try {
    const response = await fetch(NOTICE_URL);
    notice.value = (response.ok ? themedNotice(await response.text(), theme.current) : null) ?? "";
  } catch {
    notice.value = "";
  }
}

async function openLink(url: string) {
  try {
    await openUrl(url);
  } catch {
    // Not running inside Tauri (browser preview of a dev build): a new tab does the same job.
    window.open(url, "_blank", "noopener");
  }
}
const openSource = () => openLink(SOURCE_URL);
const openTranslations = () => openLink(TRANSLATIONS_URL);

function onKey(event: KeyboardEvent) {
  if (event.key !== "Escape") return;
  event.stopPropagation();
  if (view.value === "licenses") view.value = "about";
  else close();
}

// Opening starts at the About page and puts the focus into the dialog; the keys are read only while it is open.
watch(
  () => about.open,
  async (open) => {
    if (open) {
      view.value = "about";
      window.addEventListener("keydown", onKey, true);
      await nextTick();
      dialog.value?.focus();
    } else {
      window.removeEventListener("keydown", onKey, true);
    }
  },
);
onBeforeUnmount(() => window.removeEventListener("keydown", onKey, true));
</script>

<template>
  <div v-if="about.open" class="scrim" @pointerdown.self="close">
    <section ref="dialog" class="about" :class="{ wide: view === 'licenses' }" role="dialog" aria-modal="true" aria-labelledby="about-title" tabindex="-1">
      <template v-if="view === 'about'">
        <h2 id="about-title">{{ t('common.siderea') }}</h2>
        <p class="build">{{ build }}</p>
        <p>{{ t('about.tagline') }}</p>
        <dl>
          <dt>{{ t('about.license') }}</dt>
          <dd>{{ LICENSE_ID }}</dd>
          <dt>{{ t('about.sourceCode') }}</dt>
          <dd>
            <a :href="SOURCE_URL" :title="t('about.sourceCodeTip')" @click.prevent="openSource">{{ SOURCE_URL }}</a>
          </dd>
        </dl>
        <p class="free">{{ t('about.free') }}</p>
        <p v-if="isMachineTranslated(language)" class="free">
          {{ t('about.machineTranslation') }}
          <a :href="TRANSLATIONS_URL" @click.prevent="openTranslations">{{ t('about.machineTranslationLink') }}</a>
        </p>
        <div class="acts">
          <button type="button" class="btn" :title="t('about.thirdPartyTip')" @click="showLicenses">
            {{ t('about.thirdParty') }}
          </button>
          <button type="button" class="btn next" @click="close">{{ t('common.close') }}</button>
        </div>
      </template>
      <template v-else>
        <h2 id="about-title" class="sr">{{ t('about.thirdParty') }}</h2>
        <p v-if="notice === null" class="state">{{ t('about.loading') }}</p>
        <p v-else-if="notice === ''" class="state">{{ t('about.noNotice') }}</p>
        <iframe v-else class="notice" :title="t('about.thirdParty')" sandbox="" :srcdoc="notice" />
        <div class="acts">
          <button type="button" class="btn" @click="view = 'about'">{{ t('about.back') }}</button>
          <button type="button" class="btn next" @click="close">{{ t('common.close') }}</button>
        </div>
      </template>
    </section>
  </div>
</template>

<style scoped>
.scrim {
  position: fixed;
  inset: 0;
  z-index: 100;
  display: grid;
  place-items: center;
  background: var(--scrim);
}
.about {
  display: flex;
  flex-direction: column;
  gap: var(--s-8);
  width: min(var(--w-dialog), calc(100vw - 2 * var(--s-24)));
  max-height: calc(100vh - 2 * var(--s-24));
  padding: var(--s-24) var(--s-24) var(--s-16);
  background: var(--panel);
  border: var(--hairline) solid var(--line-strong);
  border-radius: var(--r-l);
  box-shadow: var(--shadow);
  outline: none;
}
.about.wide {
  width: min(var(--measure), calc(100vw - 2 * var(--s-24)));
  height: calc(100vh - 2 * var(--s-24));
}
.sr {
  position: absolute;
  width: 1px;
  height: 1px;
  overflow: hidden;
  clip-path: inset(50%);
}
h2 {
  margin: 0;
  font-size: var(--fs-l);
  font-weight: var(--fw-strong);
}
p {
  margin: 0;
}
.build,
.free,
.state {
  color: var(--muted);
}
dl {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: var(--s-4) var(--s-12);
  margin: var(--s-4) 0;
}
dt {
  color: var(--muted);
}
dd {
  margin: 0;
  overflow-wrap: anywhere;
}
a {
  color: var(--accent-ink);
}
.notice {
  flex: 1;
  min-height: 0;
  width: 100%;
  border: var(--hairline) solid var(--line);
  border-radius: var(--r);
  background: var(--panel);
}
.acts {
  display: flex;
  gap: var(--s-8);
  justify-content: flex-end;
  margin-top: var(--s-6);
}
</style>
