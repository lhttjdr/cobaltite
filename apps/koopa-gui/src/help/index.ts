import type { Language } from "../i18n";
import en from "./en.md?raw";
import ja from "./ja.md?raw";
import zh from "./zh.md?raw";

const TEXTS: Record<Language, string> = { en, zh, ja };

export const help = (language: Language): string => TEXTS[language];
