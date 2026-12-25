// The cobaltite.toml of the project: a form, and beside it the text. A change to
// one of them changes the other; comments in the text stay.
import { open } from "@tauri-apps/plugin-dialog";
import { Annotation, EditorState, RangeSetBuilder } from "@codemirror/state";
import { Decoration, type DecorationSet, EditorView, keymap, lineNumbers, ViewPlugin, type ViewUpdate } from "@codemirror/view";
import { defaultKeymap, history, historyKeymap } from "@codemirror/commands";
import { api, DIALECTS, SYNTAXES, errorText, type Config, type ConfigProblem, type Dialect, type DialogSystem, type Override, type SourceFormat, type SqlPrecompiler } from "./api";
import { h } from "./dom";
import { editorPhrases, revealLine } from "./editor";
import { t } from "./i18n";
import { relativeTo } from "./paths";
import type { Project } from "./project";

export interface SettingsHost {
  /** The cobaltite.toml was written. */
  saved(): void;
  /** Go on without a cobaltite.toml. */
  without(): void;
}

const FORMATS: SourceFormat[] = ["fixed", "free", "variable", "tandem", "auto"];
const ENCODINGS = ["UTF-8", "GBK", "GB18030", "Big5", "Shift_JIS", "EUC-JP", "EUC-KR", "windows-1252"].map((e): [string, string] => [e, e]);
const LINE_ENDINGS: [string, string][] = [["13-10,10", "CRLF, LF"], ["13-10,13,10", "CRLF, CR, LF"], ["13-10", "CRLF"], ["10", "LF"], ["13", "CR"]];

const byForm = Annotation.define<boolean>();

const toml = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet;
    constructor(view: EditorView) {
      this.decorations = this.build(view);
    }
    update(u: ViewUpdate) {
      if (u.docChanged || u.viewportChanged) this.decorations = this.build(u.view);
    }
    build(view: EditorView): DecorationSet {
      const b = new RangeSetBuilder<Decoration>();
      for (const { from, to } of view.visibleRanges) {
        const re = /("(?:[^"\\\n]|\\.)*"|'[^'\n]*')|(#.*$)|(^\s*\[.*\])|\b(true|false|\d+)\b/gm;
        const text = view.state.sliceDoc(from, to);
        for (let m = re.exec(text); m; m = re.exec(text)) {
          const cls = m[1] ? "toml-string" : m[2] ? "toml-comment" : m[3] ? "toml-table" : "toml-value";
          b.add(from + m.index, from + m.index + m[0].length, Decoration.mark({ class: cls }));
        }
      }
      return b.finish();
    }
  },
  { decorations: (v) => v.decorations },
);

/** Splits at commas, except in braces: `{a,b}` is one pattern. */
function listOf(text: string): string[] {
  const out = [""];
  let depth = 0;
  for (const c of text) {
    if (c === "{") depth++;
    if (c === "}") depth--;
    if (c === "," && depth <= 0) out.push("");
    else out[out.length - 1] += c;
  }
  return out.map((s) => s.trim()).filter(Boolean);
}

export class ProjectSettings {
  readonly el = h("div", { class: "settings" });
  private view: EditorView;
  private config: Config;
  private base: string;
  private problem: ConfigProblem | null = null;
  private form = h("form", { class: "settings-form", onsubmit: (e: Event) => e.preventDefault() });
  private state = h("span", { class: "dim" });
  private message = h("p", { class: "bad", role: "alert" });
  private save = h("button", { class: "primary", onclick: () => void this.write() });
  private revert = h("button", { class: "plain", onclick: () => this.load(this.base) }, t.project.revert);
  private without = h("button", { class: "plain", onclick: () => this.host.without() }, t.project.without);
  private hint = h("p", { class: "proposal" }, t.project.proposal);
  private timer = 0;
  /** Changes of the form still on their way to the text, in order. */
  private writing: Promise<void> = Promise.resolve();

