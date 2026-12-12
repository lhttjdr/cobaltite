// What the names in a file stand for: go to definition, references, record
// layouts and problems (koopa-semantics, through `api.semantics`).
import { api, errorText, type DefinitionInfo, type Dialect, type LayoutRow, type Place, type ParseResult, type Semantics } from "./api";
import { clear, h } from "./dom";
import { basename, messagesTable, selectRow } from "./tables";

export interface SemanticsHost {
  selectChars(start: number, end: number): void;
  goToLine(line: number): void;
  openAt(path: string, line: number): void;
  /** Highlights char ranges. */
  highlight(ranges: { start: number; end: number }[]): void;
  showPanel(id: "check" | "layout" | "references"): void;
  setCheckTitle(title: string): void;
}

/** Whether a place has text of its own in the file (see `Place`). */
const inText = (p: Place): p is Place & { start: number; end: number } =>
  p.start !== null && p.end !== null && p.end > p.start;

export class SemanticsPanels {
  readonly check = h("div", { class: "table-wrap" });
  readonly layout = h("div", { class: "layout-panel" });
  readonly references = h("div", { class: "layout-panel" });
  private filter = h("input", { type: "search", placeholder: "Filter items", spellcheck: "false" });
  private rows = h("div", { class: "table-wrap" });

  private result!: ParseResult;
  private lines: string[] = [];
  private data: Semantics | null = null;
  /** Counts analyses, to drop the answer of one which was overtaken. */
  private latest = 0;
  private layoutVisible = false;
  private layoutDrawn = false;

  constructor(private host: SemanticsHost) {
    this.filter.addEventListener("input", () => this.drawLayout());
    this.layout.append(h("div", { class: "xpath-form" }, this.filter,
      h("span", { class: "muted" }, "Offsets and lengths in bytes. ~ varies with an OCCURS DEPENDING ON, ? cannot be told.")), this.rows);
    this.hint();
  }

  /** Analyses a (newly parsed) file. */
  async load(result: ParseResult, dialect: Dialect): Promise<void> {
    const current = ++this.latest;
    this.result = result;
    this.lines = result.text.split(/\r\n|\r|\n/);
    this.data = null;
    this.layoutDrawn = false;
    clear(this.check);
    clear(this.rows);
    this.hint();
    this.host.setCheckTitle("Check");
    try {
      const data = await api.semantics(result.parse_id, dialect);
      if (this.latest !== current) return;
      this.data = data;
      const errors = data.messages.filter((m) => m.severity === "error").length;
      this.host.setCheckTitle(`Check (${errors}/${data.messages.length - errors})`);
      this.check.append(data.messages.length
        ? messagesTable(data.messages, (m) => this.goTo(m))
        : h("div", { class: "muted pad" }, "No problems with names or data descriptions."));
      if (this.layoutVisible) this.showLayout();
    } catch (e) {
      if (this.latest !== current) return;
      this.check.append(h("div", { class: "muted pad" }, errorText(e)));
    }
  }

  // --- names ------------------------------------------------------------------

  private hint(): void {
    clear(this.references);
    this.references.append(h("div", { class: "muted pad" },
      "Put the cursor on a name and press Shift+F12 to list its uses, or F12 (Ctrl+click) to go to its definition."));
  }

  /** The definitions (indices) of the name at a char offset; null if there is no name. */
  private definitionsAt(offset: number): number[] | null {
    const s = this.data;
    if (!s) return null;
    const at = (p: Place) => inText(p) && p.start <= offset && offset <= p.end;
    const use = s.uses.find((u) => at(u.place));
    if (use) return use.definitions;
    const d = s.definitions.findIndex((d) => at(d.place));
    return d >= 0 ? [d] : null;
  }

  definitionInfo(offset: number): DefinitionInfo | null {
    const found = this.definitionsAt(offset);
    return found?.length === 1 ? this.data!.definitions[found[0]] : null;
  }

  goToDefinition(offset: number): void {
    const found = this.definitionsAt(offset);
    if (found?.length === 1) this.goTo(this.data!.definitions[found[0]].place);
    else if (found) this.showReferences(offset);
  }

