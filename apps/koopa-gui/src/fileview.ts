// The per-file "detail" view: source + outline + parse tree + bottom panels
// (messages, token selection, source location, XPath query).
import type { EditorView } from "@codemirror/view";
import { api, errorText, type Dialect, type Message, type OutlineItem, type ParseResult, type QueryHit, type TokenInfo, type TreeNode } from "./api";
import { clear, escapeXml, h, TabbedPanes } from "./dom";
import { createSourceView, loadDocument, revealLine, revealRange, showHits, showSelectedNode } from "./editor";
import { makeOffsetMap, type OffsetMap } from "./offsets";
import { describe, SemanticsPanels } from "./semantics";
import { split } from "./split";
import { basename, messagesTable, selectRow } from "./tables";

export interface AppContext {
  showGrammarRule(name: string): void;
  /** Opens a file (a copybook) at a line. */
  openAt(path: string, line: number): void;
  dialect(): Dialect;
  log(text: string): void;
}

const OUTLINE_ICONS: Record<string, string> = {
  program: "P",
  division: "D",
  declaratives: "X",
  section: "S",
  paragraph: "¶",
  file: "≡",
  data: "•",
};

export class FileView {
  readonly el: HTMLElement;
  result!: ParseResult;
  private map!: OffsetMap;
  private view: EditorView;
  private nodes = new Map<number, TreeNode>();
  private parentOf = new Map<number, number>();
  private treeRows = new Map<number, HTMLElement>();
  private selectedTreeRow: HTMLElement | null = null;

  private left = new TabbedPanes("left-panels");
  private bottom = new TabbedPanes("bottom-panels");
  private outlineEl = h("div", { class: "outline tree" });
  private outlineFilter = h("input", { type: "search", placeholder: "Filter outline", spellcheck: "false" });
  /** Expanded/collapsed by the user, by outline path; kept across reloads. */
  private outlineOpen = new Map<string, boolean>();
  private treeEl = h("div", { class: "parse-tree tree" });
  private messagesEl = h("div", { class: "table-wrap" });
  private selectionEl = h("div", { class: "selection-details" });
  private sourceEl = h("pre", { class: "source-details" }, "Please select a token.");
  private xpathInput = h("input", { type: "text", class: "xpath-input", placeholder: "XPath, e.g. //paragraph/paragraphName", spellcheck: "false" });
  private xpathStatus = h("div", { class: "status-line" }, "Please enter a valid XPath expression.");
  private xpathResults = h("div", { class: "table-wrap" });
  private semantics: SemanticsPanels;

  constructor(private app: AppContext, result: ParseResult) {
    const editorHost = h("div", { class: "editor-host" });
    this.view = createSourceView({ parent: editorHost, onCursor: (pos) => this.onCursor(pos),
      onDefinition: (pos) => this.semantics.goToDefinition(this.map.toChar(pos)),
      onReferences: (pos) => this.semantics.showReferences(this.map.toChar(pos)),
    });
    this.semantics = new SemanticsPanels({
      selectChars: (start, end) => this.selectChars(start, end),
      goToLine: (line) => this.goToLine(line),
      openAt: (path, line) => this.app.openAt(path, line),
      highlight: (ranges) => showHits(this.view, ranges.map((r) => ({ from: this.map.toDoc(r.start), to: this.map.toDoc(r.end) }))),
      showPanel: (id) => this.bottom.show(id),
      setCheckTitle: (title) => this.bottom.setTitle("check", title),
    });

    this.outlineFilter.addEventListener("input", () => this.renderOutline());
    this.left.add("outline", "Outline", h("div", { class: "outline-side" }, this.outlineFilter, this.outlineEl));
    this.left.add("tree", "Parse tree", this.treeEl);

    const xpathPanel = h(
      "div",
      { class: "xpath-panel" },
      h("form", { class: "xpath-form", onsubmit: (e: Event) => { e.preventDefault(); void this.runQuery(); } },
        h("label", {}, "XPath:"), this.xpathInput, h("button", { type: "submit" }, "Query")),
      this.xpathResults,
      this.xpathStatus,
    );
    this.bottom.add("messages", "Messages", this.messagesEl);
    this.bottom.add("check", "Check", this.semantics.check);
    this.bottom.add("layout", "Layout", this.semantics.layout, () => this.semantics.showLayout());
    this.bottom.add("references", "References", this.semantics.references);
    this.bottom.add("selection", "Selection", this.selectionEl);
    this.bottom.add("source", "Source", this.sourceEl);
    this.bottom.add("xpath", "XPath", xpathPanel);

    const top = split("h", this.left.el, editorHost, 0.25);
    this.el = h("div", { class: "file-view" }, split("v", top, this.bottom.el, 0.72));
    this.setResult(result);
  }

