// What the application remembers: language, theme and the projects opened
// lately. The settings of a project are in its cobaltite.toml.
import { load, type Store } from "@tauri-apps/plugin-store";
import type { RunOptions } from "./api";
import type { Language } from "./i18n";

export type Theme = "system" | "light" | "dark";

export interface Recent {
  root: string;
  name: string;
  /** The user chose to go without a cobaltite.toml. */
  plain?: boolean;
}

interface Prefs {
  /** Null for that of the system. */
  language: Language | null;
  theme: Theme;
  recent: Recent[];
  /** Show the text of copybooks below the COPY statements. */
  copybooks: boolean;
  /** What programs are run with, by their files. */
  runs: Record<string, RunOptions>;
}

export const prefs: Prefs = { language: null, theme: "system", recent: [], copybooks: true, runs: {} };

let store: Store | null = null;

export async function loadPrefs(): Promise<void> {
  store = await load("preferences.json", { autoSave: false, defaults: {} });
  prefs.language = (await store.get<Language>("language")) ?? null;
  prefs.theme = (await store.get<Theme>("theme")) ?? "system";
  prefs.copybooks = (await store.get<boolean>("copybooks")) ?? true;
  prefs.runs = (await store.get<Prefs["runs"]>("runs")) ?? {};
  prefs.recent = (await store.get<Recent[]>("recent")) ?? [];
}

export async function savePrefs(): Promise<void> {
  if (!store) return;
  for (const [k, v] of Object.entries(prefs)) await store.set(k, v);
  await store.save();
}

const systemDark = window.matchMedia("(prefers-color-scheme: dark)");

export function applyTheme(): void {
  const dark = prefs.theme === "dark" || (prefs.theme === "system" && systemDark.matches);
  document.documentElement.dataset.theme = dark ? "dark" : "light";
}

systemDark.addEventListener("change", applyTheme);
