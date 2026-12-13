// The page shown while no project is open.
import { h } from "./dom";
import { LANGUAGES, t, type Language } from "./i18n";
import { prefs, type Theme } from "./prefs";

export interface StartHost {
  pickFolder(): void;
  openFolder(root: string): void;
  forget(root: string): void;
  setLanguage(language: Language | null): void;
  setTheme(theme: Theme): void;
}

export function startPage(host: StartHost): HTMLElement {
  const s = t.start;
  const choice = <T extends string>(title: string, options: [T | "", string][], current: T | null, set: (v: T | null) => void) => {
    const input = h("select", {}, options.map(([v, text]) => h("option", { value: v, selected: v === (current ?? "") }, text)));
    input.addEventListener("change", () => set((input.value || null) as T | null));
    return h("label", {}, h("span", {}, title), input);
  };
  const languages = Object.entries(LANGUAGES).map(([id, m]) => [id as Language, m.languageName] as [Language, string]);
  return h("div", { class: "start" },
    h("section", { class: "open" },
      h("h1", {}, "Cobaltite"),
      h("p", {}, s.intro),
      h("button", { class: "primary big", onclick: () => host.pickFolder() }, t.openFolder),
      h("p", { class: "hint" }, s.orDrop),
      h("div", { class: "preferences" },
        choice<Language>(s.language, [["", s.system], ...languages], prefs.language, (v) => host.setLanguage(v)),
        choice<Theme>(s.theme, [["system", s.system], ["light", s.light], ["dark", s.dark]], prefs.theme, (v) => host.setTheme(v ?? "system")))),
    h("section", { class: "recent" },
      h("h2", {}, s.recent),
      prefs.recent.length
        ? h("ul", {}, prefs.recent.map((r) => h("li", {},
            h("button", { class: "project", onclick: () => host.openFolder(r.root) },
              h("strong", {}, r.name), h("span", { class: "mono dim" }, r.root)),
            h("button", { class: "forget dim", title: s.forget, "aria-label": `${s.forget}: ${r.name}`, onclick: () => host.forget(r.root) }, "×"))))
        : h("p", { class: "hint" }, s.noRecent)));
}
