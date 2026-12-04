<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, onMounted, ref, watch } from "vue";
import { LANGUAGES, language, messagesOf, t } from "../i18n";
import { groupPages, pagesFor, renderBody, searchPages } from "./docs";

const emit = defineEmits<{ close: [] }>();

// Every Markdown file in ./pages/<language> is one page; the file name is its slug. The pages are shown in the language of the interface,
// the English page where a language has none.
const files = import.meta.glob("./pages/*/*.md", { query: "?raw", import: "default", eager: true }) as Record<string, string>;
const pages = computed(() => pagesFor(files, language.value));
const groups = computed(() => groupPages(pages.value));
const ordered = computed(() => groups.value.flatMap((g) => g.pages));
// A table row that says "not available yet" is greyed out, in whatever language the page is.
const notAvailable = LANGUAGES.map((l) => String(messagesOf(l.code)["common.notAvailableYet"]));

const query = ref("");
const results = computed(() => searchPages(ordered.value, query.value));
const searching = computed(() => query.value.trim() !== "");

const slug = ref(ordered.value[0]?.slug ?? "");
const index = computed(() => ordered.value.findIndex((p) => p.slug === slug.value));
const page = computed(() => ordered.value[index.value]);
const previous = computed(() => ordered.value[index.value - 1]);
const next = computed(() => ordered.value[index.value + 1]);
const html = computed(() => (page.value ? renderBody(page.value.body, notAvailable) : ""));
const breadcrumb = computed(() => page.value?.group ?? "");

const content = ref<HTMLElement | null>(null);

function open(target: string) {
  slug.value = target;
  query.value = "";
}

// New page: back to the top of the text.
watch(slug, async () => {
  await nextTick();
  content.value?.scrollTo({ top: 0 });
});

function onContentClick(event: MouseEvent) {
  const link = (event.target as HTMLElement).closest<HTMLAnchorElement>("a[data-page]");
  if (!link) return;
  event.preventDefault();
  open(link.dataset.page ?? "");
}

function onKey(event: KeyboardEvent) {
  if (event.key === "Escape") emit("close");
}

onMounted(() => window.addEventListener("keydown", onKey));
onBeforeUnmount(() => window.removeEventListener("keydown", onKey));
</script>

<template>
  <div class="docs">
    <nav class="list" :aria-label="t('docs.pages')">
      <input v-model="query" class="search" type="search" :placeholder="t('docs.search')" :aria-label="t('docs.search')" />
      <template v-if="searching">
        <p v-if="results.length === 0" class="none">{{ t('docs.noMatch') }}</p>
        <button
          v-for="p in results"
          :key="p.slug"
          type="button"
          class="entry"
          :aria-current="p.slug === slug ? 'page' : undefined"
          @click="open(p.slug)"
        >
          {{ p.title }}
        </button>
      </template>
      <template v-else>
        <div v-for="g in groups" :key="g.name" class="group">
          <h2>{{ g.name }}</h2>
          <button
            v-for="p in g.pages"
            :key="p.slug"
            type="button"
            class="entry"
            :aria-current="p.slug === slug ? 'page' : undefined"
            @click="open(p.slug)"
          >
            {{ p.title }}
          </button>
        </div>
      </template>
    </nav>

    <div ref="content" class="content">
      <article v-if="page" class="page">
        <p class="crumb">{{ breadcrumb }}</p>
        <div class="text" @click="onContentClick" v-html="html" />
        <footer class="pager">
          <button v-if="previous" type="button" @click="open(previous.slug)">‹ {{ previous.title }}</button>
          <span v-else />
          <button v-if="next" type="button" @click="open(next.slug)">{{ next.title }} ›</button>
        </footer>
      </article>
    </div>
  </div>
</template>

<style scoped>
.docs {
  display: grid;
  grid-template-columns: var(--side) minmax(0, 1fr);
  min-height: 0;
  height: 100%;
  background: var(--bg);
  color: var(--text);
  font-family: var(--font);
  font-size: var(--fs);
}

