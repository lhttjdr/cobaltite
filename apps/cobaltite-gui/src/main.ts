// The window: the bar at the top, the files and outline of the project at the
// left, and one view at a time, with a history to go back and forward in.
import "@fontsource-variable/inter";
import "@fontsource-variable/jetbrains-mono";
import "@fontsource-variable/space-grotesk";
import "./style.css";
import { ask, open, save } from "@tauri-apps/plugin-dialog";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { marked } from "marked";
import { api, DIALECTS, errorText, type DetectedDialect, type Dialect, type Place } from "./api";
import { clear, h, soon } from "./dom";
import { FileView } from "./fileview";
import { GrammarView } from "./grammarview";
import { help } from "./help";
import { LANGUAGES, language, setLanguage, t, type Language } from "./i18n";
import { Overview } from "./overview";
import { Palette, type Entry, type Group } from "./palette";
import { basename, isBelow, resolve, samePath } from "./paths";
import { applyTheme, loadPrefs, prefs, savePrefs, type Theme } from "./prefs";
import { programLabel, Project, target, type At } from "./project";
import { ProjectSettings } from "./projectsettings";
import { chooseRunOptions, pickDescriptions, runOptionsOf } from "./runoptions";
import { split } from "./split";
import { startPage } from "./start";
import { Terminal, type Task } from "./terminal";
import { FileTree } from "./tree";

/** What can be shown, and gone back to. */
type Location =
  | { view: "start" | "overview" | "settings" | "grammar" | "help" | "log" }
  | { view: "file"; file: string; place?: Place };

/** The project to open again after the page was loaded anew. */
const REOPEN = "reopen";
/** Files kept ready to go back to. */
const KEEP = 10;

const at = (start: number): Place => ({ start, end: start, line: null, column: null, resource: null });

/** The name of a dialect of the settings. */
const dialectName = (d: Dialect): string => DIALECTS.find(([own]) => own === d)?.[1] ?? d;

/** Which compiler was detected, in short. */
const detectedName = (d: DetectedDialect): string => d.title ?? (d.candidates.join(", ") || t.status.verdicts[d.verdict]);

/** What was detected, and why. */
function detectedText(d: DetectedDialect): string {
  const s = t.status;
  const what = d.syntax ? `${detectedName(d)} (${s.verdicts[d.verdict]})` : detectedName(d);
  const why = d.why && d.line !== null ? ` — ${s.why(d.why, d.line)}` : "";
  return `${s.detected(what)}${why}`;
}

const LOGO = `<svg width="22" height="24" viewBox="0 0 22 24" aria-hidden="true"><path d="M11 1 20.5 6.5 11 12 1.5 6.5z" fill="#f2f7f7"/><path d="M1 8 10.4 13.4V23.4L1 18z" fill="#8fd3e6"/><path d="M21 8 11.6 13.4V23.4L21 18z" fill="#ffdf85"/></svg>`;

class App {
  private project: Project | null = null;
  private tree: FileTree | null = null;
  private overview: Overview | null = null;
  private settings: ProjectSettings | null = null;
  private grammar: GrammarView | null = null;
  /** The last used one at the end. */
  private files = new Map<string, FileView>();

  private here: Location = { view: "start" };
  private past: Location[] = [];
  private future: Location[] = [];
  /** Counts changes of view, to drop a file which was parsed too late. */
  private moves = 0;

