// Koopa GUI application shell: toolbar, top-level tabs (Overview, one per
// opened file, Grammar, Help, Log), keyboard shortcuts.
import "./style.css";
import { open, save } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { marked } from "marked";
import { api, errorText, type BatchRow, type Message, type ParseResult, type ParserSettings } from "./api";
import { clear, h } from "./dom";
import { FileView } from "./fileview";
import { GrammarView } from "./grammarview";
import { Overview } from "./overview";
import { editSettings, loadSettings, saveSettings } from "./settings";
import { basename } from "./tables";
import helpMarkdown from "./help.md?raw";

type TabKind = "overview" | "file" | "grammar" | "help" | "log";

interface Tab {
  id: string;
  kind: TabKind;
  title: string;
  el: HTMLElement;
  button: HTMLElement;
  file?: FileView;
  closable: boolean;
}

class App {
  private settings!: ParserSettings;
  private tabs: Tab[] = [];
  private active: Tab | null = null;
  private tabBar = h("div", { class: "tabbar" });
  private body = h("main", { class: "tab-body" });
  private statusEl = h("span", { class: "status" }, "Ready.");
  private bannerEl = h("span", { class: "banner" });
  private logEl = h("div", { class: "log" });
  private overview: Overview;
  private grammar: GrammarView | null = null;
  private busy = false;
  private buttons: Record<string, HTMLButtonElement> = {};

  constructor(root: HTMLElement) {
    const btn = (id: string, label: string, title: string, run: () => void) =>
      (this.buttons[id] = h("button", { title, onclick: run }, label));
    const toolbar = h("header", { class: "toolbar" },
      h("span", { class: "brand" }, "Koopa"),
      btn("open", "Open file…", "Parse a COBOL file (Ctrl+O)", () => void this.openFileDialog()),
      btn("folder", "Parse folder…", "Batch-parse a folder (Ctrl+Shift+O)", () => void this.openFolderDialog()),
      btn("reload", "Reload", "Re-parse the current file (Ctrl+R)", () => void this.reload()),
      btn("close", "Close", "Close the current tab (Ctrl+W)", () => this.closeActive()),
      h("span", { class: "sep" }),
      btn("stop", "Stop", "Stop batch parsing (Ctrl+B)", () => this.overview.quitParsing()),
      btn("clear", "Clear results", "Clear the overview", () => this.overview.clear()),
      btn("csv", "Export CSV…", "Export the overview as CSV (Ctrl+E)", () => void this.exportCsv()),
      btn("xml", "Export XML…", "Export the syntax tree of the current file as XML", () => void this.exportXml()),
      btn("xpath", "XPath", "Query the current file using XPath (Ctrl+K)", () => this.active?.file?.focusXPath()),
      h("span", { class: "sep" }),
      btn("settings", "Settings…", "Parser settings", () => void this.editSettings()),
      btn("grammar", "Grammar", "Show the COBOL grammar", () => void this.showGrammarRule(null)),
      btn("help", "Help", "Show help", () => this.showHelp()),
      btn("log", "Log", "Show the application log", () => this.showLog()),
      h("span", { class: "spacer" }),
      this.bannerEl,
    );
    root.append(toolbar, this.tabBar, this.body, h("footer", { class: "statusbar" }, this.statusEl));

    this.overview = new Overview({
      openFile: (path, message) => void this.openFile(path, message),
      log: (t) => this.log(t),
      onBusyChanged: () => this.updateButtons(),
    });
    this.addTab({ id: "overview", kind: "overview", title: "Overview", el: this.overview.el, closable: false });
    this.installShortcuts();
    void getCurrentWebview().onDragDropEvent(({ payload }) => {
      document.body.classList.toggle("dropping", payload.type === "enter" || payload.type === "over");
      if (payload.type === "drop") void this.openDropped(payload.paths);
    });
  }

