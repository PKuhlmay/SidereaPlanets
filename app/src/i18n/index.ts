// The language of the interface (PLANETS-28): the messages of every language, `t()` for the texts and the choice of the language.
// English is the source; a missing entry in another language falls back to it. The messages are plain JSON (`../locales/<language>/`),
// the keys are typed from the English ones, so a key that does not exist fails the build.
//
// Placeholders are written `{name}`. A message with several forms (singular, plural) is an object with the plural categories of
// Intl.PluralRules (`one`, `other`, ...) and takes the number from the parameter `count`.

import { ref } from "vue";
import en from "../locales/en";

export const LANGUAGES = [
  { code: "en", name: "English" },
  { code: "de", name: "Deutsch" },
  { code: "fr", name: "Français" },
  { code: "it", name: "Italiano" },
  { code: "es", name: "Español" },
] as const;

export type Language = (typeof LANGUAGES)[number]["code"];
export type MessageKey = keyof typeof en;
export type Params = Record<string, string | number>;

/** One message: a text, or the forms of a plural by category. */
export type Message = string | ({ other: string } & Partial<Record<Intl.LDMLPluralRule, string>>);
export type Messages = Record<string, Message>;

const modules = import.meta.glob<Messages>("../locales/*/*.json", { eager: true, import: "default" });

/** The messages of a language, all areas in one table. */
function collect(language: Language): Messages {
  const all: Messages = {};
  for (const [path, messages] of Object.entries(modules)) {
    if (path.startsWith(`../locales/${language}/`)) Object.assign(all, messages);
  }
  return all;
}

const catalogs: Record<Language, Messages> = {
  en: en as Messages,
  de: collect("de"),
  fr: collect("fr"),
  it: collect("it"),
  es: collect("es"),
};

/** The messages of a language as the app reads them (for the checks of the files). */
export const messagesOf = (language: Language): Messages => catalogs[language];

export const isLanguage = (value: unknown): value is Language => LANGUAGES.some((l) => l.code === value);

/** The first language of a list of preferences (`navigator.languages`: "de-DE", "fr", ...) that the app has; English when none is. */
export function pickLanguage(preferred: readonly string[]): Language {
  for (const tag of preferred) {
    const primary = tag.toLowerCase().split(/[-_]/)[0];
    const found = LANGUAGES.find((l) => l.code === primary);
    if (found) return found.code;
  }
  return "en";
}

/** Where the choice of the user is remembered. */
export const LANGUAGE_STORAGE_KEY = "sp-language";

/** The language the window shows now; every text that reads it through `t()` follows when it changes. */
export const language = ref<Language>("en");

/** The text of a message in the current language: English where the language has no entry, the key itself where nothing has. */
export function t(key: MessageKey, params: Params = {}): string {
  const message = catalogs[language.value][key] ?? catalogs.en[key];
  if (message === undefined) return key;
  const text = typeof message === "string" ? message : (message[new Intl.PluralRules(language.value).select(Number(params.count))] ?? message.other);
  return text.replace(/\{(\w+)\}/g, (whole, name: string) => (name in params ? String(params[name]) : whole));
}

function show(next: Language): void {
  language.value = next;
  if (typeof document !== "undefined") document.documentElement.lang = next;
}

/** Takes a language without remembering it: a window follows the choice that was made in another one. */
export const applyLanguage = show;

/** The choice of the user: shown at once and remembered where the webview allows it. */
export function setLanguage(next: Language): void {
  show(next);
  try {
    localStorage.setItem(LANGUAGE_STORAGE_KEY, next);
  } catch {
    // Storage can be blocked; the window then follows the system language next time.
  }
}

/** The remembered choice, else the language of the system, else English. Called once by every window at its start. */
export function initLanguage(): Language {
  let saved: string | null = null;
  try {
    saved = localStorage.getItem(LANGUAGE_STORAGE_KEY);
  } catch {
    // see above
  }
  const system = typeof navigator === "undefined" ? [] : (navigator.languages ?? [navigator.language]);
  const next = isLanguage(saved) ? saved : pickLanguage(system);
  show(next);
  return next;
}