  private crumbs = h("nav", { class: "crumbs" });
  private backButton = h("button", { title: `${t.back} (Alt+←)`, "aria-label": t.back, onclick: () => this.back() }, "←");
  private forwardButton = h("button", { title: `${t.forward} (Alt+→)`, "aria-label": t.forward, onclick: () => this.forward() }, "→");
  private settingsButton = h("button", { onclick: () => this.go({ view: "settings" }) }, t.projectSettings);
  private runButton = h("button", { class: "run", onclick: () => this.runOrStop() });
  private optionsButton = h("button", { title: t.run.options, "aria-label": t.run.options, onclick: () => void this.runWithOptions() }, "…");
  private terminal = new Terminal({
    open: (folder, file, line) => this.goTo({ file: resolve(folder, file), place: { ...at(0), start: null, end: null, line, column: 1 } }),
    changed: () => { this.layOut(this.body.classList.contains("with-side")); this.drawRun(); },
  });
  private palette = new Palette(() => this.groups(), (line) => this.file?.reveal({ ...at(0), start: null, line }));
  private treeSlot = h("div", { class: "side-slot" });
  private outlineSlot = h("div", { class: "side-slot" });
  private side = h("aside", { class: "side" }, split("v", this.treeSlot, this.outlineSlot, 0.5, "side"));
  private main = h("main", {});
  private body = h("div", { class: "body" });
  private configStatus = h("button", { onclick: () => this.go({ view: "settings" }) });
  private dialectStatus = h("button", { "aria-haspopup": "menu", "aria-expanded": "false", onclick: () => this.toggleDialects() });
  private dialectMenu = h("div", { class: "dialect-menu", role: "menu" });
  /** What was detected in the files, by their paths. */
  private detected = new Map<string, DetectedDialect>();
  private note = h("span", { class: "note", role: "status" });
  private indexStatus = h("button", { class: "index-status", onclick: () => this.go({ view: "overview" }) });
  private logEl = h("div", { class: "log mono" });
  private noteTimer = 0;

  constructor(root: HTMLElement) {
    const logo = h("button", { class: "logo", title: t.commands.start, onclick: () => this.go({ view: "start" }) });
    logo.innerHTML = LOGO;
    logo.append("Cobaltite");
    root.append(
      h("header", { class: "bar" }, logo, h("div", { class: "history" }, this.backButton, this.forwardButton), this.crumbs, this.palette.el, this.runButton, this.optionsButton,
        h("button", { title: "Ctrl+O", onclick: () => void this.pickFolder() }, t.openFolder), this.settingsButton),
      this.body,
      h("footer", {}, this.configStatus, this.dialectStatus, this.note, this.indexStatus),
      this.dialectMenu);
    this.dialectMenu.hidden = true;
    this.dialectMenu.addEventListener("keydown", (e) => {
      const items = [...this.dialectMenu.querySelectorAll("button")];
      const at = items.indexOf(document.activeElement as HTMLButtonElement);
      if (e.key === "ArrowDown" || e.key === "ArrowUp") items[(at + (e.key === "ArrowDown" ? 1 : items.length - 1)) % items.length]?.focus();
      else if (e.key === "Escape") {
        this.closeDialects();
        this.dialectStatus.focus();
      } else return;
      e.preventDefault();
    });
    document.addEventListener("pointerdown", (e) => {
      const on = e.target as Node;
      if (!this.dialectMenu.hidden && !this.dialectMenu.contains(on) && !this.dialectStatus.contains(on)) this.closeDialects();
    });
    this.layOut(false);
    this.shortcuts();
    void getCurrentWebview().onDragDropEvent(({ payload }) => {
      document.body.classList.toggle("dropping", payload.type === "enter" || payload.type === "over");
      if (payload.type === "drop" && payload.paths[0]) void this.openPath(payload.paths[0]);
    });
    document.body.dataset.drop = t.dropHint;
  }

  async init(): Promise<void> {
    await api.onIndexProgress(({ entry }) => this.project?.indexed(entry));
    await api.onCallsChecked((found) => this.project?.callsChecked(found));
    await api.onFilesChanged((paths) => void this.project?.refresh(paths));
    // What ran before the page was loaded anew cannot be shown any more.
    void api.stopProgram();
    this.show();
    try {
      const info = await api.backendInfo();
      this.log(`${info.name} ${info.version}`);
      if (info.mock) this.note.textContent = info.name;
    } catch (e) {
      this.log(errorText(e));
    }
    const reopen = sessionStorage.getItem(REOPEN);
    sessionStorage.removeItem(REOPEN);
    if (reopen) await this.openFolder(reopen);
    await api.onStartedAgain(() => void this.openGiven());
    await this.openGiven();
  }

  /** Opens what Cobaltite was started with, also if it was running already. */
  private async openGiven(): Promise<void> {
    const path = await api.startedWith();
    if (path) await this.openPath(path);
  }

  // --- projects ---------------------------------------------------------------

  private async pickFolder(): Promise<void> {
    const root = await open({ directory: true, title: t.openFolder });
    if (typeof root === "string") await this.openFolder(root);
  }

