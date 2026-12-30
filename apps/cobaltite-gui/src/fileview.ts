// A file: its source, the panels below (problems, layout, XPath), the
// inspector beside it, and its outline, which the window shows at the left.
import type { EditorView } from "@codemirror/view";
import { api, errorText, type DefinitionInfo, type LayoutRow, type Message, type OutlineItem, type ParseResult, type Place, type QueryHit, type Semantics, type SkippedEntry, type TreeNode } from "./api";
import { areaAt } from "./columns";
import { clear, escapeXml, h, Tabs } from "./dom";
import { createSourceView, loadDocument, revealLine, revealRange, showHits, showMessages, showSelectedNode, showUses } from "./editor";
import { clearPicked, showExpansions } from "./expansions";
import { fileMap } from "./filemap";
import { DataView } from "./dataview";
import { FlowView } from "./flowview";
import { backendText, t } from "./i18n";
import { Inspector, inText } from "./inspector";
import { makeOffsetMap, type OffsetMap } from "./offsets";
import { basename, samePath } from "./paths";
import { isProblem, marks, target, type Project } from "./project";
import { prefs } from "./prefs";
import { split } from "./split";

export interface FileHost {
  project: Project;
  showRule(name: string): void;
  /** Executes the program to find its dynamic SQL. */
  findSql(): void;
  /** Opens another file at a place. */
  open(file: string, place: Place): void;
  /** Called before the cursor jumps, so that one can go back. */
  beforeJump(): void;
}

export const messagePlace = (m: Message): Place =>
  ({ start: m.start, end: m.end, line: m.line, column: m.column, resource: m.resource });

export class FileView {
  readonly el: HTMLElement;
  readonly outline = h("section", { class: "outline" });
  result!: ParseResult;
  semantics: Semantics | null = null;
  /** `Project.checks` when the flows were worked out. */
  private checks = 0;
  /** The file or its settings changed after it was parsed. */
  stale = false;

  private map!: OffsetMap;
  private view: EditorView;
  private inspector: Inspector;
  private summary = h("div", { class: "file-summary" });
  private position = h("span", { class: "dim file-position" });
  private mapSlot = h("div", { class: "map-slot" });
  private bottom = new Tabs("bottom-tabs");
  private problemsEl = h("div", { class: "scroll" });
  private layoutRows = h("div", { class: "scroll" });
  private layoutFilter = h("input", { type: "search", placeholder: t.layout.filter, "aria-label": t.layout.filter, spellcheck: "false" });
  private layoutDrawn = false;
  private flow = new FlowView((place) => this.jump(place, this.result.file, true));
  private data = new DataView((place) => this.jump(place, this.result.file, true), () => this.host.findSql());
  /** The source above the panels. */
  private stack: HTMLElement;
  private enlarge = h("button", { class: "tab enlarge", "aria-pressed": "false", onclick: () => this.setEnlarged(!this.enlarged) }, t.file.enlarge);
  private outlineFilter = h("input", { type: "search", placeholder: t.filter, "aria-label": t.filter, spellcheck: "false" });
  private outlineRows = h("div", { class: "scroll tree" });
  /** In the order of the file, outer ones before inner ones. */
  private outlineItems: { item: OutlineItem; row: HTMLElement }[] = [];
  /** Opened or closed by the user, by path in the outline. */
  private outlineOpen = new Map<string, boolean>();
  private xpathInput = h("input", { type: "text", class: "mono", placeholder: t.xpath.placeholder, "aria-label": "XPath", spellcheck: "false" });
  private xpathStatus = h("span", { class: "hint" });
  private xpathRows = h("div", { class: "scroll" });
  /** Counts analyses, to drop the answer of one which was overtaken. */
  private analysis = 0;
  private uses: Place[] = [];
  private entry: unknown;