  get title(): string {
    const c = this.result.metrics.coverage;
    return c < 100 ? `${this.result.name} (${c.toFixed(1)}%)` : this.result.name;
  }

  setResult(result: ParseResult): void {
    if (this.result) void api.releaseParse(this.result.parse_id);
    this.result = result;
    this.map = makeOffsetMap(result.text);
    this.nodes.clear();
    this.parentOf.clear();
    if (result.tree) this.index(result.tree, null);
    loadDocument(this.view, result.text, result.tokens, result.messages, this.map);
    this.renderOutline();
    this.renderTree();
    this.renderMessages();
    clear(this.selectionEl);
    this.selectionEl.append(h("div", { class: "muted" }, "no selection"));
    this.sourceEl.textContent = "Please select a token.";
    clear(this.xpathResults);
    this.xpathStatus.textContent = "Please enter a valid XPath expression.";
    const errors = result.messages.filter((m) => m.severity === "error").length;
    this.bottom.setTitle("messages", `Messages (${errors}/${result.messages.length - errors})`);
    this.analyze();
  }

  /** Resolves names and works out the layouts, in the background. */
  analyze(): void {
    void this.semantics.load(this.result, this.app.dialect());
  }

  dispose(): void {
    void api.releaseParse(this.result.parse_id);
    this.view.destroy();
  }

  focusXPath(): void {
    this.bottom.show("xpath");
    this.xpathInput.focus();
    this.xpathInput.select();
  }

  focusEditor(): void {
    this.view.focus();
  }

  goToLine(line: number): void {
    revealLine(this.view, line);
    this.view.focus();
  }

  /** Select a message (used when opening a file from the overview). */
  revealMessage(m: Message): void {
    if (m.start !== null && m.end !== null) this.selectChars(m.start, m.end);
    else if (m.line !== null) revealLine(this.view, m.line);
  }

  private index(node: TreeNode, parent: number | null): void {
    this.nodes.set(node.id, node);
    if (parent !== null) this.parentOf.set(node.id, parent);
    for (const c of node.children) this.index(c, node.id);
  }

  private selectChars(start: number, end: number): void {
    revealRange(this.view, { from: this.map.toDoc(start), to: this.map.toDoc(end) });
    this.view.focus();
  }

  // --- source -> tree / details -------------------------------------------

  private tokenAt(charOffset: number): number | null {
    const toks = this.result.tokens;
    let lo = 0;
    let hi = toks.length - 1;
    let found = -1;
    while (lo <= hi) {
      const mid = (lo + hi) >> 1;
      if (toks[mid].start <= charOffset) {
        found = mid;
        lo = mid + 1;
      } else hi = mid - 1;
    }
    if (found >= 0 && charOffset < toks[found].end) return found;
    // Cursor right after a token: use that token.
    if (found >= 0 && charOffset === toks[found].end) return found;
    return null;
  }

  private nodeForToken(t: number): TreeNode | null {
    let node = this.result.tree;
    if (!node) return null;
    outer: while (node.token === null) {
      for (const c of node.children) {
        if (c.first_token !== null && c.last_token !== null && c.first_token <= t && t <= c.last_token) {
          node = c;
          continue outer;
        }
      }
      return null;
    }
    return node;
  }

  private ancestors(id: number): TreeNode[] {
    const out: TreeNode[] = [];
    let cur: number | undefined = id;
    while (cur !== undefined) {
      out.push(this.nodes.get(cur)!);
      cur = this.parentOf.get(cur);
    }
    return out;
  }

  private onCursor(docPos: number): void {
    const offset = this.map.toChar(docPos);
    const t = this.tokenAt(offset);
    if (t === null) return;
    const token = this.result.tokens[t];
    const node = this.nodeForToken(t);
    this.showTokenDetails(token, node, offset);
    if (node) this.revealTreeNode(node.id, false);
  }