  /** False if the changes to the open project's cobaltite.toml are to be kept, or what runs is to go on. */
  private async mayLeave(): Promise<boolean> {
    if (this.settings?.dirty && !(await ask(t.project.discard, { title: t.projectSettings, kind: "warning" }))) return false;
    return !this.terminal.running || (await ask(t.run.leave, { title: t.run.title, kind: "warning" }));
  }

  private async openFolder(root: string): Promise<boolean> {
    if (!(await this.mayLeave())) return false;
    let opened;
    try {
      opened = await api.openProject(root);
    } catch (e) {
      this.say(errorText(e), true);
      return false;
    }
    this.dropProject();
    const project = new Project(opened.info, opened.error);
    this.project = project;
    project.log = (text) => this.log(text);
    project.onChange = soon(() => this.projectChanged(project), 60);
    project.onStale = (files) => this.filesStale(files);
    this.tree = new FileTree(project, {
      openFile: (file) => this.go({ view: "file", file }),
      openSettings: () => this.go({ view: "settings" }),
      openOverview: () => this.go({ view: "overview" }),
    });
    this.treeSlot.replaceChildren(this.tree.el);
    this.log(`Opened ${root}: ${project.info.files.length} files`);

    const before = prefs.recent.find((r) => samePath(r.root, opened.info.root));
    const plain = before?.plain && opened.info.config_text === null;
    prefs.recent = [{ root: opened.info.root, name: opened.info.name, plain }, ...prefs.recent.filter((r) => r !== before)].slice(0, 12);
    void savePrefs();

    const decide = opened.info.config_text === null && !plain;
    if (!opened.error && !decide) project.start();
    this.past = [];
    this.future = [];
    this.here = { view: opened.error || decide ? "settings" : "overview" };
    this.show();
    this.projectChanged(project);
    return true;
  }

  private dropProject(): void {
    this.terminal.close();
    for (const f of this.files.values()) f.dispose();
    this.files.clear();
    this.project = null;
    this.tree = null;
    this.overview = null;
    this.settings = null;
    this.grammar = null;
  }

  private async closeProject(): Promise<void> {
    if (!this.project || !(await this.mayLeave())) return;
    this.dropProject();
    await api.closeProject();
    this.past = [];
    this.future = [];
    this.here = { view: "start" };
    this.show();
  }

  /** Opens a folder, or a file; with its own project unless it is in the open one. */
  private async openPath(path: string): Promise<void> {
    if (await api.isFolder(path)) {
      await this.openFolder(path);
      return;
    }
    const inProject = this.project && (isBelow(this.project.info.root, path) || this.project.fileAt(path));
    if (inProject || (await this.openFolder(await api.folderOf(path)))) this.go({ view: "file", file: this.project?.fileAt(path)?.path ?? path });
  }

  private projectChanged(project: Project): void {
    if (project !== this.project) return;
    this.tree?.draw();
    if (this.here.view === "overview") this.overview?.update();
    this.settings?.projectChanged();
    if (this.here.view === "file") this.file?.indexChanged();
    this.drawStatus();
  }

  private drawStatus(): void {
    const p = this.project;
    const s = t.status;
    this.configStatus.hidden = this.dialectStatus.hidden = this.indexStatus.hidden = p === null;
    if (!p) return;
    const { source, copybooks } = p.info.config;
    const has = p.info.config_text !== null;
    this.configStatus.className = p.error ? "bad" : "";
    this.configStatus.textContent = p.error ? s.configError
      : p.info.missing_folders.length ? s.missingFolders(p.info.missing_folders.join(", "))
      : [has ? "cobaltite.toml" : s.noConfig, t.project.formats[source.format], source.encoding || "UTF-8",
          copybooks.expand ? s.expanded : s.notExpanded].join(" · ");
    this.drawDialect();
    const busy = p.progress;
    this.indexStatus.textContent = busy ? s.indexing(busy.done, busy.total)
      : p.undecided || p.error ? "" : s.ready(p.programs.length, p.info.files.length - p.programs.length);
  }

  /** What was detected in the file which is shown, if it was. */
  private detectedHere(): DetectedDialect | null {
    return this.here.view === "file" ? this.detected.get(this.here.file) ?? null : null;
  }