  constructor(private project: Project, private host: SettingsHost) {
    this.base = this.original();
    this.config = project.info.config;
    this.view = new EditorView({
      state: EditorState.create({
        doc: this.base,
        extensions: [
          lineNumbers(), history(), toml, editorPhrases(),
          keymap.of([...defaultKeymap, ...historyKeymap]),
          EditorView.contentAttributes.of({ "aria-label": "cobaltite.toml" }),
          EditorView.updateListener.of((u) => {
            if (!u.docChanged) return;
            this.drawState();
            if (u.transactions.some((tr) => tr.annotation(byForm))) return;
            clearTimeout(this.timer);
            this.timer = window.setTimeout(() => void this.check(), 250);
          }),
        ],
      }),
    });
    this.el.append(
      h("div", { class: "settings-main" }, this.hint, this.form),
      h("section", { class: "settings-text" },
        h("div", { class: "title" }, h("h2", { class: "mono" }, "cobaltite.toml"), this.state),
        h("div", { class: "toml" }, this.view.dom), this.message,
        h("div", { class: "buttons" }, this.save, this.without, this.revert)));
    this.problem = project.error;
    this.drawForm();
    this.drawState();
    if (this.problem) void this.check();
  }

  get dirty(): boolean {
    return this.text !== this.base;
  }

  private get text(): string {
    return this.view.state.doc.toString();
  }

  private original(): string {
    const { config_text, proposal } = this.project.info;
    return (config_text ?? proposal ?? "").replace(/\r\n?/g, "\n");
  }

  /** Call this when the project changed: takes over a cobaltite.toml changed elsewhere. */
  projectChanged(): void {
    const now = this.original();
    if (now === this.base) {
      this.drawState();
      return;
    }
    const dirty = this.dirty;
    this.base = now;
    if (dirty) this.drawState();
    else this.load(now);
  }

  private load(text: string): void {
    this.view.dispatch({ changes: { from: 0, to: this.view.state.doc.length, insert: text }, annotations: byForm.of(true) });
    void this.check();
  }

  /** Reads the text into the form. */
  private async check(): Promise<void> {
    const text = this.text;
    const { config, error } = await api.checkConfig(text);
    if (text !== this.text) return;
    this.problem = error;
    if (config) this.config = config;
    this.drawForm();
    this.drawState();
  }

  /** Changes a setting in the form, and so in the text. */
  private set(change: (c: Config) => void, redraw = false): void {
    change(this.config);
    if (redraw) this.drawForm();
    this.writing = this.writing.then(async () => {
      try {
        const text = await api.updateConfig(this.text, this.config);
        this.view.dispatch({ changes: difference(this.text, text), annotations: byForm.of(true) });
        this.problem = null;
      } catch (e) {
        this.problem = { message: errorText(e), line: null };
      }
      this.drawState();
    });
  }

  private async write(): Promise<void> {
    await this.writing;
    const text = this.text;
    try {
      await api.saveConfig(text);
      this.base = text;
      this.host.saved();
    } catch (e) {
      this.problem = { message: errorText(e), line: null };
    }
    this.drawState();
  }

  private drawState(): void {
    const p = t.project;
    const fresh = this.project.info.config_text === null;
    this.hint.hidden = !this.project.undecided;
    this.without.hidden = !this.project.undecided;
    this.save.textContent = fresh ? p.create : p.save;
    this.save.disabled = this.problem !== null || (!fresh && !this.dirty);
    this.revert.hidden = !this.dirty;
    this.state.textContent = this.dirty ? p.changed : fresh ? "" : p.saved;
    const e = this.problem;
    this.message.replaceChildren(...(e ? [
      h("button", { class: "link bad", onclick: () => { if (e.line) revealLine(this.view, e.line); this.view.focus(); } },
        e.line ? p.errorAt(e.line, e.message) : e.message),
      h("br"), p.errorHint] : []));
    this.form.toggleAttribute("inert", e !== null && e.line !== null);
  }