  constructor(private host: FileHost, result: ParseResult) {
    const editorHost = h("div", { class: "editor-host" });
    this.view = createSourceView({
      parent: editorHost,
      onCursor: (pos) => this.onCursor(this.map.toChar(pos)),
      onPosition: (line, column) => {
        this.position.textContent = [t.file.position(line, column), areaAt(this.result.format, column)].filter(Boolean).join(" · ");
      },
      onDefinition: (pos) => this.inspector.goToDefinition(this.map.toChar(pos)),
      result: () => this.result,
      copybooks: prefs.copybooks,
      pick: (word) => {
        showSelectedNode(this.view, null);
        this.inspector.inspectCopied(word);
      },
      definition: (word) => this.inspector.goToDefinitionOf(word),
      openCopybook: (resource, line) => this.jump({ start: null, end: null, line, column: 1, resource }, resource),
    });
    this.inspector = new Inspector({
      project: host.project,
      goTo: (place, file) => this.jump(place, file),
      pick: (offset) => { this.select(offset, offset); this.onCursor(offset); },
      markUses: (places) => this.markUses(places),
      markNode: (node) => this.markNode(node),
      showRule: (name) => host.showRule(name),
      textOf: (start, end) => this.view.state.sliceDoc(this.map.toDoc(start), this.map.toDoc(end)),
      lineText: (line) => (line <= this.view.state.doc.lines ? this.view.state.doc.line(line).text : ""),
    });

    this.layoutFilter.addEventListener("input", () => this.drawLayout());
    this.outlineFilter.addEventListener("input", () => this.drawOutline());
    this.outline.append(h("h2", {}, t.outline), this.outlineFilter, this.outlineRows);

    this.bottom.add("problems", t.file.tabProblems, this.problemsEl);
    this.bottom.add("layout", t.file.tabLayout, h("div", { class: "column" },
      h("div", { class: "tools" }, this.layoutFilter, h("span", { class: "hint" }, t.layout.hint)), this.layoutRows),
      () => { if (!this.layoutDrawn) this.drawLayout(); });
    this.bottom.add("flow", t.file.tabFlow, this.flow.el, () => this.flow.show());
    this.bottom.add("data", t.file.tabData, this.data.el, () => this.data.show());
    this.bottom.add("xpath", t.file.tabXPath, h("div", { class: "column" },
      h("form", { class: "tools", onsubmit: (e: Event) => { e.preventDefault(); void this.query(); } },
        this.xpathInput, h("button", { type: "submit", class: "primary" }, t.xpath.run), this.xpathStatus),
      this.xpathRows));

    const source = h("div", { class: "source" }, editorHost, this.mapSlot);
    this.bottom.addButton(this.enlarge);
    this.stack = split("v", source, this.bottom.el, 0.7, "file-bottom");
    const centre = h("div", { class: "column" }, this.summary, this.stack);
    this.el = h("div", { class: "file-view" }, split("h", centre, this.inspector.el, 0.72, "file-inspector"));
    this.setResult(result);
  }

  setResult(result: ParseResult): void {
    const again = this.result !== undefined;
    const scroll = this.view.scrollDOM.scrollTop;
    const cursor = this.view.state.selection.main.head;
    if (again) void api.releaseParse(this.result.parse_id);
    this.result = result;
    this.stale = false;
    this.semantics = null;
    this.layoutDrawn = false;
    this.uses = [];
    this.map = makeOffsetMap(result.text);
    loadDocument(this.view, result, this.map);
    if (again) {
      this.view.dispatch({ selection: { anchor: Math.min(cursor, this.view.state.doc.length) } });
      requestAnimationFrame(() => { this.view.scrollDOM.scrollTop = scroll; });
    }
    this.inspector.load(result);
    this.flow.load([]);
    this.data.load([]);
    clear(this.layoutRows);
    clear(this.xpathRows);
    this.xpathStatus.textContent = "";
    this.drawOutline();
    this.drawProblems();
    void this.analyse();
  }

  dispose(): void {
    this.analysis++;
    void api.releaseParse(this.result.parse_id);
    this.view.destroy();
  }

  /** Call this when the index of the project changed. */
  indexChanged(): void {
    if (this.host.project.entry(this.result.file) !== this.entry) this.drawProblems();
    this.updateFlows();
  }

