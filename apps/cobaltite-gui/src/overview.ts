// All programs of the project: what was found in them, and what is wrong.
import type { FileIndex, Message, Place } from "./api";
import { h, soon } from "./dom";
import { fileMap } from "./filemap";
import { messagePlace } from "./fileview";
import { backendText, t } from "./i18n";
import { basename } from "./paths";
import { marks, messagesOf, problemsOf, type Project } from "./project";

export interface OverviewHost {
  open(file: string, place?: Place): void;
  openSettings(): void;
  exportCsv(): void;
}

type Filter = "all" | "problems" | "skipped";

interface Column {
  id: string;
  title: string;
  value: (e: FileIndex) => number | string;
  /** Sorted from high to low at first. */
  down?: boolean;
}

/** Rows drawn at a time: there can be thousands. */
const PAGE = 300;

const FILTERS: Record<Filter, (e: FileIndex) => boolean> = {
  all: () => true,
  problems: (e) => problemsOf(e).length > 0 || !ok(e),
  skipped: (e) => e.skipped.length > 0,
};

/** Whether the file could be read and parsed to its end. */
const ok = (e: FileIndex): boolean => e.row.status !== "error";

export class Overview {
  readonly el = h("div", { class: "overview" });
  private filter: Filter = "all";
  private sort = "problems";
  private up = false;
  private shown = PAGE;
  private selected: string | null = null;
  /** Draws now and then while the index grows. */
  readonly update = soon(() => this.draw(), 200);

  constructor(private project: Project, private host: OverviewHost) {
    this.draw();
  }

  private columns(): Column[] {
    const o = t.overview;
    return [
      { id: "file", title: o.file, value: (e) => e.row.name.toLowerCase() },
      { id: "understood", title: o.understood, value: (e) => e.row.metrics.coverage },
      { id: "problems", title: o.problemCount, value: (e) => problemsOf(e).length, down: true },
      { id: "lines", title: o.lineCount, value: (e) => e.lines, down: true },
      ...this.project.info.config.column.map((c, i) => ({ id: `custom${i}`, title: c.title, value: (e: FileIndex) => e.row.custom[i] ?? "" })),
    ];
  }

  private sorted(): FileIndex[] {
    const column = this.columns().find((c) => c.id === this.sort) ?? this.columns()[0];
    const rows = [...this.project.index.values()].filter(FILTERS[this.filter]);
    const compare = (a: number | string, b: number | string) =>
      typeof a === "number" && typeof b === "number" ? a - b : String(a).localeCompare(String(b), undefined, { numeric: true });
    return rows.sort((a, b) =>
      (this.up ? 1 : -1) * compare(column.value(a), column.value(b)) || a.row.name.localeCompare(b.row.name) || a.row.file.localeCompare(b.row.file));
  }

  draw(): void {
    const scroll = [".overview-main", ".overview-side"].map((s) => this.el.querySelector(s)?.scrollTop ?? 0);
    this.el.replaceChildren(
      h("div", { class: "overview-main" }, this.heading(), this.filters(), this.table()),
      h("aside", { class: "overview-side" }, this.selection(), this.skipped(), this.missing()),
    );
    [".overview-main", ".overview-side"].forEach((s, i) => { this.el.querySelector(s)!.scrollTop = scroll[i]; });
  }

  private heading(): HTMLElement {
    const o = t.overview;
    const p = this.project;
    const total = p.programs.length;
    const all = [...p.index.values()];
    const bad = all.filter(FILTERS.problems).length;
    const busy = p.progress;
    const title = busy ? o.indexing(busy.done, busy.total) : !total ? o.noPrograms : bad ? o.problems(bad, total) : o.noProblems(total);
    const failed = all.filter((e) => !ok(e)).length;
    const about = busy ? o.indexingHint : !total ? o.noProgramsHint : [failed ? o.failed(failed) : "", o.hint].filter(Boolean).join(" ");
    const bar = h("div", { class: "progress" }, h("span"));
    if (busy) (bar.firstElementChild as HTMLElement).style.width = `${(busy.done / busy.total) * 100}%`;
    return h("header", {},
      h("div", { class: "title" }, h("div", {}, h("h1", {}, title), h("p", { class: "dim" }, about)),
        h("div", { class: "buttons" },
          h("button", { class: "plain", disabled: !all.length, onclick: () => this.host.exportCsv() }, o.exportCsv),
          h("button", { class: "primary", disabled: busy !== null || !total, onclick: () => p.again() }, o.again))),
      busy ? bar : null);
  }