  /** The dialect of the settings, of the file which is shown if there is one, and what
   * was detected in it, marked where they differ. */
  private drawDialect(): void {
    const p = this.project;
    if (!p) return;
    const s = t.status;
    const found = this.detectedHere();
    const dialect = found?.configured ?? p.info.config.source.dialect;
    const differs = found !== null && found.fits.length > 0 && !found.fits.includes(dialect);
    this.dialectStatus.className = differs ? "differs" : "";
    this.dialectStatus.textContent = differs ? `${dialectName(dialect)} ≠ ${s.detected(detectedName(found))}` : dialectName(dialect);
    const lines = [p.error ? s.configError : s.dialectHint];
    if (found) lines.push(detectedText(found));
    if (differs) lines.push(s.differs);
    this.dialectStatus.title = lines.join("\n");
  }

  private toggleDialects(): void {
    if (!this.dialectMenu.hidden) return this.closeDialects();
    const p = this.project;
    if (!p) return;
    const s = t.status;
    const found = this.detectedHere();
    const own = p.info.config.source.dialect;
    const items = DIALECTS.map(([d, name]) => {
      const item = h("button", { role: "menuitemradio", "aria-checked": String(d === own), disabled: p.error !== null, onclick: () => void this.switchDialect(d) },
        h("span", {}, name));
      if (found?.fits.includes(d)) item.append(h("span", { class: "dim" }, s.detectedMark));
      return item;
    });
    const notes = [h("p", { class: "dim" }, p.error ? s.configError : s.dialectMenu)];
    if (found) notes.push(h("p", {}, detectedText(found)));
    if (found && found.configured !== own) notes.push(h("p", { class: "bad" }, s.overridden(dialectName(found.configured))));
    this.dialectMenu.replaceChildren(...notes, ...items);
    const box = this.dialectStatus.getBoundingClientRect();
    this.dialectMenu.style.left = `${box.left}px`;
    this.dialectMenu.style.bottom = `${window.innerHeight - box.top + 4}px`;
    this.dialectMenu.hidden = false;
    this.dialectStatus.setAttribute("aria-expanded", "true");
    (items.find((i) => i.getAttribute("aria-checked") === "true") ?? items[0])?.focus();
  }

  private closeDialects(): void {
    this.dialectMenu.hidden = true;
    this.dialectStatus.setAttribute("aria-expanded", "false");
  }

  /** Writes the dialect into cobaltite.toml, as the project settings do; the project is
   * then read again with it, and the file which is shown is parsed again. */
  private async switchDialect(dialect: Dialect): Promise<void> {
    this.closeDialects();
    const project = this.project;
    if (!project || project.error || dialect === project.info.config.source.dialect) return;
    const { config_text, proposal } = project.info;
    const config = structuredClone(project.info.config);
    config.source.dialect = dialect;
    try {
      const text = await api.updateConfig(config_text ?? proposal ?? "", config);
      await api.saveConfig(text);
    } catch (e) {
      return this.say(errorText(e), true);
    }
    this.say(t.status.switched(dialectName(dialect)));
    await this.configSaved(false);
  }

  /** Detects the dialect of a file for the status bar. */
  private async detect(file: string): Promise<void> {
    const project = this.project;
    try {
      const found = await api.detectDialect(file);
      if (project !== this.project) return;
      this.detected.set(file, found);
    } catch (e) {
      this.log(`Could not detect the dialect of ${file}: ${errorText(e)}`);
      return;
    }
    this.drawDialect();
  }

  // --- views ------------------------------------------------------------------

  private get file(): FileView | null {
    return this.here.view === "file" ? this.files.get(this.here.file) ?? null : null;
  }

  /** Where we are, with the cursor. */
  private current(): Location {
    return this.here.view === "file" && this.file ? { ...this.here, place: at(this.file.offset) } : this.here;
  }

  go(to: Location): void {
    const same = to.view === this.here.view && (to.view !== "file" || (this.here.view === "file" && samePath(to.file, this.here.file)));
    if (!same || (to.view === "file" && to.place)) this.remember();
    this.here = to;
    this.show();
  }

  private goTo({ file, place }: At): void {
    this.go({ view: "file", file: this.project?.fileAt(file)?.path ?? file, place });
  }

  private remember(): void {
    this.past.push(this.current());
    if (this.past.length > 200) this.past.shift();
    this.future = [];
    this.drawBar();
  }