  /** Its SQL was found by executing it. */
  sqlFound(): void {
    if (this.semantics) void this.analyseFlows(true);
  }

  private updateFlows(): void {
    if (this.semantics && this.checks !== this.host.project.checks) void this.analyseFlows();
  }

  /** Other programs tell what a CALL does with its arguments. */
  private async analyseFlows(always = false): Promise<void> {
    const current = this.analysis;
    this.checks = this.host.project.checks;
    if (!always && !this.semantics!.flows.some((f) => f.stores.some((s) => s.kind === "program"))) return;
    try {
      const { flows } = await api.semantics(this.result.parse_id, this.result.file);
      if (this.analysis !== current || JSON.stringify(flows) === JSON.stringify(this.semantics!.flows)) return;
      this.semantics!.flows = flows;
      this.loadFlows();
    } catch (e) {
      if (this.analysis === current) this.problemsEl.append(h("p", { class: "bad pad" }, errorText(e)));
    }
  }

  private loadFlows(): void {
    const flows = this.semantics!.flows;
    this.flow.load(flows);
    this.data.load(flows);
    if (this.bottom.current === "flow") this.flow.show();
    if (this.bottom.current === "data") this.data.show();
  }

  /** Resolves names and works out the layouts, in the background. */
  private async analyse(): Promise<void> {
    const current = ++this.analysis;
    const { checks } = this.host.project;
    try {
      const s = await api.semantics(this.result.parse_id, this.result.file);
      if (this.analysis !== current) return;
      this.semantics = s;
      this.checks = checks;
      this.inspector.setSemantics(s);
      showMessages(this.view, [...this.result.messages, ...s.messages], this.map);
      this.drawProblems();
      if (this.bottom.current === "layout") this.drawLayout();
      this.loadFlows();
      this.updateFlows();
    } catch (e) {
      if (this.analysis !== current) return;
      this.problemsEl.append(h("p", { class: "bad pad" }, errorText(e)));
    }
  }

  // --- places -----------------------------------------------------------------

  /** The char offset of the cursor. */
  get offset(): number {
    return this.map.toChar(this.view.state.selection.main.head);
  }

  /** Goes to a place in this file. */
  reveal(place: Place): void {
    if (inText(place)) {
      this.select(place.start, place.end);
      this.onCursor(place.start);
    } else if (place.line !== null) {
      revealLine(this.view, place.line);
      this.view.focus();
    } else if (place.start !== null) {
      this.select(place.start, place.start);
    }
  }

  private get enlarged(): boolean {
    return this.stack.classList.contains("second-only");
  }

  /** Gives the panels the place of the source. */
  private setEnlarged(on: boolean): void {
    if (on === this.enlarged) return;
    this.stack.classList.toggle("second-only", on);
    this.enlarge.setAttribute("aria-pressed", String(on));
    this.enlarge.textContent = on ? t.file.showSource : t.file.enlarge;
    if (!on) requestAnimationFrame(() => {
      const { from, to } = this.view.state.selection.main;
      revealRange(this.view, { from, to });
    });
  }

  private jump(place: Place, file = this.result.file, stayEnlarged = false): void {
    if (!stayEnlarged) this.setEnlarged(false);
    const to = target(file, place);
    if (!samePath(to.file, this.result.file)) {
      this.host.open(to.file, to.place);
      return;
    }
    this.host.beforeJump();
    this.reveal(to.place);
  }

  focus(): void {
    this.view.focus();
  }

  show(panel: "problems" | "layout" | "flow" | "data" | "xpath" | "tree"): void {
    if (panel === "tree") this.inspector.show("tree");
    else this.bottom.show(panel);
    if (panel === "xpath") {
      this.xpathInput.focus();
      this.xpathInput.select();
    }
  }

  showCopybooks(visible: boolean): void {
    showExpansions(this.view, visible);
  }

  definitions(): DefinitionInfo[] {
    return this.semantics?.definitions ?? [];
  }

  private select(start: number, end: number): void {
    revealRange(this.view, { from: this.map.toDoc(start), to: this.map.toDoc(end) });
    this.view.focus();
  }