  private filters(): HTMLElement {
    const o = t.overview;
    const all = [...this.project.index.values()];
    const button = (id: Filter, title: string) =>
      h("button", { class: "plain", "aria-pressed": String(this.filter === id), onclick: () => { this.filter = id; this.shown = PAGE; this.draw(); } },
        `${title} ${all.filter(FILTERS[id]).length}`);
    const key = (kind: string, text: string) => h("span", {}, h("span", { class: `key ${kind}` }), text);
    return h("div", { class: "filters" },
      button("all", o.all), button("problems", o.withProblems), button("skipped", o.withSkipped),
      h("div", { class: "legend dim" }, key("", o.legendUnderstood), key("skipped", o.legendSkipped), key("warning", t.file.warning), key("problem", t.file.error)));
  }

  private table(): HTMLElement {
    const rows = this.sorted();
    const columns = this.columns();
    const custom = columns.slice(4);
    const head = (c: Column, cls = "") => h("th", { class: cls, "aria-sort": this.sort === c.id ? (this.up ? "ascending" : "descending") : null },
      h("button", { onclick: () => {
        this.up = this.sort === c.id ? !this.up : !c.down;
        this.sort = c.id;
        this.draw();
      } }, `${c.title}${this.sort === c.id ? (this.up ? " ↑" : " ↓") : ""}`));
    const body = rows.slice(0, this.shown).map((e) => {
      const r = e.row;
      const n = problemsOf(e).length;
      const tr = h("tr", { class: r.file === this.selected ? "selected" : "", tabindex: 0 },
        h("td", {}, h("span", { class: "mono" }, r.name), h("span", { class: "dim path" }, folderOf(this.project.display(r.file)))),
        h("td", { class: "map" }, fileMap(marks(e.lines, r.file, e.skipped, problemsOf(e)), false, (line) =>
          this.host.open(r.file, { start: null, end: null, line, column: null, resource: r.file }))),
        h("td", { class: "num" }, `${r.metrics.coverage.toFixed(1)}%`),
        h("td", { class: n ? "num bad" : "num dim" }, n ? String(n) : t.overview.none),
        h("td", { class: "num" }, String(e.lines)),
        custom.map((c) => h("td", { class: "mono custom" }, String(c.value(e)))));
      tr.addEventListener("click", () => { this.selected = r.file; this.draw(); });
      tr.addEventListener("dblclick", () => this.host.open(r.file));
      tr.addEventListener("keydown", (k) => { if (k.key === "Enter") this.host.open(r.file); });
      return tr;
    });
    return h("div", {},
      rows.length ? h("table", { class: "programs" },
        h("thead", {}, h("tr", {}, head(columns[0]), h("th", {}, t.overview.map), head(columns[1], "num"), head(columns[2], "num"), head(columns[3], "num"), custom.map((c) => head(c)))),
        h("tbody", {}, body)) : null,
      rows.length > this.shown
        ? h("button", { class: "plain more", onclick: () => { this.shown += PAGE; this.draw(); } }, t.overview.more(Math.min(PAGE, rows.length - this.shown)))
        : null);
  }