  async init(): Promise<void> {
    this.settings = await loadSettings();
    try {
      const info = await api.backendInfo();
      this.bannerEl.textContent = info.mock ? `${info.name} — results are approximate` : `${info.name} ${info.version}`;
      this.bannerEl.classList.toggle("mock", info.mock);
      this.log(`Backend: ${info.name} ${info.version}`);
    } catch (e) {
      this.bannerEl.textContent = "No backend";
      this.log(`Backend unavailable: ${errorText(e)}`);
    }
    this.updateButtons();
  }

  // --- tabs -------------------------------------------------------------------

  private addTab(t: Omit<Tab, "button">): Tab {
    const label = h("span", { class: "tab-title" }, t.title);
    const button = h("div", { class: `tab tab-${t.kind}`, title: t.file?.result.file ?? t.title }, label);
    const tab: Tab = { ...t, button };
    if (t.closable) {
      button.append(h("button", { class: "tab-close", title: "Close", onclick: (e: Event) => { e.stopPropagation(); this.closeTab(tab); } }, "×"));
    }
    button.addEventListener("click", () => this.activate(tab));
    button.addEventListener("auxclick", (e) => { if ((e as MouseEvent).button === 1 && tab.closable) this.closeTab(tab); });
    this.tabBar.append(button);
    t.el.classList.add("tab-pane");
    t.el.hidden = true;
    this.body.append(t.el);
    this.tabs.push(tab);
    this.activate(tab);
    return tab;
  }

  private activate(tab: Tab): void {
    for (const t of this.tabs) {
      t.el.hidden = t !== tab;
      t.button.classList.toggle("active", t === tab);
    }
    this.active = tab;
    this.updateButtons();
  }

  private setTabTitle(tab: Tab, title: string): void {
    tab.title = title;
    tab.button.querySelector(".tab-title")!.textContent = title;
  }

  private closeTab(tab: Tab): void {
    if (!tab.closable) return;
    const i = this.tabs.indexOf(tab);
    this.tabs.splice(i, 1);
    tab.button.remove();
    tab.el.remove();
    tab.file?.dispose();
    if (tab.kind === "grammar") this.grammar = null;
    if (this.active === tab) this.activate(this.tabs[Math.max(0, i - 1)]);
  }

  private closeActive(): void {
    if (this.active) this.closeTab(this.active);
  }

  private findTab(kind: TabKind, file?: string): Tab | undefined {
    return this.tabs.find((t) => t.kind === kind && (file === undefined || t.file?.result.file === file));
  }

  // --- actions ----------------------------------------------------------------

  private async openFileDialog(): Promise<void> {
    const exts = this.settings.source_extensions;
    const picked = await open({
      multiple: true,
      title: "Parse COBOL file",
      filters: [{ name: "COBOL sources", extensions: exts.length ? exts : ["*"] }, { name: "All files", extensions: ["*"] }],
    });
    const files = Array.isArray(picked) ? picked : picked ? [picked] : [];
    for (const f of files) await this.openFile(f);
  }

  private async openFolderDialog(): Promise<void> {
    const dir = await open({ directory: true, title: "Batch-parse folder" });
    if (typeof dir === "string") await this.parseFolder(dir);
  }

  private async parseFolder(dir: string): Promise<void> {
    this.activate(this.tabs[0]);
    this.status(`Batch parsing ${dir}…`);
    await this.overview.walkAndParse(dir, this.settings);
    this.status("Ready.");
  }

