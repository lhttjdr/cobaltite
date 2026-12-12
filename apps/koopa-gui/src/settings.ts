// Parser settings: persisted with the Tauri store plugin (settings.json in
// the app config/data dir) and edited through a modal dialog that gathers the
// Swing "Parser settings" menu and its sub-dialogs in one place.
import { open } from "@tauri-apps/plugin-dialog";
import { load, type Store } from "@tauri-apps/plugin-store";
import { api, type Dialect, type ParserSettings, type SourceFormat } from "./api";
import { clear, h } from "./dom";

const KEY = "parserSettings";
let store: Store | null = null;

async function getStore(): Promise<Store> {
  if (!store) store = await load("settings.json", { autoSave: false, defaults: {} });
  return store;
}

export async function loadSettings(): Promise<ParserSettings> {
  const defaults = await api.defaultSettings();
  try {
    const saved = await (await getStore()).get<Partial<ParserSettings>>(KEY);
    return { ...defaults, ...(saved ?? {}) };
  } catch {
    return defaults;
  }
}

export async function saveSettings(s: ParserSettings): Promise<void> {
  const st = await getStore();
  await st.set(KEY, s);
  await st.save();
}

const list = (s: string) => s.split(",").map((x) => x.trim()).filter(Boolean);
const ENCODINGS = ["", "GBK", "GB18030", "Big5", "Shift_JIS", "EUC-JP", "EUC-KR", "ISO-8859-1", "windows-1252", "windows-1250", "windows-1251"];
const LINE_ENDINGS_RE = /^\d+(-\d+)*(,\d+(-\d+)*)*$/;