  showReferences(offset: number): void {
    const found = this.definitionsAt(offset);
    if (!found) return;
    const s = this.data!;
    clear(this.references);
    if (found.length !== 1) {
      this.references.append(h("div", { class: "pad" }, found.length
        ? "This name is ambiguous. It can stand for:"
        : "No definition found: the name is built-in or undefined, or its copybook is missing."));
      if (found.length) this.references.append(this.placesTable(found.map((d) => ({ what: `${s.definitions[d].name} ${describe(s.definitions[d])}`, place: s.definitions[d].place }))));
      this.host.highlight([]);
    } else {
      const d = s.definitions[found[0]];
      const uses = s.uses.filter((u) => u.definitions.includes(found[0]));
      this.references.append(
        h("div", { class: "pad" }, h("b", {}, d.name), ` ${describe(d)} — ${uses.length} ${uses.length === 1 ? "use" : "uses"}`),
        this.placesTable([{ what: "definition", place: d.place },
          ...uses.map((u) => ({ what: u.definitions.length > 1 ? "ambiguous use" : "use", place: u.place }))]));
      this.host.highlight([d.place, ...uses.map((u) => u.place)].filter(inText));
    }
    this.host.showPanel("references");
  }

  private placesTable(places: { what: string; place: Place }[]): HTMLElement {
    return h("div", { class: "table-wrap" }, h("table", { class: "grid" },
      h("thead", {}, h("tr", {}, ["Line", "", "Text", "Resource"].map((c) => h("th", {}, c)))),
      h("tbody", {}, places.map(({ what, place }) => {
        const own = place.resource === this.result.file;
        return this.row(place,
          h("td", { class: "num" }, place.line?.toString() ?? "-"),
          h("td", {}, what),
          h("td", { class: "mono" }, own && place.line ? (this.lines[place.line - 1] ?? "").trim() : ""),
          h("td", {}, basename(place.resource ?? "")));
      }))));
  }

  private row(place: Place, ...cells: HTMLElement[]): HTMLElement {
    const tr = h("tr", {}, ...cells);
    tr.addEventListener("click", () => { selectRow(tr); this.goTo(place); });
    return tr;
  }

  private goTo(p: Place): void {
    if (inText(p)) this.host.selectChars(p.start, p.end);
    else if (p.line === null) return;
    else if (p.resource && p.resource !== this.result.file) this.host.openAt(p.resource, p.line);
    else this.host.goToLine(p.line);
  }

  // --- layouts ----------------------------------------------------------------

  /** Draws the layouts when their panel is first looked at: they can be long. */
  showLayout(): void {
    this.layoutVisible = true;
    if (!this.layoutDrawn && this.data) this.drawLayout();
  }

  private drawLayout(): void {
    if (!this.data) return;
    this.layoutDrawn = true;
    const filter = this.filter.value.trim().toLowerCase();
    const several = this.data.layouts.length > 1;
    const body = h("tbody");
    for (const p of this.data.layouts) {
      const rows = p.rows.filter((r) => r.name.toLowerCase().includes(filter));
      if (!rows.length) continue;
      if (several) body.append(h("tr", {}, h("th", { colspan: 5 }, `Program ${p.program}`)));
      body.append(...rows.map((r) => this.layoutRow(r)));
    }
    clear(this.rows);
    this.rows.append(body.childElementCount
      ? h("table", { class: "grid layout-table" },
          h("thead", {}, h("tr", {}, ["Offset", "Length", "Occurs", "Item", "Clauses"].map((c) => h("th", {}, c)))), body)
      : h("div", { class: "muted pad" }, filter ? "No matches." : "No data items."));
  }

  private layoutRow(r: LayoutRow): HTMLElement {
    const item = h("td", { class: "mono" }, `${String(r.level).padStart(2, "0")} ${r.name}`);
    item.style.paddingLeft = `${8 + r.depth * 16}px`;
    return this.row(r.place,
      h("td", { class: "num" }, r.offset === null ? "?" : `${r.offset}${r.moves ? "~" : ""}`),
      h("td", { class: "num" }, r.size?.toString() ?? "?"),
      h("td", { class: "num" }, r.occurs?.toString() ?? ""),
      item,
      h("td", { class: "mono" }, r.clauses));
  }
}

/** Kind, clauses and layout of a definition, on one line. */
export function describe(d: DefinitionInfo): string {
  return [d.kind, d.detail, d.layout].filter(Boolean).join(", ");
}