  private showTokenDetails(token: TokenInfo, node: TreeNode | null, offset = token.start): void {
    const text = this.result.text;
    // Token offsets are char offsets: slice by code points.
    const tokenText = Array.from(text).slice(token.start, token.end).join("");
    const path = node ? this.ancestors(node.id).filter((n) => n.token === null) : [];
    const hex = Array.from(tokenText).map((c) => c.codePointAt(0)!.toString(16).toUpperCase().padStart(2, "0")).join(" ");
    const definition = this.semantics.definitionInfo(offset);
    clear(this.selectionEl);
    this.selectionEl.append(
      ...(definition ? [h("fieldset", {}, h("legend", {}, "Name"), h("b", {}, definition.name), h("div", {}, describe(definition)),
        h("button", { class: "small", onclick: () => this.semantics.goToDefinition(offset) }, "Definition"), " ",
        h("button", { class: "small", onclick: () => this.semantics.showReferences(offset) }, "References"))] : []),
      h("fieldset", {}, h("legend", {}, "Path"),
        path.length
          ? h("ul", { class: "crumbs" }, path.map((n) => h("li", {},
              h("a", { href: "#", title: "Show grammar rule", onclick: (e: Event) => { e.preventDefault(); this.app.showGrammarRule(n.name); } }, n.name))))
          : h("div", { class: "muted" }, "no tree node")),
      h("fieldset", {}, h("legend", {}, "Tags"),
        h("ul", {}, [...token.categories.map((c) => h("li", { class: `tag tok-${c}` }, c)), ...token.tags.map((t) => h("li", { class: "tag raw" }, t))])),
      h("fieldset", {}, h("legend", {}, "Text"), h("pre", {}, tokenText)),
      h("fieldset", {}, h("legend", {}, "Hex"), h("pre", { class: "wrap" }, hex)),
    );

    const loc = (l: { resource: string; start: { line: number; column: number }; end: { line: number; column: number } }) =>
      [`From line ${l.start.line}, column ${l.start.column} in ${l.resource}.`, `To line ${l.end.line}, column ${l.end.column} in ${l.resource}.`];
    const lines = token.source
      ? loc(token.source)
      : [`Line ${token.line}, column ${token.column} in ${this.result.file}.`];
    for (const r of token.replacing) lines.push("", "Replacing:", ...loc(r));
    this.sourceEl.textContent = lines.join("\n");
  }

  // --- outline ---------------------------------------------------------------

  private renderOutline(): void {
    clear(this.outlineEl);
    const items = this.result.outline;
    if (!items.length) {
      this.outlineEl.append(h("div", { class: "muted" }, "No outline."));
      return;
    }
    const filter = this.outlineFilter.value.trim().toLowerCase();
    const matches = (item: OutlineItem) => item.name.toLowerCase().includes(filter);
    /** Rows for items which match, or have a match below them. */
    const render = (item: OutlineItem, parent: string): HTMLElement | null => {
      const key = `${parent}/${item.kind}:${item.name}`;
      const below = item.children.map((c) => render(c, key)).filter((c) => c !== null);
      if (filter && !below.length && !matches(item)) return null;
      // Only the procedure division starts out open. A filter opens everything.
      const openByDefault = item.kind !== "file" && (item.kind !== "division" || item.name === "PROCEDURE DIVISION");
      let open = filter !== "" || (this.outlineOpen.get(key) ?? openByDefault);
      const toggle = h("span", { class: "toggle" });
      const children = h("div", { class: "tree-children" }, below);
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
      const row = h("div", { class: "tree-row", title: `line ${item.line}` },
        toggle,
        h("span", { class: `icon icon-${item.kind}` }, OUTLINE_ICONS[item.kind] ?? "?"),
        h("span", { class: "label" }, item.name),
      );
      row.addEventListener("click", () => {
        this.outlineEl.querySelectorAll(".tree-row.selected").forEach((e) => e.classList.remove("selected"));
        row.classList.add("selected");
        this.selectChars(item.start, item.end);
        showSelectedNode(this.view, { from: this.map.toDoc(item.start), to: this.map.toDoc(item.end) });
        if (item.node_id !== null) this.revealTreeNode(item.node_id, false);
      });
      return h("div", { class: "tree-item" }, row, below.length ? children : null);
    };
    const rows = items.map((i) => render(i, "")).filter((r) => r !== null);
    if (!rows.length) {
      this.outlineEl.append(h("div", { class: "muted" }, "No matches."));
      return;
    }
    this.outlineEl.append(h("div", { class: "tree-row root", onclick: () => revealRange(this.view, { from: 0, to: 0 }) },
      h("span", { class: "icon" }, "F"), h("span", { class: "label" }, this.result.name)));
    this.outlineEl.append(...rows);
  }

  // --- parse tree (lazily rendered) -----------------------------------------

  private renderTree(): void {
    clear(this.treeEl);
    this.treeRows.clear();
    this.selectedTreeRow = null;
    const tree = this.result.tree;
    if (!tree) {
      this.treeEl.append(h("div", { class: "muted" }, "No syntax tree."));
      return;
    }
    this.treeEl.append(this.treeItem(tree));
  }