/** Opens the settings dialog; resolves with new settings, or null on cancel. */
export function editSettings(current: ParserSettings): Promise<ParserSettings | null> {
  return new Promise((resolve) => {
    const s: ParserSettings = structuredClone(current);
    const dlg = h("dialog", { class: "settings-dialog" });

    const format = h("select", {}, (["fixed", "free", "variable", "auto"] as SourceFormat[]).map((f) =>
      h("option", { value: f, selected: f === s.format }, f[0].toUpperCase() + f.slice(1))));
    const dialect = h("select", { title: "Whose storage rules the record layouts follow" },
      ([["ibm", "IBM Enterprise COBOL"], ["mf", "Micro Focus"]] as [Dialect, string][]).map(([d, name]) =>
        h("option", { value: d, selected: d === s.dialect }, name)));
    const encoding = h("select", { title: "Encoding of the source files and copybooks" },
      [...new Set([...ENCODINGS, s.encoding])].map((e) => h("option", { value: e, selected: e === s.encoding }, e || "UTF-8")));
    const preprocessing = h("input", { type: "checkbox", checked: s.preprocessing });

    const pathsList = h("ul", { class: "path-list" });
    const renderPaths = () => {
      clear(pathsList);
      if (!s.copybook_paths.length) pathsList.append(h("li", { class: "muted" }, "(none)"));
      s.copybook_paths.forEach((p, i) => pathsList.append(h("li", {}, h("span", {}, p),
        h("button", { type: "button", class: "small", onclick: () => { s.copybook_paths.splice(i, 1); renderPaths(); } }, "Remove"))));
    };
    renderPaths();
    const addPath = h("button", { type: "button", onclick: async () => {
      const dir = await open({ directory: true, multiple: true, title: "Add copybook path" });
      const dirs = Array.isArray(dir) ? dir : dir ? [dir] : [];
      for (const d of dirs) if (!s.copybook_paths.includes(d)) s.copybook_paths.push(d);
      renderPaths();
    } }, "Add folder…");

    const srcExt = h("input", { type: "text", value: s.source_extensions.join(", ") });
    const cpyExt = h("input", { type: "text", value: s.copybook_extensions.join(", ") });
    const wordLen = h("input", { type: "number", min: 1, max: 999, value: s.cobol_word_length });
    const extOn = h("input", { type: "checkbox", checked: s.extended_word_chars_in_copybooks });
    const extChars = h("input", { type: "text", value: s.extended_word_chars });
    const lineEnd = h("input", { type: "text", value: s.line_endings, title: "Comma-separated choices of dash-separated char codes, e.g. 13-10,13,10" });
    const sticky = h("input", { type: "checkbox", checked: s.sticky_line_endings });
    const tabLen = h("input", { type: "number", min: 1, max: 64, value: s.tab_length });
    const tabStops = h("input", { type: "text", value: s.tab_stops.join(", "), placeholder: "e.g. 8, 12, 16" });

    const javaXPath = h("input", { type: "checkbox", checked: s.java_xpath });
    const grammarDir = h("input", { type: "text", value: s.grammar_dir, placeholder: "(built-in grammars)", class: "mono",
      title: "Folder with Cobol.kg, CobolPreprocessing.kg, SQL.kg, CICS.kg and/or Directives.kg replacing the built-in grammars. Files are re-read when they change." });
    const browseGrammar = h("button", { type: "button", onclick: async () => {
      const dir = await open({ directory: true, multiple: false, title: "Grammar folder" });
      if (typeof dir === "string") grammarDir.value = dir;
    } }, "Browse…");
    const builtinGrammar = h("button", { type: "button", onclick: () => (grammarDir.value = "") }, "Built-in");

    const colsBody = h("tbody");
    const renderCols = () => {
      clear(colsBody);
      s.custom_columns.forEach((c, i) => {
        const t = h("input", { type: "text", value: c.title, placeholder: "Title" });
        const x = h("input", { type: "text", value: c.xpath, placeholder: "count(//paragraph)", class: "mono" });
        t.addEventListener("input", () => (c.title = t.value));
        x.addEventListener("input", () => (c.xpath = x.value));
        colsBody.append(h("tr", {}, h("td", {}, t), h("td", {}, x),
          h("td", {}, h("button", { type: "button", class: "small", onclick: () => { s.custom_columns.splice(i, 1); renderCols(); } }, "Remove"))));
      });
    };
    renderCols();

    const error = h("div", { class: "error" });
    const row = (label: string, ...ctl: (HTMLElement | string)[]) => h("div", { class: "form-row" }, h("label", {}, label), h("div", { class: "ctl" }, ...ctl));

    const finish = (result: ParserSettings | null) => {
      dlg.close();
      dlg.remove();
      resolve(result);
    };

    const form = h("form", { method: "dialog", onsubmit: (e: Event) => {
      e.preventDefault();
      const n = Number(wordLen.value);
      if (!Number.isInteger(n) || n < 1) return void (error.textContent = "COBOL word length must be a positive integer.");
      if (!LINE_ENDINGS_RE.test(lineEnd.value.trim())) return void (error.textContent = "Line endings must look like 13-10,13,10.");
      const stops = list(tabStops.value).map(Number);
      if (stops.some((x) => !Number.isInteger(x) || x < 1)) return void (error.textContent = "Tab stops must be positive integers.");
      s.format = format.value as SourceFormat;
      s.dialect = dialect.value as Dialect;
      s.encoding = encoding.value;
      s.preprocessing = preprocessing.checked;
      s.source_extensions = list(srcExt.value).map((e) => e.replace(/^\./, ""));
      s.copybook_extensions = list(cpyExt.value).map((e) => e.replace(/^\./, ""));
      s.cobol_word_length = n;
      s.extended_word_chars_in_copybooks = extOn.checked;
      s.extended_word_chars = extChars.value;
      s.line_endings = lineEnd.value.trim();
      s.sticky_line_endings = sticky.checked;
      s.tab_length = Math.max(1, Number(tabLen.value) || 1);
      s.tab_stops = stops;
      s.custom_columns = s.custom_columns.filter((c) => c.title.trim() && c.xpath.trim());
      s.java_xpath = javaXPath.checked;
      s.grammar_dir = grammarDir.value.trim();
      finish(s);
    } },
      h("h2", {}, "Parser settings"),
      h("fieldset", {}, h("legend", {}, "Source"),
        row("Source format", format),
        row("Compiler", dialect),
        row("Encoding", encoding),
        row("Tab length", tabLen),
        row("Tab stops", tabStops),
        row("Line endings", lineEnd),
        row("", h("label", { class: "check" }, sticky, " Sticky line endings"))),
      h("fieldset", {}, h("legend", {}, "Preprocessing"),
        row("", h("label", { class: "check" }, preprocessing, " Enable preprocessing (COPY / REPLACE)")),
        row("Copybook paths", pathsList, addPath)),
      h("fieldset", {}, h("legend", {}, "Files"),
        row("Source extensions", srcExt),
        row("Copybook extensions", cpyExt)),
      h("fieldset", {}, h("legend", {}, "COBOL words"),
        row("Max. length", wordLen),
        row("", h("label", { class: "check" }, extOn, " Allow in copybooks: "), extChars)),
      h("fieldset", {}, h("legend", {}, "Grammars and queries"),
        row("Grammar folder", grammarDir, browseGrammar, builtinGrammar),
        row("", h("label", { class: "check", title: "Evaluate XPath like the Java Koopa (Jaxen) did, quirks included. Applies to files parsed afterwards." },
          javaXPath, " Java (Jaxen) compatible XPath"))),
      h("fieldset", {}, h("legend", {}, "Overview: custom XPath columns"),
        h("table", { class: "cols" }, h("thead", {}, h("tr", {}, h("th", {}, "Title"), h("th", {}, "XPath"), h("th"))), colsBody),
        h("button", { type: "button", onclick: () => { s.custom_columns.push({ title: "", xpath: "" }); renderCols(); } }, "Add column")),
      error,
      h("div", { class: "buttons" },
        h("button", { type: "button", onclick: () => finish(null) }, "Cancel"),
        h("button", { type: "button", onclick: async () => {
          const d = await api.defaultSettings();
          finish({ ...d, custom_columns: s.custom_columns });
        } }, "Reset to defaults"),
        h("button", { type: "submit", class: "primary" }, "OK")),
    );
    dlg.append(form);
    dlg.addEventListener("cancel", (e) => { e.preventDefault(); finish(null); });
    document.body.append(dlg);
    dlg.showModal();
  });
}