  private selection(): HTMLElement {
    const o = t.overview;
    const e = this.selected ? this.project.index.get(this.selected) : undefined;
    if (!e) return h("section", {}, h("p", { class: "hint" }, o.select));
    const r = e.row;
    const items = [
      ...messagesOf(e).map((m: Message) => ({ place: messagePlace(m), token: m.token_text ?? "", cls: m.severity === "error" ? "bad" : "", text: backendText(m.text) })),
      ...e.skipped.map((s) => ({ place: s.place, token: s.within, cls: "skip", text: t.file.skippedText(s.words, s.within) })),
    ].sort((a, b) => (a.place.line ?? 0) - (b.place.line ?? 0));
    return h("section", {},
      h("h2", { class: "mono" }, r.name),
      h("p", { class: "dim" }, o.summary(e.lines, r.metrics.coverage.toFixed(1))),
      items.length ? h("div", { class: "findings" }, items.slice(0, 50).map((i) =>
        h("button", { onclick: () => this.host.open(r.file, i.place) },
          h("span", { class: "dim" }, i.place.line === null ? "" : t.line(i.place.line)),
          h("span", {}, i.token ? h("span", { class: `mono ${i.cls}` }, i.token) : null, h("span", { class: "text" }, i.text))))) : h("p", {}, o.nothing),
      items.length > 50 ? h("p", { class: "hint" }, `+ ${items.length - 50}`) : null,
      h("button", { class: "primary", onclick: () => this.host.open(r.file) }, o.openFile));
  }

  private skipped(): HTMLElement | null {
    const tally = this.project.skippedTally();
    if (!tally.length) return null;
    const o = t.overview;
    const most = tally[0].words;
    return h("section", {}, h("h2", {}, o.skippedTitle), h("p", { class: "hint" }, o.skippedHint),
      h("div", { class: "tally" }, tally.slice(0, 12).map((k) => {
        const bar = h("span", { class: "bar" });
        bar.style.width = `${(k.words / most) * 100}%`;
        return h("button", { onclick: () => this.host.open(k.example.file, k.example.place) },
          h("span", { class: "mono" }, k.within), h("span", { class: "dim" }, o.skippedIn(k.words, k.files)), bar);
      })));
  }

  private missing(): HTMLElement | null {
    const missing = this.project.missingCopybooks();
    if (!missing.length) return null;
    const o = t.overview;
    const precompiler = this.project.info.config.source.sql === "none" && missing.some((m) => /^((SQL|ORA)CA5?|SQLDA(64)?|SQLCSNA(64)?)$/.test(m.name));
    return h("section", {}, h("h2", {}, o.missingTitle), h("p", { class: "hint" }, o.missingHint),
      precompiler ? h("p", { class: "hint" }, o.missingSql) : null,
      h("div", { class: "missing" }, missing.slice(0, 30).map((m) =>
        h("button", { onclick: () => this.host.open(m.at[0].file, m.at[0].place) },
          h("span", { class: "mono bad" }, m.name),
          h("span", { class: "dim" }, m.at.length > 1 ? t.inspector.usedBy(new Set(m.at.map((a) => a.file)).size)
            : `${basename(m.at[0].file)} ${m.at[0].place.line ?? ""}`)))),
      missing.length > 30 ? h("p", { class: "hint" }, `+ ${missing.length - 30}`) : null,
      h("button", { class: "plain", onclick: () => this.host.openSettings() }, o.editFolders));
  }

  /** For other programs to read, so the same in every language. */
  toCsv(): string {
    const custom = this.project.info.config.column;
    const quote = (v: unknown) => {
      const s = String(v ?? "");
      return /[",\n\r]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
    };
    const head = ["File", "Status", "Errors", "Warnings", "Understood %", "Skipped words", "Tokens", "Lines", "Lines with code", "Lines with comments", "Time (ms)"];
    const lines = [[...head, ...custom.map((c) => c.title)]];
    for (const e of this.sorted()) {
      const { row: r } = e;
      const of = (severity: string) => problemsOf(e).filter((m) => m.severity === severity).length;
      lines.push([this.project.display(r.file), r.status, of("error"), of("warning"), r.metrics.coverage.toFixed(1),
        e.skipped.reduce((n, s) => n + s.words, 0), r.metrics.tokens, e.lines, r.metrics.sloc, r.metrics.cloc, r.elapsed_ms,
        ...custom.map((_, i) => r.custom[i])].map(String).map((v) => (v === "null" ? "" : v)));
    }
    return lines.map((l) => l.map(quote).join(",")).join("\r\n") + "\r\n";
  }
}

const folderOf = (p: string): string => p.split("/").slice(0, -1).join("/");