  // --- the form ---------------------------------------------------------------

  private drawForm(): void {
    const p = t.project;
    const c = this.config;
    const details = this.form.querySelector("details");
    const advanced = h("details", { open: details?.open ?? false }, h("summary", {}, p.advanced),
      h("div", { class: "fields" },
        this.folderField(p.grammars, c.parser.grammars, (v) => this.set((x) => { x.parser.grammars = v; }, true), p.grammarsHint),
        this.number(p.wordLength, c.parser["word-length"], 0, (v) => this.set((x) => { x.parser["word-length"] = v; })),
        this.textField(p.extraCharacters, c.copybooks["extra-word-characters"], (v) => this.set((x) => { x.copybooks["extra-word-characters"] = v; })),
        this.number(p.tabLength, c.source["tab-length"] ?? 8, 1, (v) => this.set((x) => { x.source["tab-length"] = v; })),
        this.textField(p.tabStops, c.source["tab-stops"].join(", "), (v) => this.set((x) => {
          x.source["tab-stops"] = listOf(v).map(Number).filter((n) => Number.isInteger(n) && n > 0).sort((a, b) => a - b);
        }), p.tabStopsHint),
        this.select(p.lineEndings, c.parser["line-endings"], LINE_ENDINGS, (v) => this.set((x) => { x.parser["line-endings"] = v; }))),
      this.checkbox(p.stickyLineEndings, c.parser["sticky-line-endings"], (v) => this.set((x) => { x.parser["sticky-line-endings"] = v; })),
      this.checkbox(p.javaXPath, c.parser["java-xpath"], (v) => this.set((x) => { x.parser["java-xpath"] = v; })));

    const list = (v: string) => listOf(v);
    this.form.replaceChildren(
      this.section(p.files, p.filesHint, h("div", { class: "fields" },
        this.textField(p.name, c.project.name, (v) => this.set((x) => { x.project.name = v; })),
        this.textField(p.sources, c.project.sources.join(", "), (v) => this.set((x) => { x.project.sources = list(v); }), "", true),
        this.textField(p.exclude, c.project.exclude.join(", "), (v) => this.set((x) => { x.project.exclude = list(v); }), p.excludeHint, true),
        this.textField(p.extensions, c.source.extensions.join(", "), (v) => this.set((x) => { x.source.extensions = list(v); }), "", true))),
      this.section(p.reading, "", h("div", { class: "fields" },
        this.select(p.format, c.source.format, FORMATS.map((f) => [f, p.formats[f]]), (v) => this.set((x) => { x.source.format = v as SourceFormat; })),
        this.select(p.encoding, c.source.encoding || "UTF-8", ENCODINGS, (v) => this.set((x) => { x.source.encoding = v; })),
        this.select(p.dialect, c.source.dialect, DIALECTS, (v) => this.set((x) => { x.source.dialect = v as Dialect; }), p.dialectHint),
        this.select(p.sql, c.source.sql, this.precompilers(), (v) => this.set((x) => { x.source.sql = v as SqlPrecompiler; }), p.sqlHint),
        this.select(p.dialogSystem, c.source["dialog-system"], this.dialogSystems(), (v) => this.set((x) => { x.source["dialog-system"] = v as DialogSystem; }), p.dialogSystemHint)),
        this.checkbox(p.strict, c.source.strict, (v) => this.set((x) => { x.source.strict = v; }, true)),
        !c.source.strict ? [] : h("div", { class: "fields" },
          this.select(p.syntax, c.source.syntax, [["", p.asCompiler], ...SYNTAXES], (v) => this.set((x) => { x.source.syntax = v; }))),
        h("p", { class: "hint" }, p.strictHint)),
      this.section(p.copybooks, p.copybooksHint,
        this.checkbox(p.expand, c.copybooks.expand, (v) => this.set((x) => { x.copybooks.expand = v; })),
        this.folders(),
        h("div", { class: "fields" },
          this.textField(p.extensions, c.copybooks.extensions.join(", "), (v) => this.set((x) => { x.copybooks.extensions = list(v); }), "", true))),
      this.section(p.overrides, p.overridesHint, c.override.map((o, i) => this.override(o, i)),
        h("button", { class: "plain", type: "button", onclick: () => this.set((x) => { x.override.push({ files: ["**/*"] }); }, true) }, p.addOverride)),
      this.section(p.columns, p.columnsHint, c.column.map((col, i) => h("div", { class: "entry" },
        this.textField(p.columnTitle, col.title, (v) => this.set((x) => { x.column[i].title = v; })),
        this.textField("XPath", col.xpath, (v) => this.set((x) => { x.column[i].xpath = v; }), "", true),
        this.remove(() => this.set((x) => { x.column.splice(i, 1); }, true)))),
        h("button", { class: "plain", type: "button", onclick: () => this.set((x) => { x.column.push({ title: "", xpath: "//programName" }); }, true) }, p.addColumn)),
      this.section(p.transactions, p.transactionsHint, Object.entries(c.cics.transactions).map(([id, program]) => h("div", { class: "entry" },
        this.textField(p.transaction, id, (v) => this.set((x) => {
          if (v in x.cics.transactions) return;
          delete x.cics.transactions[id];
          if (v) x.cics.transactions[v] = program;
        }, true), "", true),
        this.textField(p.program, program, (v) => this.set((x) => { x.cics.transactions[id] = v; }, true), "", true),
        this.remove(() => this.set((x) => { delete x.cics.transactions[id]; }, true)))),
        h("button", { class: "plain", type: "button", onclick: () => this.set((x) => { x.cics.transactions[""] ??= ""; }, true) }, p.addTransaction)),
      advanced);
  }