  async openFile(path: string, message?: Message): Promise<void> {
    const existing = this.findTab("file", path);
    if (existing) {
      this.activate(existing);
      if (message) existing.file!.revealMessage(message);
      return;
    }
    this.setBusy(true, `Parsing ${path}…`);
    try {
      const result = await api.parseFile(path, this.settings);
      this.log(`Parsed ${path}: ${result.metrics.tokens} tokens, ${result.metrics.coverage.toFixed(1)}% coverage, ${result.messages.length} messages, ${result.elapsed_ms} ms`);
      const view = new FileView({
        showGrammarRule: (n) => void this.showGrammarRule(n),
        openAt: (p, line) => void this.openAt(p, line),
        dialect: () => this.settings.dialect,
        log: (t) => this.log(t),
      }, result);
      this.addTab({ id: path, kind: "file", title: view.title, el: view.el, file: view, closable: true });
      void this.recordInOverview(result);
      if (message) view.revealMessage(message);
      else view.focusEditor();
    } catch (e) {
      this.log(`Failed to parse ${path}: ${errorText(e)}`);
      this.status(`Failed to parse ${basename(path)}: ${errorText(e)}`);
      return;
    } finally {
      this.setBusy(false);
    }
  }

  private async openAt(path: string, line: number): Promise<void> {
    await this.openFile(path);
    this.findTab("file", path)?.file!.goToLine(line);
  }

  /** Opens dropped files, and batch-parses dropped folders. */
  private async openDropped(paths: string[]): Promise<void> {
    if (this.busy || this.overview.parsing) return;
    for (const p of paths) {
      if (await api.isFolder(p)) await this.parseFolder(p);
      else await this.openFile(p);
    }
  }

  private async reload(): Promise<void> {
    const tab = this.active;
    if (!tab?.file) return;
    this.setBusy(true, `Re-parsing ${tab.file.result.file}…`);
    try {
      const result = await api.parseFile(tab.file.result.file, this.settings);
      tab.file.setResult(result);
      this.setTabTitle(tab, tab.file.title);
      void this.recordInOverview(result);
      this.log(`Reloaded ${result.file} (${result.elapsed_ms} ms)`);
    } catch (e) {
      this.log(`Failed to reload: ${errorText(e)}`);
    } finally {
      this.setBusy(false);
    }
  }

  /** Like Java's `overview.addParseResults`: singly opened files show up in the overview too. */
  private async recordInOverview(r: ParseResult): Promise<void> {
    const errors = r.messages.filter((m) => m.severity === "error").length;
    const warnings = r.messages.length - errors;
    const custom: (string | null)[] = [];
    for (const c of this.settings.custom_columns) {
      try {
        const q = await api.queryXPath(r.parse_id, c.xpath);
        custom.push(q.hits.length === 0 ? null : q.hits.length === 1 ? q.hits[0].text : `[${q.hits.map((x) => x.text).join(", ")}]`);
      } catch (e) {
        custom.push(errorText(e));
      }
    }
    const parts = r.file.split(/[\\/]/);
    const row: BatchRow = {
      file: r.file,
      name: r.name,
      dir: parts.slice(0, -1).join(r.file.includes("\\") ? "\\" : "/"),
      status: errors > 0 || !r.valid_input ? "error" : warnings > 0 ? "warning" : "ok",
      errors,
      warnings,
      metrics: r.metrics,
      elapsed_ms: r.elapsed_ms,
      custom,
      messages: r.messages,
    };
    this.overview.addRow(row);
  }

  private async editSettings(): Promise<void> {
    const s = await editSettings(this.settings);
    if (!s) return;
    const grammarChanged = s.grammar_dir !== this.settings.grammar_dir;
    const dialectChanged = s.dialect !== this.settings.dialect;
    this.settings = s;
    if (dialectChanged) for (const t of this.tabs) t.file?.analyze();
    if (grammarChanged) {
      this.log(s.grammar_dir ? `Grammar folder: ${s.grammar_dir} (reload files to reparse them)` : "Using the built-in grammars.");
      if (this.grammar) void this.grammar.reload();
    }
    try {
      await saveSettings(s);
      this.log("Settings saved.");
    } catch (e) {
      this.log(`Could not save settings: ${errorText(e)}`);
    }
  }

  private async exportCsv(): Promise<void> {
    if (!this.overview.rows.length) return;
    const path = await save({ title: "Export overview", defaultPath: "koopa-overview.csv", filters: [{ name: "CSV", extensions: ["csv"] }] });
    if (!path) return;
    try {
      await api.writeTextFile(path, this.overview.toCsv());
      this.status(`Exported ${path}`);
    } catch (e) {
      this.status(`Export failed: ${errorText(e)}`);
    }
  }