  private back(): void {
    const to = this.past.pop();
    if (!to) return;
    this.future.push(this.current());
    this.here = to;
    this.show();
  }

  private forward(): void {
    const to = this.future.pop();
    if (!to) return;
    this.past.push(this.current());
    this.here = to;
    this.show();
  }

  /** With or without the files at the left. */
  private layOut(side: boolean): void {
    const terminal = side && this.terminal.visible;
    const has = (name: string) => this.body.classList.contains(name);
    if (this.body.childElementCount && has("with-side") === side && has("with-terminal") === terminal) return;
    this.body.classList.toggle("with-side", side);
    this.body.classList.toggle("with-terminal", terminal);
    const main = terminal ? split("v", this.main, this.terminal.el, 0.68, "terminal") : this.main;
    this.body.replaceChildren(side ? split("h", this.side, main, 0.19, "body") : main);
  }

  // --- running ----------------------------------------------------------------

  /** The file which would be run: the one which is shown, if it is a program. */
  private get runnable(): string | null {
    const file = this.here.view === "file" ? this.project?.fileAt(this.here.file) : undefined;
    return file?.kind === "program" ? file.path : null;
  }

  private drawRun(): void {
    const { running } = this.terminal;
    this.runButton.hidden = !this.project || (!running && this.runnable === null);
    this.runButton.textContent = running ? `■ ${t.run.stop}` : `▶ ${t.run.run}`;
    this.runButton.title = running ? t.run.stop : t.run.hint;
    this.optionsButton.hidden = !this.project || running || this.runnable === null;
  }

  /** Starts something for the file which is shown, if nothing runs yet. */
  private start(task: (file: string, name: string) => Task): void {
    const file = this.runnable;
    if (file && !this.terminal.running) void this.terminal.run(task(file, basename(file)), this.project!.progress !== null);
  }

  private run(): void {
    this.start((file, name) => ({
      name,
      running: t.run.running(name),
      ended: ({ code }) => t.run.ended(name, code),
      start: (screen) => api.runProgram(file, runOptionsOf(file), screen),
    }));
  }

  private async runWithOptions(): Promise<void> {
    const file = this.runnable;
    if (file && !this.terminal.running && (await chooseRunOptions(this.project!, file, basename(file))) && this.runnable === file) this.run();
  }

  private async translate(): Promise<void> {
    const folder = await open({ directory: true, title: t.java.pick });
    if (typeof folder !== "string") return;
    try {
      if ((await api.hasJava(folder)) && !(await ask(t.java.replace(folder), { title: t.java.title, kind: "warning" }))) return;
    } catch (e) {
      this.say(t.failed(folder, errorText(e)), true);
      return;
    }
    this.start((file, name) => ({
      name,
      running: t.java.running(name),
      ended: ({ code }) => (code === 0 ? t.java.done(name, folder) : t.java.failed(name)),
      start: (screen) => api.translateProgram(file, runOptionsOf(file).also, folder, screen),
    }));
  }

  private async findSql(): Promise<void> {
    const inputs = await pickDescriptions(this.project!.info.root, true);
    if (!inputs.length) return;
    this.start((file, name) => ({
      name,
      running: t.run.running(name),
      ended: ({ code, found }) => (found === null ? t.run.ended(name, code) : t.data.found(name, found, code === 0)),
      start: (screen) => api.findSql(file, runOptionsOf(file).also, inputs, screen),
      done: ({ found }) => {
        // Those it calls can have some as well.
        if (found !== null) for (const f of this.files.values()) f.sqlFound();
      },
    }));
  }

  private runOrStop(): void {
    if (this.terminal.running) this.terminal.stop();
    else this.run();
  }