  private section(title: string, hint: string, ...body: (HTMLElement | HTMLElement[])[]): HTMLElement {
    return h("section", {}, h("h2", {}, title), hint ? h("p", { class: "hint" }, hint) : null, ...body);
  }

  private remove(go: () => void): HTMLElement {
    return h("button", { class: "link dim", type: "button", onclick: go }, t.project.remove);
  }

  private field(title: string, input: HTMLElement, hint = ""): HTMLElement {
    return h("label", {}, h("span", {}, title), input, hint ? h("span", { class: "hint" }, hint) : null);
  }

  private textField(title: string, value: string, set: (v: string) => void, hint = "", mono = false): HTMLElement {
    const input = h("input", { type: "text", class: mono ? "mono" : "", value, spellcheck: "false" });
    input.addEventListener("change", () => set(input.value.trim()));
    return this.field(title, input, hint);
  }

  private number(title: string, value: number, min: number, set: (v: number) => void): HTMLElement {
    const input = h("input", { type: "number", value, min });
    input.addEventListener("change", () => { if (input.value !== "" && Number(input.value) >= min) set(Math.floor(Number(input.value))); });
    return this.field(title, input);
  }

  private select(title: string, value: string, options: [string, string][], set: (v: string) => void, hint = ""): HTMLElement {
    const known = options.some(([v]) => v === value) ? options : [...options, [value, value] as [string, string]];
    const input = h("select", {}, known.map(([v, text]) => h("option", { value: v, selected: v === value }, text)));
    input.addEventListener("change", () => set(input.value));
    return this.field(title, input, hint);
  }

  private precompilers(): [SqlPrecompiler, string][] {
    return [["none", t.project.sqlNone], ["oracle", "Oracle Pro*COBOL"], ["db2", "IBM Db2"], ["hirdb", "Hitachi HiRDB"], ["openesql", "Micro Focus OpenESQL"]];
  }

  private dialogSystems(): [DialogSystem, string][] {
    const p = t.project;
    return [["by-names", p.dialogByNames], ["graphical", p.dialogGraphical], ["character", p.dialogCharacter]];
  }