  private async exportXml(): Promise<void> {
    const fv = this.active?.file;
    if (!fv?.result.tree) return;
    const path = await save({ title: "Export syntax tree", defaultPath: fv.result.name + ".xml", filters: [{ name: "XML", extensions: ["xml"] }] });
    if (!path) return;
    try {
      await api.writeTextFile(path, fv.toXml());
      this.status(`Exported ${path}`);
    } catch (e) {
      this.status(`Export failed: ${errorText(e)}`);
    }
  }

  async showGrammarRule(name: string | null): Promise<void> {
    let tab = this.findTab("grammar");
    if (!tab || !this.grammar) {
      this.grammar = new GrammarView(() => this.settings);
      tab = this.addTab({ id: "grammar", kind: "grammar", title: "Grammar", el: this.grammar.el, closable: true });
    } else this.activate(tab);
    await this.grammar.showRule(name);
  }

  private showHelp(): void {
    const tab = this.findTab("help");
    if (tab) return this.activate(tab);
    const el = h("div", { class: "markdown" });
    el.innerHTML = marked.parse(helpMarkdown, { async: false }) as string;
    this.addTab({ id: "help", kind: "help", title: "Help", el: h("div", { class: "markdown-wrap" }, el), closable: true });
  }

  private showLog(): void {
    const tab = this.findTab("log");
    if (tab) return this.activate(tab);
    this.addTab({ id: "log", kind: "log", title: "Log", el: h("div", { class: "log-wrap" },
      h("div", { class: "log-tools" }, h("button", { onclick: () => clear(this.logEl) }, "Clear")), this.logEl), closable: true });
  }

  log(text: string): void {
    const time = new Date().toLocaleTimeString();
    this.logEl.append(h("div", { class: "log-line" }, h("span", { class: "time" }, time), " ", text));
    this.logEl.scrollTop = this.logEl.scrollHeight;
  }

  private status(text: string): void {
    this.statusEl.textContent = text;
  }

  private setBusy(busy: boolean, text = "Ready."): void {
    this.busy = busy;
    this.status(text);
    document.body.classList.toggle("busy", busy);
    this.updateButtons();
  }

  private updateButtons(): void {
    const batch = this.overview?.parsing ?? false;
    const idle = !this.busy && !batch;
    const file = this.active?.kind === "file";
    const hasRows = (this.overview?.rows.length ?? 0) > 0;
    const set = (id: string, on: boolean) => { if (this.buttons[id]) this.buttons[id].disabled = !on; };
    set("open", idle);
    set("folder", idle);
    set("reload", idle && file);
    set("close", idle && !!this.active?.closable);
    set("stop", batch);
    set("clear", idle && hasRows);
    set("csv", idle && hasRows);
    set("xml", file && !!this.active?.file?.result.tree);
    set("xpath", file && !!this.active?.file?.result.tree);
    set("settings", idle);
  }

  private installShortcuts(): void {
    window.addEventListener("keydown", (e) => {
      const mod = e.ctrlKey || e.metaKey;
      if (!mod) return;
      const k = e.key.toLowerCase();
      const run = (id: string, f: () => void) => {
        e.preventDefault();
        if (!this.buttons[id]?.disabled) f();
      };
      if (k === "o" && e.shiftKey) run("folder", () => void this.openFolderDialog());
      else if (k === "o") run("open", () => void this.openFileDialog());
      else if (k === "r") run("reload", () => void this.reload());
      else if (k === "w") run("close", () => this.closeActive());
      else if (k === "b") run("stop", () => this.overview.quitParsing());
      else if (k === "e") run("csv", () => void this.exportCsv());
      else if (k === "k") run("xpath", () => this.active?.file?.focusXPath());
    });
  }
}

const app = new App(document.getElementById("app")!);
void app.init();