  private onCursor(offset: number): void {
    clearPicked(this.view);
    showSelectedNode(this.view, null);
    this.inspector.inspect(offset);
    this.flow.cursor(offset);
    this.data.cursor(offset);
    let inside: HTMLElement | null = null;
    for (const { item, row } of this.outlineItems) {
      row.classList.remove("selected");
      // The last one before it: a record ends before its items do.
      if (item.start <= offset) inside = row;
    }
    inside?.classList.add("selected");
    inside?.scrollIntoView({ block: "nearest" });
  }

  private markUses(places: Place[]): void {
    const own = places.filter(inText);
    if (!own.length && !this.uses.length) return;
    this.uses = own;
    showUses(this.view, own.map((p) => ({ from: this.map.toDoc(p.start), to: this.map.toDoc(p.end) })));
    this.drawMap();
  }

  private markNode(node: TreeNode): void {
    const range = { from: this.map.toDoc(node.start!), to: this.map.toDoc(node.end!) };
    revealRange(this.view, { from: range.from, to: range.from });
    showSelectedNode(this.view, range);
  }

  // --- problems ---------------------------------------------------------------

  private get skipped(): SkippedEntry[] {
    return this.host.project.entry(this.result.file)?.skipped ?? [];
  }

  private get messages(): Message[] {
    const between = this.host.project.entry(this.result.file)?.between ?? [];
    return [...this.result.messages, ...(this.semantics?.messages ?? []), ...between];
  }

  private get lines(): number {
    const { doc } = this.view.state;
    // Nothing comes after the last line break.
    return doc.lines > 1 && doc.line(doc.lines).length === 0 ? doc.lines - 1 : doc.lines;
  }

  private drawMap(): void {
    const m = marks(this.lines, this.result.file, this.skipped, this.messages, this.uses);
    this.mapSlot.replaceChildren(fileMap(m, true, (line) =>
      this.jump({ start: null, end: null, line, column: null, resource: null })));
  }

  private drawProblems(): void {
    this.entry = this.host.project.entry(this.result.file);
    const { metrics, valid_input, is_only_part } = this.result;
    const skipped = this.skipped;
    const messages = this.messages;
    const of = (severity: string) => messages.filter((m) => m.severity === severity);
    const [errors, warnings] = [of("error"), of("warning")];
    this.bottom.setTitle("problems", `${t.file.tabProblems} ${messages.filter(isProblem).length + skipped.length}`);

    const go = (cls: string, text: string, place: Place) =>
      h("button", { class: cls, onclick: () => { this.bottom.show("problems"); this.jump(place); } }, text);
    const copybook = this.host.project.fileAt(this.result.file)?.kind === "copybook";
    this.summary.replaceChildren(
      ...(valid_input
        ? [h("span", {}, h("strong", {}, `${metrics.coverage.toFixed(1)}%`), ` ${t.file.understood}`)]
        : is_only_part ? [h("span", {}, t.file.onlyPart)] : [h("strong", { class: "bad" }, t.file.notParsed)]),
      ...(skipped.length ? [go("skipped-count", t.file.skipped(skipped.length), skipped[0].place)] : []),
      ...(errors.length ? [go("bad", t.file.problems(errors.length), messagePlace(errors[0]))] : []),
      ...(warnings.length ? [go("", t.file.warnings(warnings.length), messagePlace(warnings[0]))] : []),
      h("span", { class: "dim file-lines" }, copybook ? t.file.copybook : t.lines(this.lines)),
      this.position,
    );

    const rows = [
      ...messages.map((m) => ({ place: messagePlace(m), cls: { error: "bad", warning: "warn", info: "" }[m.severity],
        label: { error: t.file.error, warning: t.file.warning, info: t.file.info }[m.severity], token: m.token_text ?? "", text: backendText(m.text) })),
      ...skipped.map((s) => ({ place: s.place, cls: "skip", label: t.file.skippedLabel, token: s.text, text: t.file.skippedText(s.words, s.within) })),
    ].sort((a, b) => (a.place.line ?? 0) - (b.place.line ?? 0));
    this.problemsEl.replaceChildren(rows.length
      ? h("table", { class: "rows" }, h("tbody", {}, rows.map((r) =>
          this.row(r.place,
            h("td", { class: "dim line" }, this.where(r.place)),
            h("td", {}, h("span", { class: `label ${r.cls}` }, r.label)),
            h("td", { class: "mono clip" }, r.token),
            h("td", { class: "wide" }, r.text)))))
      : h("p", { class: "hint pad" }, t.file.noProblems));
    this.drawMap();
  }