  private checkbox(title: string, value: boolean, set: (v: boolean) => void): HTMLElement {
    const input = h("input", { type: "checkbox", checked: value });
    input.addEventListener("change", () => set(input.checked));
    return h("label", { class: "check" }, input, title);
  }

  private async pickFolder(): Promise<string | null> {
    const picked = await open({ directory: true, defaultPath: this.project.info.root });
    return typeof picked === "string" ? relativeTo(this.project.info.root, picked) : null;
  }

  private folderField(title: string, value: string, set: (v: string) => void, hint: string): HTMLElement {
    const field = this.textField(title, value, set, hint, true);
    const pick = h("button", { class: "plain", type: "button", "aria-label": t.project.addFolder, onclick: async () => {
      const f = await this.pickFolder();
      if (f !== null) set(f);
    } }, "…");
    const input = field.querySelector("input")!;
    const both = h("span", { class: "with-button" });
    input.replaceWith(both);
    both.append(input, pick);
    return field;
  }

  private folders(): HTMLElement {
    const p = t.project;
    const { paths } = this.config.copybooks;
    return h("div", { class: "folder-list" },
      paths.map((f, i) => h("div", {},
        h("span", { class: "mono" }, f),
        this.project.info.missing_folders.includes(f) ? h("span", { class: "bad" }, p.folderMissing) : null,
        i > 0 ? h("button", { class: "link dim", type: "button", title: p.moveUp, "aria-label": p.moveUp,
          onclick: () => this.set((x) => { x.copybooks.paths.splice(i - 1, 0, ...x.copybooks.paths.splice(i, 1)); }, true) }, "↑") : null,
        this.remove(() => this.set((x) => { x.copybooks.paths.splice(i, 1); }, true)))),
      h("button", { type: "button", onclick: async () => {
        const f = await this.pickFolder();
        if (f !== null && !this.config.copybooks.paths.includes(f)) this.set((x) => { x.copybooks.paths.push(f); }, true);
      } }, p.addFolder));
  }

  private override(o: Override, i: number): HTMLElement {
    const p = t.project;
    const set = <K extends keyof Override>(key: K, v: string, value: Override[K]) =>
      this.set((x) => {
        if (v === "") delete x.override[i][key];
        else x.override[i][key] = value;
      });
    const same: [string, string] = ["", p.asProject];
    return h("div", { class: "entry" },
      this.textField(p.overrideFiles, o.files.join(", "), (v) => this.set((x) => { x.override[i].files = listOf(v); }), "", true),
      this.select(p.format, o.format ?? "", [same, ...FORMATS.map((f) => [f, p.formats[f]] as [string, string])], (v) => set("format", v, v as SourceFormat)),
      this.select(p.encoding, o.encoding ?? "", [same, ...ENCODINGS], (v) => set("encoding", v, v)),
      this.select(p.dialect, o.dialect ?? "", [same, ...DIALECTS], (v) => set("dialect", v, v as Dialect)),
      this.select(p.sql, o.sql ?? "", [same, ...this.precompilers()], (v) => set("sql", v, v as SqlPrecompiler)),
      this.select(p.dialogSystem, o["dialog-system"] ?? "", [same, ...this.dialogSystems()], (v) => set("dialog-system", v, v as DialogSystem)),
      this.remove(() => this.set((x) => { x.override.splice(i, 1); }, true)));
  }
}

/** The smallest change between two texts, so that the cursor stays. */
function difference(a: string, b: string): { from: number; to: number; insert: string } {
  let start = 0;
  while (start < a.length && start < b.length && a[start] === b[start]) start++;
  let end = 0;
  while (end < a.length - start && end < b.length - start && a[a.length - 1 - end] === b[b.length - 1 - end]) end++;
  return { from: start, to: a.length - end, insert: b.slice(start, b.length - end) };
}
