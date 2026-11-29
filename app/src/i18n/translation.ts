// Which languages are translations made by machine. English is the source and German is written and read by the maintainer; French,
// Italian and Spanish were translated by machine, and the About dialog says so (docs: CONTRIBUTING.md, "Translations"). Take a language
// out of this list once a person who speaks it has read the texts.

import type { Language } from "./index";

export const MACHINE_TRANSLATED: readonly Language[] = ["fr", "it", "es"];

export const isMachineTranslated = (language: Language): boolean => MACHINE_TRANSLATED.includes(language);