  private where(p: Place): string {
    if (p.line === null) return "";
    return samePath(p.resource ?? this.result.file, this.result.file) ? t.line(p.line) : `${basename(p.resource!)} ${p.line}`;
  }

  private row(place: Place, ...cells: HTMLElement[]): HTMLElement {
    const tr = h("tr", { tabindex: 0 }, ...cells);
    const go = () => {
      tr.parentElement?.querySelectorAll("tr.selected").forEach((e) => e.classList.remove("selected"));
      tr.classList.add("selected");
      this.jump(place);
    };
    tr.addEventListener("click", go);
    tr.addEventListener("keydown", (e) => { if (e.key === "Enter") go(); });
    return tr;
  }

  // --- layouts ----------------------------------------------------------------

  private drawLayout(): void {
    if (!this.semantics) return;
    this.layoutDrawn = true;
    const filter = this.layoutFilter.value.trim().toLowerCase();
    const several = this.semantics.layouts.length > 1;
    const body = h("tbody");
    for (const p of this.semantics.layouts) {
      let record: LayoutRow | null = null;
      const rows: HTMLElement[] = [];
      for (const r of p.rows) {
        if (r.depth === 0) record = r;
        if (r.name.toLowerCase().includes(filter)) rows.push(this.layoutRow(r, record));
      }
      if (several && rows.length) body.append(h("tr", { class: "group" }, h("th", { colspan: 6 }, t.layout.program(p.program))));
      body.append(...rows);
    }
    const l = t.layout;
    this.layoutRows.replaceChildren(body.childElementCount
      ? h("table", { class: "rows layout" },
          h("thead", {}, h("tr", {}, h("th", {}, l.item), h("th", { class: "num" }, l.offset), h("th", { class: "num" }, l.length),
            h("th", { class: "num" }, l.occurs), h("th", {}, l.clauses), h("th", {}, l.place))), body)
      : h("p", { class: "hint pad" }, filter ? t.noMatches : l.none));
    // At a version whose storage rules are not known the backend withholds offsets and lengths (T0415): say why.
    const withheld = this.semantics.storage_unknown;
    if (withheld) this.layoutRows.prepend(h("p", { class: "hint pad" }, backendText(withheld)));
  }

  private layoutRow(r: LayoutRow, record: LayoutRow | null): HTMLElement {
    const item = h("td", { class: "mono" }, h("span", { class: "dim" }, String(r.level).padStart(2, "0")), ` ${r.name}`);
    item.style.paddingLeft = `${16 + r.depth * 16}px`;
    const place = h("div", { class: "in-record" });
    const size = (record?.size ?? 0) * (record?.occurs ?? 1);
    if (size && r.offset !== null && r.size !== null) {
      const bar = h("span");
      bar.style.left = `${(r.offset / size) * 100}%`;
      bar.style.width = `${((r.size * (r.occurs ?? 1)) / size) * 100}%`;
      place.append(bar);
    }
    return this.row(r.place, item,
      h("td", { class: "num" }, r.offset === null ? "?" : `${r.offset}${r.moves ? "~" : ""}${r.assumed ? "!" : ""}`),
      h("td", { class: "num" }, r.size?.toString() ?? "?"),
      h("td", { class: "num" }, r.occurs?.toString() ?? ""),
      h("td", { class: "mono clauses" }, r.clauses),
      h("td", { class: "wide" }, place));
  }

  // --- outline ----------------------------------------------------------------