  private show(): void {
    const move = ++this.moves;
    const to = this.here;
    // Only these make sense without a project.
    if (!this.project && !["start", "grammar", "help", "log"].includes(to.view)) {
      this.here = { view: "start" };
      return this.show();
    }
    this.layOut(this.project !== null && to.view !== "start");
    this.drawBar();
    this.drawDialect();
    if (this.tree) {
      if (to.view === "file") this.tree.reveal(to.file);
      else {
        this.tree.active = to.view;
        this.tree.draw();
      }
    }
    if (to.view !== "file") this.outline(null);
    switch (to.view) {
      case "start":
        return this.main.replaceChildren(this.startPage());
      case "overview":
        this.main.replaceChildren(this.theOverview().el);
        return this.theOverview().draw();
      case "settings":
        this.settings ??= new ProjectSettings(this.project!, {
          saved: () => void this.configSaved(),
          without: () => this.goWithout(),
        });
        return this.main.replaceChildren(this.settings.el);
      case "grammar":
        this.main.replaceChildren((this.grammar ??= new GrammarView()).el);
        return void this.grammar.load();
      case "help": {
        const el = h("article", { class: "markdown" });
        el.innerHTML = marked.parse(help(language), { async: false }) as string;
        return this.main.replaceChildren(h("div", { class: "scroll" }, el));
      }
      case "log":
        return this.main.replaceChildren(h("div", { class: "column" },
          h("div", { class: "tools" }, h("h1", {}, t.log.title), h("button", { class: "plain", onclick: () => clear(this.logEl) }, t.log.clear)), this.logEl));
      case "file":
        return void this.showFile(to.file, to.place, move);
    }
  }

  private outline(view: FileView | null): void {
    this.outlineSlot.replaceChildren(...(view ? [view.outline] : []));
    this.side.classList.toggle("no-outline", view === null);
  }

  private async showFile(file: string, place: Place | undefined, move: number): Promise<void> {
    const project = this.project!;
    let view = this.files.get(file);
    if (!view || view.stale) {
      this.note.textContent = t.status.parsing(basename(file));
      document.body.classList.add("busy");
      try {
        const result = await api.parseFile(file);
        if (project !== this.project) return void api.releaseParse(result.parse_id);
        view = this.files.get(file);
        if (view) view.setResult(result);
        else {
          view = new FileView({
            project,
            showRule: (name) => this.showRule(name),
            open: (f, p) => this.goTo({ file: f, place: p }),
            beforeJump: () => this.remember(),
            findSql: () => void this.findSql(),
          }, result);
        }
        this.log(`Parsed ${file}: ${result.metrics.tokens} tokens, ${result.metrics.coverage.toFixed(1)}% understood, ${result.elapsed_ms} ms`);
        if (!this.detected.has(file)) void this.detect(file);
        this.note.textContent = "";
      } catch (e) {
        this.say(t.failed(basename(file), errorText(e)), true);
        if (move === this.moves) {
          this.outline(null);
          this.main.replaceChildren(h("p", { class: "bad pad" }, t.failed(basename(file), errorText(e))));
        }
        return;
      } finally {
        document.body.classList.remove("busy");
      }
    }
    this.files.delete(file);
    this.files.set(file, view);
    for (const [old, v] of this.files) {
      if (this.files.size <= KEEP) break;
      v.dispose();
      this.files.delete(old);
    }
    if (move !== this.moves) return;
    if (!this.main.contains(view.el)) this.main.replaceChildren(view.el);
    this.outline(view);
    view.indexChanged();
    // Its size is only known once it is drawn.
    requestAnimationFrame(() => {
      if (place) view.reveal(place);
      else view.focus();
    });
  }

  private filesStale(files: string[] | null): void {
    this.grammar = files === null ? null : this.grammar;
    for (const [file, v] of this.files) if (!files || files.some((f) => samePath(f, file))) v.stale = true;
    for (const file of [...this.detected.keys()]) if (!files || files.some((f) => samePath(f, file))) this.detected.delete(file);
    if (this.file?.stale) void this.showFile((this.here as { file: string }).file, undefined, this.moves);
  }

  /** @param leave whether to go to the overview. */
  private async configSaved(leave = true): Promise<void> {
    const project = this.project!;
    const first = project.undecided || project.error !== null;
    await project.refresh(["cobaltite.toml"]);
    const recent = prefs.recent.find((r) => samePath(r.root, project.info.root));
    if (recent) {
      recent.name = project.info.name;
      recent.plain = false;
      void savePrefs();
    }
    if (project !== this.project || project.error) return;
    if (first) project.start();
    if (leave) this.go({ view: "overview" });
  }

  private goWithout(): void {
    const project = this.project!;
    const recent = prefs.recent.find((r) => samePath(r.root, project.info.root));
    if (recent) recent.plain = true;
    void savePrefs();
    project.start();
    this.settings = null;
    this.here = { view: "overview" };
    this.show();
  }

