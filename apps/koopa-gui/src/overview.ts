// Batch "parsing overview" (Java `Overview` + `BatchResults`): one row per
// parsed file, with fixed metric columns plus user-defined XPath columns.
import { api, errorText, type BatchRow, type ParserSettings } from "./api";
import { clear, h } from "./dom";
import { messagesTable, selectRow } from "./fileview";
import { split } from "./split";
import type { Message } from "./api";

interface Column {
  title: string;
  value: (r: BatchRow) => string | number;
  cls?: string;
}

export interface OverviewHost {
  openFile(path: string, message?: Message): void;
  log(text: string): void;
  onBusyChanged(): void;
}

export class Overview {
  readonly el: HTMLElement;
  rows: BatchRow[] = [];
  parsing = false;
  private customTitles: string[] = [];
  private sortCol = -1;
  private sortAsc = true;
  private selected: BatchRow | null = null;
  private tableWrap = h("div", { class: "table-wrap" });
  private detailsWrap = h("div", { class: "table-wrap" });
  private progressBar = h("progress", { max: 1, value: 0 });
  private progressText = h("span", { class: "progress-text" }, "no parsing in progress");

  constructor(private host: OverviewHost) {
    const top = h("div", { class: "overview-top" }, this.tableWrap);
    const details = h("div", { class: "overview-details" }, h("div", { class: "panel-title" }, "Messages of the selected file (click to open)"), this.detailsWrap);
    this.el = h("div", { class: "overview" },
      split("v", top, details, 0.75),
      h("div", { class: "progress" }, this.progressBar, this.progressText),
    );
    this.render();
  }

  private columns(): Column[] {
    const cols: Column[] = [
      { title: "Status", value: (r) => r.status, cls: "status" },
      { title: "Errors", value: (r) => r.errors, cls: "num" },
      { title: "Warnings", value: (r) => r.warnings, cls: "num" },
      { title: "Tokens", value: (r) => r.metrics.tokens, cls: "num" },
      { title: "Coverage", value: (r) => Number(r.metrics.coverage.toFixed(1)), cls: "num" },
      { title: "LOC", value: (r) => r.metrics.loc, cls: "num" },
      { title: "SLOC", value: (r) => r.metrics.sloc, cls: "num" },
      { title: "CLOC", value: (r) => r.metrics.cloc, cls: "num" },
      { title: "File", value: (r) => r.name },
      { title: "Path", value: (r) => r.dir, cls: "path" },
      { title: "Time (ms)", value: (r) => r.elapsed_ms, cls: "num" },
    ];
    this.customTitles.forEach((title, i) => cols.push({ title, value: (r) => r.custom[i] ?? "", cls: "mono" }));
    return cols;
  }

  async walkAndParse(path: string, settings: ParserSettings): Promise<void> {
    if (this.parsing) return;
    this.parsing = true;
    this.customTitles = settings.custom_columns.map((c) => c.title);
    this.host.onBusyChanged();
    let ok = 0, warn = 0, err = 0;
    this.progressBar.removeAttribute("value"); // indeterminate while listing
    this.progressText.textContent = `Scanning ${path}...`;
    const unlisten = await api.onBatchProgress((p) => {
      if (p.row.status === "ok") ok++;
      else if (p.row.status === "warning") warn++;
      else err++;
      this.progressBar.max = p.total;
      this.progressBar.value = p.done;
      this.progressText.textContent = `Parsing: ${ok} ok, ${warn} with warnings, ${err} in error (${p.done}/${p.total})`;
      this.addRow(p.row);
    });
    try {
      const s = await api.batchParse(path, settings);
      const what = s.cancelled ? "Parsing aborted" : "Parsing done";
      this.progressText.textContent = `${what}: ${s.ok} ok, ${s.warnings} with warnings, ${s.errors} in error (${s.elapsed_ms} ms)`;
      this.host.log(`${what} for ${path}: ${s.total} files, ${s.ok} ok, ${s.warnings} warnings, ${s.errors} errors`);
    } catch (e) {
      this.progressText.textContent = `Batch failed: ${errorText(e)}`;
      this.host.log(`Batch failed: ${errorText(e)}`);
    } finally {
      unlisten();
      if (!this.progressBar.hasAttribute("value")) this.progressBar.value = 0;
      this.parsing = false;
      this.host.onBusyChanged();
    }
  }

  quitParsing(): void {
    if (this.parsing) void api.cancelBatch();
  }

  /** Adds or replaces (same file) a row. Also used for files opened singly. */
  addRow(row: BatchRow): void {
    const i = this.rows.findIndex((r) => r.file === row.file);
    if (i >= 0) this.rows[i] = row;
    else this.rows.push(row);
    this.scheduleRender();
  }

  clear(): void {
    this.rows = [];
    this.selected = null;
    this.render();
    this.host.onBusyChanged();
  }

  toCsv(): string {
    const cols = this.columns();
    const q = (v: string | number) => {
      const s = String(v);
      return /[",\n\r]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
    };
    const lines = [cols.map((c) => q(c.title)).join(",")];
    for (const r of this.rows) lines.push(cols.map((c) => q(c.value(r))).join(","));
    return lines.join("\r\n") + "\r\n";
  }

  private renderPending = false;
  private scheduleRender(): void {
    if (this.renderPending) return;
    this.renderPending = true;
    requestAnimationFrame(() => {
      this.renderPending = false;
      this.render();
    });
  }

  private render(): void {
    const cols = this.columns();
    let rows = this.rows;
    if (this.sortCol >= 0 && this.sortCol < cols.length) {
      const v = cols[this.sortCol].value;
      rows = [...rows].sort((a, b) => {
        const x = v(a), y = v(b);
        const c = typeof x === "number" && typeof y === "number" ? x - y : String(x).localeCompare(String(y));
        return this.sortAsc ? c : -c;
      });
    }
    clear(this.tableWrap);
    if (!rows.length) {
      this.tableWrap.append(h("div", { class: "empty-hint" },
        h("p", {}, "No results yet."),
        h("p", {}, "Use “Parse folder…” to batch-parse a directory, or “Open file…” to inspect a single file.")));
      clear(this.detailsWrap);
      return;
    }
    const head = h("tr", {}, cols.map((c, i) => {
      const th = h("th", { class: "sortable" }, c.title + (i === this.sortCol ? (this.sortAsc ? " ▲" : " ▼") : ""));
      th.addEventListener("click", () => {
        if (this.sortCol === i) this.sortAsc = !this.sortAsc;
        else { this.sortCol = i; this.sortAsc = true; }
        this.render();
      });
      return th;
    }));
    const body = h("tbody", {}, rows.map((r) => {
      const tr = h("tr", { class: r === this.selected ? "selected" : "" }, cols.map((c) => {
        const v = c.value(r);
        return c.cls === "status"
          ? h("td", {}, h("span", { class: `badge ${r.status}` }, String(v)))
          : h("td", { class: c.cls ?? "" }, String(v));
      }));
      tr.addEventListener("click", () => { selectRow(tr); this.select(r); });
      tr.addEventListener("dblclick", () => this.host.openFile(r.file));
      return tr;
    }));
    this.tableWrap.append(h("table", { class: "grid striped" }, h("thead", {}, head), body));
    if (this.selected && !this.rows.includes(this.selected)) this.selected = null;
    this.renderDetails();
  }

  private select(r: BatchRow): void {
    this.selected = r;
    this.renderDetails();
  }

  private renderDetails(): void {
    clear(this.detailsWrap);
    const r = this.selected;
    if (!r) return;
    this.detailsWrap.append(messagesTable(r.messages, (m) => this.host.openFile(r.file, m)));
  }
}