  private treeItem(node: TreeNode): HTMLElement {
    const leaf = node.token !== null;
    const toggle = h("span", { class: "toggle" }, leaf ? "" : "▸");
    const tok = leaf ? this.result.tokens[node.token!] : null;
    const isWater = !leaf && node.name === "water" || (tok?.categories.includes("water") ?? false);
    const row = h("div", { class: `tree-row${leaf ? " leaf" : ""}${isWater ? " water" : ""}` },
      toggle,
      h("span", { class: "label" }, leaf ? JSON.stringify(node.name) : node.name),
      node.start_pos ? h("span", { class: "pos" }, `${node.start_pos.line}:${node.start_pos.column}`) : null,
    );
    const children = h("div", { class: "tree-children" });
    children.hidden = true;
    const item = h("div", { class: "tree-item" }, row, children);
    (item as HTMLElement & { _expand?: () => void })._expand = () => {
      if (leaf) return;
      if (!children.childElementCount) children.append(...node.children.map((c) => this.treeItem(c)));
      children.hidden = false;
      toggle.textContent = "▾";
    };
    toggle.addEventListener("click", (e) => {
      e.stopPropagation();
      if (children.hidden) (item as HTMLElement & { _expand?: () => void })._expand!();
      else {
        children.hidden = true;
        toggle.textContent = "▸";
      }
    });
    row.addEventListener("click", () => {
      this.markTreeRow(row);
      if (node.start !== null && node.end !== null) {
        this.selectChars(node.start, node.end);
        showSelectedNode(this.view, { from: this.map.toDoc(node.start), to: this.map.toDoc(node.end) });
      }
      if (tok) this.showTokenDetails(tok, node);
    });
    row.addEventListener("dblclick", () => { if (!leaf) this.app.showGrammarRule(node.name); });
    this.treeRows.set(node.id, item);
    return item;
  }

  private markTreeRow(row: HTMLElement): void {
    this.selectedTreeRow?.classList.remove("selected");
    row.classList.add("selected");
    this.selectedTreeRow = row;
  }

  /** Expand the tree down to `id`, select and scroll to it. */
  private revealTreeNode(id: number, switchTab: boolean): void {
    if (!this.result.tree) return;
    const chain = this.ancestors(id).reverse(); // root..node
    for (const n of chain.slice(0, -1)) {
      const item = this.treeRows.get(n.id) as (HTMLElement & { _expand?: () => void }) | undefined;
      item?._expand?.();
    }
    const item = this.treeRows.get(id);
    if (!item) return;
    const row = item.firstElementChild as HTMLElement;
    this.markTreeRow(row);
    if (switchTab) this.left.show("tree");
    row.scrollIntoView({ block: "nearest" });
  }

  // --- messages ---------------------------------------------------------------

  private renderMessages(): void {
    clear(this.messagesEl);
    this.messagesEl.append(messagesTable(this.result.messages, (m) => this.revealMessage(m)));
  }

  // --- XPath ------------------------------------------------------------------

  private async runQuery(): Promise<void> {
    const xpath = this.xpathInput.value.trim();
    if (!xpath) return;
    clear(this.xpathResults);
    try {
      const res = await api.queryXPath(this.result.parse_id, xpath);
      this.xpathStatus.textContent = `${res.hits.length || "No"} matches (${res.elapsed_ms} ms).`;
      this.xpathStatus.classList.remove("error");
      this.app.log(`XPath ${xpath} on ${this.result.name}: ${res.hits.length} hits`);
      showHits(this.view, res.hits.filter((h) => h.start !== null && h.end !== null)
        .map((h) => ({ from: this.map.toDoc(h.start!), to: this.map.toDoc(h.end!) })));
      this.xpathResults.append(this.hitsTable(res.hits));
    } catch (e) {
      this.xpathStatus.textContent = errorText(e);
      this.xpathStatus.classList.add("error");
      showHits(this.view, []);
    }
  }

  private hitsTable(hits: QueryHit[]): HTMLElement {
    return h("table", { class: "grid" },
      h("thead", {}, h("tr", {}, ["Type", "Text", "Line", "Column", "Resource"].map((c) => h("th", {}, c)))),
      h("tbody", {}, hits.map((hit) => {
        const tr = h("tr", {},
          h("td", { class: `hit-${hit.kind}` }, hit.label),
          h("td", { class: "mono" }, hit.text),
          h("td", { class: "num" }, hit.line?.toString() ?? "-"),
          h("td", { class: "num" }, hit.column?.toString() ?? "-"),
          h("td", {}, basename(hit.resource ?? "")),
        );
        tr.addEventListener("click", () => {
          selectRow(tr);
          if (hit.start !== null && hit.end !== null) this.selectChars(hit.start, hit.end);
          if (hit.node_id !== null) this.revealTreeNode(hit.node_id, true);
        });
        return tr;
      })),
    );
  }

  // --- export -----------------------------------------------------------------

  toXml(): string {
    const out: string[] = ['<?xml version="1.0" encoding="UTF-8"?>'];
    const walk = (n: TreeNode, indent: string) => {
      if (n.token !== null) {
        const t = this.result.tokens[n.token];
        out.push(`${indent}<t line="${t.line}" col="${t.column}">${escapeXml(n.name)}</t>`);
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