  private theOverview(): Overview {
    return (this.overview ??= new Overview(this.project!, {
      open: (file, place) => (place ? this.goTo(target(file, place)) : this.go({ view: "file", file })),
      openSettings: () => this.go({ view: "settings" }),
      exportCsv: () => void this.exportCsv(),
    }));
  }

  private startPage(): HTMLElement {
    return startPage({
      pickFolder: () => void this.pickFolder(),
      openFolder: (root) => void (this.project && samePath(this.project.info.root, root) ? this.go({ view: "overview" }) : this.openFolder(root)),
      forget: (root) => {
        prefs.recent = prefs.recent.filter((r) => r.root !== root);
        void savePrefs();
        this.show();
      },
      setLanguage: (l) => void this.chooseLanguage(l),
      setTheme: (theme) => this.chooseTheme(theme),
    });
  }

  private async chooseLanguage(l: Language | null): Promise<void> {
    if (!(await this.mayLeave())) return this.show();
    prefs.language = l;
    await savePrefs();
    // Every text is made anew.
    if (this.project) sessionStorage.setItem(REOPEN, this.project.info.root);
    location.reload();
  }

  private chooseTheme(theme: Theme): void {
    prefs.theme = theme;
    applyTheme();
    void savePrefs();
  }

  private toggleCopybooks(): void {
    prefs.copybooks = !prefs.copybooks;
    for (const f of this.files.values()) f.showCopybooks(prefs.copybooks);
    void savePrefs();
  }

  private showRule(name: string): void {
    this.go({ view: "grammar" });
    void this.grammar?.showRule(name);
  }

  // --- the bar ----------------------------------------------------------------

  private drawBar(): void {
    this.backButton.disabled = !this.past.length;
    this.forwardButton.disabled = !this.future.length;
    this.settingsButton.hidden = !this.project;
    this.drawRun();
    const to = this.here;
    const names: Record<Exclude<Location["view"], "file">, string> = {
      start: "", overview: "", settings: "cobaltite.toml", grammar: t.grammar.title, help: t.commands.help, log: t.log.title,
    };
    const name = to.view === "file" ? basename(to.file) : names[to.view];
    this.crumbs.replaceChildren(
      ...(this.project ? [h("button", { onclick: () => this.go({ view: "overview" }) }, this.project.info.name)] : []),
      ...(name ? [...(this.project ? [h("span", {}, "/")] : []), h("strong", { title: to.view === "file" ? to.file : null }, name)] : []));
    const title = [name, this.project?.info.name, "Cobaltite"].filter(Boolean).join(" - ");
    void getCurrentWindow().setTitle(title);
    this.drawStatus();
  }

  /** What the box at the top finds. */
  private groups(): Group[] {
    const p = this.project;
    const out: Group[] = [];
    const view = this.file;
    if (view) {
      out.push({ title: t.search.names, entries: view.definitions().map((d) => {
        const [name, ...of] = d.name.split(" OF ");
        return { text: name, detail: of.join(" OF "), run: () => this.goTo(target(view.result.file, d.place)) };
      }) });
    }
    if (p) {
      out.push({ title: t.search.files, entries: p.info.files.map((f) =>
        ({ text: basename(f.path), detail: f.relative ?? f.path, run: () => this.go({ view: "file", file: f.path }) })) });
      out.push({ title: t.search.programs, entries: [...p.index.values()].flatMap((e) => e.programs.map((x) =>
        ({ text: programLabel(x), detail: e.row.name, run: () => this.goTo(target(e.row.file, x.place)) }))) });
    }
    out.push({ title: t.commands.group, entries: this.commands() });
    return out;
  }