/* page list */
.list {
  display: flex;
  flex-direction: column;
  gap: var(--s-2);
  padding: var(--s-12);
  overflow-y: auto;
  background: var(--panel);
  border-right: var(--hairline) solid var(--line);
}
.search {
  height: var(--h-field);
  padding: 0 var(--s-8);
  margin-bottom: var(--s-12);
  font: inherit;
  color: var(--text);
  background: var(--field);
  border: var(--hairline) solid var(--line-strong);
  border-radius: var(--r);
}
.search:focus {
  outline: none;
  border-color: var(--accent);
}
.search::placeholder {
  color: var(--muted);
}
.group {
  display: flex;
  flex-direction: column;
  gap: var(--s-2);
  margin-bottom: var(--s-8);
}
.group h2 {
  margin: 0;
  padding: var(--s-4) var(--s-8);
  font-size: var(--fs-s);
  font-weight: var(--fw);
  color: var(--muted);
}
.entry {
  height: var(--h-row);
  padding: 0 var(--s-8);
  font: inherit;
  text-align: left;
  color: var(--text);
  background: none;
  border: 0;
  border-radius: var(--r);
  cursor: pointer;
}
.entry:hover {
  background: var(--raised);
}
.entry[aria-current="page"] {
  font-weight: var(--fw-strong);
  color: var(--accent-ink);
  background: var(--accent-soft);
}
.none {
  margin: var(--s-4) var(--s-8);
  color: var(--muted);
}

/* text */
.content {
  overflow-y: auto;
}
/* 720 px of text in a wide window; the column and its side margin shrink with a narrow one */
.page {
  box-sizing: border-box;
  width: 100%;
  max-width: var(--measure);
  margin: 0 auto;
  padding: var(--s-32) clamp(var(--s-16), 5vw, calc(2 * var(--s-24))) calc(2 * var(--s-24));
}
.crumb {
  margin: 0 0 var(--s-16);
  font-size: var(--fs-s);
  color: var(--muted);
}
.text :deep(h1) {
  margin: 0 0 var(--s-16);
  font-size: var(--fs-xl);
  font-weight: var(--fw-strong);
  line-height: var(--lh);
}
.text :deep(h1 + p) {
  color: var(--muted);
}
.text :deep(h2) {
  margin: var(--s-24) 0 var(--s-16);
  font-size: var(--fs-l);
  font-weight: var(--fw-strong);
  line-height: var(--lh);
}
/* reading text: larger than the interface, with more room between the lines */
.text :deep(p),
.text :deep(li),
.text :deep(td) {
  font-size: var(--fs-text);
  line-height: var(--lh-text);
}
.text :deep(p) {
  margin: 0 0 var(--s-16);
}
.text :deep(ol),
.text :deep(ul) {
  margin: 0 0 var(--s-16);
  padding-left: var(--s-24);
}
.text :deep(li) {
  margin-bottom: var(--s-8);
}
.text :deep(a) {
  color: var(--accent-ink);
}
.text :deep(table) {
  width: 100%;
  margin: 0 0 var(--s-16);
  border-collapse: separate;
  border-spacing: 0;
  overflow: hidden;
  background: var(--panel);
  border: var(--hairline) solid var(--line);
  border-radius: var(--r-l);
}
.text :deep(th) {
  height: var(--h-row);
  padding: 0 var(--s-12);
  font-size: var(--fs-s);
  font-weight: var(--fw-strong);
  text-align: left;
  color: var(--muted);
  background: var(--raised);
}
.text :deep(td) {
  min-height: 38px;
  padding: var(--s-8) var(--s-12);
  line-height: var(--lh-text);
  border-top: var(--hairline) solid var(--line);
}
.text :deep(td:first-child) {
  font-weight: var(--fw-strong);
}
.text :deep(tr.off td) {
  color: var(--off);
}
.text :deep(blockquote) {
  margin: 0 0 var(--s-16);
  padding: var(--s-12) var(--s-16);
  background: var(--accent-soft);
  border-left: var(--s-2) solid var(--accent);
  border-radius: var(--r);
}
.text :deep(blockquote p) {
  margin: 0;
}
.text :deep(code) {
  font-family: var(--font-mono);
  font-size: var(--fs);
}

.pager {
  display: flex;
  justify-content: space-between;
  padding-top: var(--s-16);
}
.pager button {
  padding: 0;
  font: inherit;
  color: var(--accent-ink);
  background: none;
  border: 0;
  cursor: pointer;
}
.pager button:hover {
  text-decoration: underline;
}
</style>
