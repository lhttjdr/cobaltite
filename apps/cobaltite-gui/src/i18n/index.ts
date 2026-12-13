// The languages of the application. `t` has the texts of the current one.
//
// To add a language: copy en.ts, translate it, and list it here and in
// help/index.ts.
import { en, type Messages } from "./en";
import { ja } from "./ja";
import { zh } from "./zh";

export const LANGUAGES = { en, zh, ja } satisfies Record<string, Messages>;
export type Language = keyof typeof LANGUAGES;

const TAGS: Record<Language, string> = { en: "en", zh: "zh-Hans", ja: "ja" };

export let t: Messages = en;
export let language: Language = "en";

/** The language to use if none was chosen: the first of the system's which we have. */
function systemLanguage(): Language {
  for (const tag of navigator.languages) {
    const code = tag.toLowerCase().split("-")[0];
    if (code in LANGUAGES) return code as Language;
  }
  return "en";
}

/** Call this before making any part of the window: texts are read when it is made. */
export function setLanguage(chosen: Language | null): void {
  language = chosen && chosen in LANGUAGES ? chosen : systemLanguage();
  t = LANGUAGES[language];
  // Chinese and Japanese share characters, but write them differently: the
  // browser picks the font by this.
  document.documentElement.lang = TAGS[language];
}

/** A message of the backend in the current language, if there is a translation. */
export function backendText(text: string): string {
  for (const [pattern, make] of t.backend) {
    const m = pattern.exec(text);
    if (!m) continue;
    const groups = m.slice(1);
    // A message can have another one in it.
    const inner = groups.map((g) => (g !== undefined && g !== text && / /.test(g) ? backendText(g) : g));
    return make(...inner);
  }
  return text;
}

/** What the backend calls a kind of name, in the current language. */
export const kindText = (kind: string): string => t.kinds[kind] ?? kind;