  private commands(): Entry[] {
    const c = t.commands;
    const out: Entry[] = [];
    const add = (when: unknown, text: string, run: () => void, detail?: string) => { if (when) out.push({ text, run, detail }); };
    const p = this.project;
    const f = this.file;
    add(this.runnable && !this.terminal.running, t.run.command(basename(this.runnable ?? "")), () => this.run(), "F9");
    add(this.runnable && !this.terminal.running, t.run.optionsCommand, () => void this.runWithOptions());
    add(this.runnable && !this.terminal.running, t.java.command, () => void this.translate());
    add(this.runnable && !this.terminal.running, t.data.executeCommand, () => void this.findSql());
    add(this.terminal.running, t.run.stop, () => this.terminal.stop());
    add(p && this.here.view !== "start" && !this.terminal.visible, t.run.show, () => this.terminal.show());
    add(f, c.xpath, () => f!.show("xpath"), "Ctrl+K");
    add(f, c.layout, () => f!.show("layout"));
    add(f, c.flow, () => f!.show("flow"));
    add(f, c.data, () => f!.show("data"));
    add(f, c.tree, () => f!.show("tree"));
    add(p, prefs.copybooks ? c.hideCopybooks : c.showCopybooks, () => this.toggleCopybooks());
    add(f?.result.tree, c.exportXml, () => void this.exportXml());
    add(p, c.overview, () => this.go({ view: "overview" }));
    add(p && !p.undecided, c.reindex, () => p!.again());
    add(p?.index.size, c.exportCsv, () => void this.exportCsv());
    add(p, t.projectSettings, () => this.go({ view: "settings" }));
    add(true, t.openFolder, () => void this.pickFolder(), "Ctrl+O");
    add(p, c.closeProject, () => void this.closeProject());
    add(true, c.start, () => this.go({ view: "start" }));
    add(true, c.grammar, () => this.go({ view: "grammar" }));
    add(true, c.help, () => this.go({ view: "help" }), "F1");
    add(true, c.log, () => this.go({ view: "log" }));
    for (const [id, m] of Object.entries(LANGUAGES)) {
      add(id !== language, c.language(m.languageName), () => void this.chooseLanguage(id as Language));
    }
    for (const theme of ["system", "light", "dark"] as Theme[]) {
      add(theme !== prefs.theme, c.theme(t.start[theme]), () => this.chooseTheme(theme));
    }
    return out;
  }

  private shortcuts(): void {
    window.addEventListener("keydown", (e) => {
      const mod = e.ctrlKey || e.metaKey;
      const k = e.key.toLowerCase();
      if (mod && k === "p") this.palette.open();
      else if (mod && k === "o") void this.pickFolder();
      else if (mod && k === "k") this.file?.show("xpath");
      else if (e.altKey && k === "arrowleft") this.back();
      else if (e.altKey && k === "arrowright") this.forward();
      else if (k === "f9") this.run();
      else if (k === "f1") this.go({ view: "help" });
      // The web view would load the page anew.
      else if (k === "f5" || (mod && k === "r")) {
        const f = this.file;
        if (f) this.filesStale([f.result.file]);
        else if (this.project && !this.project.undecided) this.project.again();
      } else return;
      e.preventDefault();
    });
    // The buttons of a mouse for going back and forward.
    window.addEventListener("mouseup", (e) => {
      if (e.button === 3) this.back();
      else if (e.button === 4) this.forward();
    });
  }

  // --- export, messages ---------------------------------------------------------

  private async write(defaultPath: string, extension: string, contents: () => string): Promise<void> {
    const path = await save({ defaultPath, filters: [{ name: extension.toUpperCase(), extensions: [extension] }] });
    if (!path) return;
    try {
      await api.writeTextFile(path, contents());
      this.say(t.status.exported(path));
    } catch (e) {
      this.say(t.failed(path, errorText(e)), true);
    }
  }

  private async exportCsv(): Promise<void> {
    const overview = this.theOverview();
    await this.write(`${this.project!.info.name}.csv`, "csv", () => overview.toCsv());
  }

  private async exportXml(): Promise<void> {
    const f = this.file;
    if (f) await this.write(`${f.result.name}.xml`, "xml", () => f.toXml());
  }

  private log(text: string): void {
    this.logEl.append(h("div", {}, h("span", { class: "dim" }, new Date().toLocaleTimeString()), ` ${text}`));
  }

  /** Shows a message at the bottom for a while. */
  private say(text: string, bad = false): void {
    this.log(text);
    this.note.textContent = text;
    this.note.classList.toggle("bad", bad);
    clearTimeout(this.noteTimer);
    this.noteTimer = window.setTimeout(() => {
      this.note.textContent = "";
      this.note.classList.remove("bad");
    }, 10000);
  }
}

async function run(): Promise<void> {
  try {
    await loadPrefs();
  } catch (e) {
    console.error(e);
  }
  setLanguage(prefs.language);
  applyTheme();
  await new App(document.getElementById("app")!).init();
}

void run();