  private drawOutline(): void {
    const filter = this.outlineFilter.value.trim().toLowerCase();
    this.outlineItems = [];
    /** Rows for items which match, or have a match below them. */
    const draw = (item: OutlineItem, parent: string, depth: number): HTMLElement | null => {
      const key = `${parent}/${item.kind}:${item.name}`;
      const at = this.outlineItems.length;
      const below = item.children.map((c) => draw(c, key, depth + 1)).filter((c) => c !== null);
      if (filter && !below.length && !item.name.toLowerCase().includes(filter)) return null;
      // A filter opens everything.
      const openByDefault = item.kind !== "file" && (item.kind !== "division" || /^(PROCEDURE|DATA)/i.test(item.name));
      let open = filter !== "" || (this.outlineOpen.get(key) ?? openByDefault);
      const toggle = h("span", { class: "toggle" });
      const children = h("div", {}, below);
      const show = () => {
        toggle.textContent = !below.length ? "" : open ? "▾" : "▸";
        children.hidden = !open;
      };
      show();
      toggle.addEventListener("click", (e) => {
        e.stopPropagation();
        open = !open;
        if (!filter) this.outlineOpen.set(key, open);
        show();
      });
      const row = h("button", { class: `tree-row outline-${item.kind}`, onclick: () => {
        this.host.beforeJump();
        this.select(item.start, item.start);
        this.onCursor(item.start);
      } }, toggle, h("span", { class: "label mono" }, item.name), h("span", { class: "dim pos" }, String(item.line)));
      row.style.paddingLeft = `${10 + depth * 12}px`;
      this.outlineItems.splice(at, 0, { item, row });
      return h("div", {}, row, children);
    };
    const rows = this.result.outline.map((i) => draw(i, "", 0)).filter((r) => r !== null);
    this.outlineRows.replaceChildren(...(rows.length ? rows : [h("p", { class: "hint pad" }, filter ? t.noMatches : t.noOutline)]));
  }

  // --- XPath ------------------------------------------------------------------

  private async query(): Promise<void> {
    const xpath = this.xpathInput.value.trim();
    if (!xpath) return;
    clear(this.xpathRows);
    try {
      const { hits, elapsed_ms } = await api.queryXPath(this.result.parse_id, xpath);
      this.xpathStatus.textContent = t.xpath.hits(hits.length, elapsed_ms);
      this.xpathStatus.className = "hint";
      showHits(this.view, hits.filter((x) => x.start !== null && x.end !== null)
        .map((x) => ({ from: this.map.toDoc(x.start!), to: this.map.toDoc(x.end!) })));
      if (hits.length) this.xpathRows.append(h("table", { class: "rows" }, h("tbody", {}, hits.map((x) => this.hitRow(x)))));
    } catch (e) {
      this.xpathStatus.textContent = errorText(e);
      this.xpathStatus.className = "bad";
      showHits(this.view, []);
    }
  }

  private hitRow(x: QueryHit): HTMLElement {
    const place: Place = { start: x.start, end: x.end, line: x.line, column: x.column, resource: x.resource };
    const tr = this.row(place,
      h("td", { class: "dim line" }, this.where(place)),
      h("td", { class: "mono" }, x.label),
      h("td", { class: "mono wide" }, x.kind === "value" ? "" : x.text));
    if (x.node_id !== null) tr.addEventListener("click", () => this.inspector.inspectNode(x.node_id!));
    return tr;
  }

  // --- export -----------------------------------------------------------------

  toXml(): string {
    const out: string[] = ['<?xml version="1.0" encoding="UTF-8"?>'];
    const walk = (n: TreeNode, indent: string) => {
      if (n.token !== null) {
        const token = this.result.tokens[n.token];
        out.push(`${indent}<t line="${token.line}" col="${token.column}">${escapeXml(n.name)}</t>`);
        return;
      }
      const tag = /^[A-Za-z_][\w.-]*$/.test(n.name) ? n.name : "node";
      out.push(`${indent}<${tag}>`);
      for (const c of n.children) walk(c, indent + "  ");
      out.push(`${indent}</${tag}>`);
    };
    if (this.result.tree) walk(this.result.tree, "");
    return out.join("\n") + "\n";
  }
}
