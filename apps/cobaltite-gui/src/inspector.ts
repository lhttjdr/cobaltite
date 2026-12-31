// What is at the cursor: the name there and what is known about it, the
// syntax tree, and the token itself.
import type { LayoutRow, Location, ParseResult, Place, ProgramEntry, Semantics, TreeNode } from "./api";
import { clear, h, Tabs } from "./dom";
import type { Copied } from "./expansions";
import { backendText, kindText, t } from "./i18n";
import { basename, samePath } from "./paths";
import { programLabel, type At, type Project } from "./project";

export interface InspectorHost {
  project: Project;
  /** Goes to a place in the file or in another one. */
  goTo(place: Place, file?: string): void;
  /** Like a click on the source. */
  pick(offset: number): void;
  markUses(places: Place[]): void;
  markNode(node: TreeNode): void;
  showRule(name: string): void;
  textOf(start: number, end: number): string;
  lineText(line: number): string;
}

/** Whether a place has text of its own in the file (see `Place`). */
export const inText = (p: Place): p is Place & { start: number; end: number } =>
  p.start !== null && p.end !== null && p.end > p.start;

const covers = (p: Place, offset: number): boolean => inText(p) && p.start <= offset && offset <= p.end;
const startOf = (file: string): Place => ({ start: null, end: null, line: 1, column: 1, resource: file });

type Item = HTMLElement & { expand?: () => void };

export class Inspector {
  private tabs = new Tabs("inspector-tabs");
  readonly el = h("aside", { class: "inspector" }, this.tabs.el);
  private nameEl = h("div", { class: "name-panel" });
  private treeEl = h("div", { class: "tree syntax-tree" });
  private tokenEl = h("div", { class: "token-panel" });

  private result!: ParseResult;
  private semantics: Semantics | null = null;
  private nodes = new Map<number, TreeNode>();
  private parentOf = new Map<number, number>();
  private treeItems = new Map<number, Item>();
  private selectedRow: HTMLElement | null = null;
  private offset: number | null = null;
  /** Instead of `offset`: a word in the text of a copybook. */
  private copied: Copied | null = null;
  /** The tree node to show once the tree is looked at. */
  private node: TreeNode | null = null;

  constructor(private host: InspectorHost) {
    this.tabs.add("name", t.inspector.name, this.nameEl);
    this.tabs.add("tree", t.inspector.tree, this.treeEl, () => this.showTree());
    this.tabs.add("token", t.inspector.token, this.tokenEl, () => this.drawToken());
  }

  load(result: ParseResult): void {
    this.result = result;
    this.semantics = null;
    this.nodes.clear();
    this.parentOf.clear();
    this.treeItems.clear();
    this.selectedRow = null;
    this.offset = null;
    this.copied = null;
    this.node = null;
    // Not recursive: the tree can be deep.
    const todo = result.tree ? [result.tree] : [];
    for (let n = todo.pop(); n; n = todo.pop()) {
      this.nodes.set(n.id, n);
      for (const c of n.children) {
        this.parentOf.set(c.id, n.id);
        todo.push(c);
      }
    }
    clear(this.treeEl);
    this.treeEl.append(result.tree ? this.treeItem(result.tree) : h("p", { class: "hint pad" }, t.inspector.noTree));
    if (this.tabs.current === "tree") this.showTree();
    this.redraw();
  }

  setSemantics(s: Semantics): void {
    this.semantics = s;
    this.drawName();
  }

  show(tab: "name" | "tree" | "token"): void {
    this.tabs.show(tab);
  }

  redraw(): void {
    this.drawName();
    if (this.tabs.current === "token") this.drawToken();
  }

  /** Shows what is at a char offset. */
  inspect(offset: number): void {
    this.offset = offset;
    this.copied = null;
    this.inspectToken(this.tokenAt(offset));
  }

  /** Shows a word in the text of a copybook. */
  inspectCopied(word: Copied): void {
    this.offset = null;
    this.copied = word;
    this.inspectToken(word.token);
  }

  private inspectToken(token: number | null): void {
    this.node = token === null ? null : this.nodeForToken(token);
    this.redraw();
    if (this.tabs.current === "tree") this.showTree();
  }

  inspectNode(id: number): void {
    this.node = this.nodes.get(id) ?? null;
    this.tabs.show("tree");
  }

  // --- names --------------------------------------------------------------------

  /** The definitions (indices) of the name at a char offset; null if there is no name. */
  private definitionsAt(offset: number): number[] | null {
    const s = this.semantics;
    if (!s) return null;
    const use = s.uses.find((u) => covers(u.place, offset));
    if (use) return use.definitions;
    const d = s.definitions.findIndex((d) => d.copy_of === null && covers(d.place, offset));
    return d >= 0 ? [d] : null;
  }

  /** The same for a word in the text of a copybook, which has no offset. */
  private definitionsOf({ text, resource, line }: Copied): number[] | null {
    const s = this.semantics;
    if (!s) return null;
    const name = text.toUpperCase();
    const all = s.definitions.map((_, i) => i).filter((i) => s.definitions[i].name.split(" OF ")[0].toUpperCase() === name);
    if (all.length <= 1) return all.length ? all : null;
    const here = (p: Place) => p.line === line && samePath(p.resource ?? "", resource);
    const defined = all.filter((i) => s.definitions[i].copy_of === null && here(s.definitions[i].place));
    if (defined.length === 1) return defined;
    return s.uses.find((u) => here(u.place) && u.definitions.some((i) => all.includes(i)))?.definitions ?? all;
  }

  goToDefinitionOf(word: Copied): void {
    const found = this.definitionsOf(word);
    this.inspectCopied(word);
    if (found?.length === 1) this.host.goTo(this.semantics!.definitions[found[0]].place);
    else this.tabs.show("name");
  }

  goToDefinition(offset: number): void {
    const found = this.definitionsAt(offset);
    const entry = this.host.project.entry(this.result.file);
    const call = entry?.calls.find((c) => covers(c.place, offset));
    const copy = entry?.copies.find((c) => covers(c.place, offset));
    if (found?.length === 1) this.host.goTo(this.semantics!.definitions[found[0]].place);
    else if (call?.programs.length) {
      const at = this.host.project.definers(this.result.file, call)[0];
      if (at) this.host.goTo(at.place, at.file);
    } else if (copy?.path) this.host.goTo(startOf(copy.path), copy.path);
    else this.tabs.show("name");
  }

  private drawName(): void {
    const el = this.nameEl;
    clear(el);
    if (this.offset === null && !this.copied) {
      el.append(h("p", { class: "hint" }, t.inspector.pickHint), ...this.fileSections());
      this.host.markUses([]);
      return;
    }
    const uses: Place[] = [];
    const token = this.copied ? this.copied.token : this.tokenAt(this.offset!);
    const text = this.copied?.text ?? (token === null ? "" : this.tokenText(token));
    const found = this.copied ? this.definitionsOf(this.copied) : this.definitionsAt(this.offset!);
    const s = this.semantics;
    const builtIn = s && !found?.length && this.offset !== null
      ? s.uses.find((u) => covers(u.place, this.offset!))?.built_in ?? null : null;
    if (s && found?.length === 1) {
      const d = s.definitions[found[0]];
      const its = (i: number) => i === found[0] || s.definitions[i].copy_of === found[0];
      const here = s.uses.filter((u) => u.definitions.some(its)).map((u) => u.place);
      uses.push(d.place, ...here);
      el.append(this.heading(d.name, `${kindText(d.kind)} · `, this.definedAt(d.place)));
      if (d.detail) el.append(h("p", { class: "mono detail" }, backendText(d.detail)));
      el.append(...this.bytes(found[0]), this.usesSection(here));
    } else if (s && builtIn !== null) {
      el.append(this.heading(text, builtIn.startsWith("CICS") ? t.inspector.fromCics
        : builtIn.startsWith("HiRDB") ? t.inspector.fromHirdb : t.inspector.builtIn));
      const picture = builtIn.split(": ")[1];
      if (picture) el.append(h("p", { class: "mono detail" }, picture));
    } else if (s && found && token !== null) {
      el.append(this.heading(text, found.length ? t.inspector.ambiguous(found.length) : t.inspector.undefined));
      el.append(h("div", { class: "places" }, found.map((i) => s.definitions[i]).map((d) =>
        this.placeRow(d.place, this.result.file, `${d.name} · ${kindText(d.kind)}`))));
    } else if (text.trim()) {
      el.append(this.heading(text));
    }
    el.append(...(this.offset === null ? [] : this.projectSections(this.offset)), ...this.syntaxSection());
    this.host.markUses(uses);
  }

  private heading(name: string, ...about: (string | HTMLElement)[]): HTMLElement {
    return h("header", {}, h("h2", { class: "mono" }, name), about.length ? h("p", { class: "dim" }, about) : null);
  }

  private definedAt(p: Place): HTMLElement {
    const own = samePath(p.resource ?? this.result.file, this.result.file);
    const text = p.line === null ? "" : own ? t.inspector.definedAt(p.line) : t.inspector.definedIn(basename(p.resource!), p.line);
    return h("button", { class: "link", title: "F12", onclick: () => this.host.goTo(p) }, text);
  }

  /** Where a data item is in its record. */
  private bytes(definition: number): HTMLElement[] {
    for (const { rows } of this.semantics!.layouts) {
      const i = rows.findIndex((r) => r.definition === definition);
      if (i < 0) continue;
      // At a version whose storage rules are not known the backend withholds offsets and lengths (T0415): say why.
      const withheld = this.semantics!.storage_unknown;
      if (withheld) return [h("section", {}, h("p", { class: "hint" }, backendText(withheld)))];
      const row = rows[i];
      let top = i;
      while (rows[top].depth > 0) top--;
      const record = rows[top];
      if (row.offset === null || row.size === null || !record.size) return [];
      const length = row.size * (row.occurs ?? 1);
      let end = top + 1;
      while (end < rows.length && rows[end].depth > 0) end++;
      const size = record.size * (record.occurs ?? 1);
      const bar = h("div", { class: "bytes" });
      const piece = (r: LayoutRow, cls: string) => {
        const b = h("button", {
          class: cls, title: `${r.name} (${r.offset}, ${r.size})`, "aria-label": r.name,
          onclick: () => (inText(r.place) ? this.host.pick(r.place.start) : this.host.goTo(r.place)),
        });
        b.style.left = `${((r.offset ?? 0) / size) * 100}%`;
        b.style.width = `${(((r.size ?? 0) * (r.occurs ?? 1)) / size) * 100}%`;
        bar.append(b);
      };
      // The elementary items, without those which redefine others.
      let covered = 0;
      for (let k = top; k < end && bar.childElementCount < 300; k++) {
        const r = rows[k];
        const group = k + 1 < end && rows[k + 1].depth > r.depth;
        if (group || r.offset === null || !r.size || r.offset < covered) continue;
        covered = r.offset + r.size * (r.occurs ?? 1);
        piece(r, "");
      }
      piece(row, "here");
      return [h("section", {},
        h("h3", {}, t.inspector.bytes(row.offset, Math.max(row.offset, row.offset + length - 1), length)),
        bar,
        h("div", { class: "scale dim" }, h("span", {}, "0"), h("span", {}, t.inspector.ofRecord(record.name, size))),
        row.moves ? h("p", { class: "hint" }, t.inspector.moves) : null,
        row.assumed ? h("p", { class: "hint" }, t.inspector.assumed) : null)];
    }
    return [];
  }

  private usesSection(places: Place[]): HTMLElement {
    const list = h("div", { class: "places" });
    let shown = 0;
    const more = () => {
      list.querySelector(".more")?.remove();
      const next = places.slice(shown, shown + 100);
      shown += next.length;
      list.append(...next.map((p) => this.placeRow(p, this.result.file)));
      if (shown < places.length) {
        list.append(h("button", { class: "link more", onclick: more }, t.inspector.showMore(places.length - shown)));
      }
    };
    more();
    return h("section", {}, h("h3", {}, t.inspector.uses(places.length)), list);
  }

  /** A place which can be clicked, with its line of code or other text. */
  private placeRow(p: Place, file: string, text?: string): HTMLElement {
    const at = p.resource ?? file;
    const own = samePath(at, this.result.file);
    const line = p.line === null ? "" : String(p.line);
    return h("button", { class: "place", onclick: () => this.host.goTo(p, file) },
      h("span", { class: "dim" }, own ? line : `${basename(at)} ${line}`),
      h("span", { class: "mono" }, text ?? (own && p.line !== null ? this.host.lineText(p.line).trim() : "")));
  }

  private atRows(at: (At & { text?: string })[]): HTMLElement[] {
    const rows = at.slice(0, 100).map((a) => this.placeRow(a.place, a.file, a.text));
    if (at.length > 100) rows.push(h("p", { class: "hint" }, `+ ${at.length - 100}`));
    return rows;
  }

  // --- the project ----------------------------------------------------------------

  private programSection(file: string, program: ProgramEntry): HTMLElement {
    const callers = this.host.project.callers(file, program);
    return h("section", {}, h("h3", {}, `${programLabel(program)}: ${t.inspector.calledBy(callers.length)}`),
      h("div", { class: "places" }, this.atRows(callers)));
  }

  private usersSection(path: string): HTMLElement {
    const users = this.host.project.usersOf(path);
    return h("section", {}, h("h3", {}, `${basename(path)}: ${t.inspector.usedBy(users.length)}`),
      h("div", { class: "places" }, this.atRows(users)));
  }

  /** What the index has about the name at an offset. */
  private projectSections(offset: number): HTMLElement[] {
    const project = this.host.project;
    const entry = project.entry(this.result.file);
    const out: HTMLElement[] = [];
    const program = entry?.programs.find((p) => covers(p.place, offset));
    if (program) out.push(this.programSection(this.result.file, program));
    const call = entry?.calls.find((c) => covers(c.place, offset));
    if (call) {
      const at = project.definers(this.result.file, call).map((a) => ({ ...a, text: programLabel(a.program) }));
      out.push(h("section", {}, h("h3", {}, t.inspector.entry),
        !call.programs.length ? h("p", { class: "hint" }, t.inspector.callsUnknown)
          : at.length ? h("div", { class: "places" }, this.atRows(at))
          : h("p", { class: "hint" }, t.inspector.notInProject)));
      // Once for several separate programs of one name, as each has the same callers.
      for (const [, a] of new Map(at.map((a) => [a.text, a]))) out.push(this.programSection(a.file, a.program));
    }
    const copy = entry?.copies.find((c) => covers(c.place, offset));
    if (copy) {
      out.push(h("section", {}, h("h3", {}, t.inspector.copybook),
        copy.path ? this.openRow(copy.path) : h("p", { class: "bad" }, `${copy.name}: ${t.inspector.notFound}`)));
      if (copy.path) out.push(this.usersSection(copy.path));
    }
    return out;
  }

  private openRow(path: string): HTMLElement {
    return h("button", { class: "place", onclick: () => this.host.goTo(startOf(path), path) },
      h("span", { class: "mono" }, this.host.project.display(path)));
  }

  /** About the file as a whole, while nothing in it is selected. */
  private fileSections(): HTMLElement[] {
    const project = this.host.project;
    const file = project.fileAt(this.result.file);
    if (file?.kind === "copybook") return [this.usersSection(file.path)];
    const entry = project.entry(this.result.file);
    if (!entry) return [];
    const out = entry.programs.map((p) => this.programSection(this.result.file, p));
    if (entry.calls.length) {
      out.push(h("section", {}, h("h3", {}, t.inspector.calls), h("div", { class: "places" },
        entry.calls.slice(0, 200).map((c) => this.placeRow(c.place, this.result.file, c.text)))));
    }
    if (entry.copies.length) {
      out.push(h("section", {}, h("h3", {}, t.inspector.copies), h("div", { class: "places" }, entry.copies.map((c) =>
        c.path ? this.openRow(c.path) : h("button", { class: "place", onclick: () => this.host.goTo(c.place) },
          h("span", { class: "mono bad" }, c.name), h("span", { class: "dim" }, t.inspector.notFound))))));
    }
    return out;
  }

  private syntaxSection(): HTMLElement[] {
    if (!this.node) return [];
    const path = this.ancestors(this.node.id).filter((n) => n.token === null).reverse();
    // The outermost ones are the same everywhere.
    const shown = path.slice(-10);
    if (!shown.length) return [];
    return [h("section", {}, h("h3", {}, t.inspector.syntax), h("div", { class: "syntax-path mono" }, shown.map((n, i) => {
      const b = h("button", { class: "link", title: t.inspector.syntaxHint, onclick: () => this.host.showRule(n.name) }, n.name);
      b.style.marginLeft = `${i * 12}px`;
      return b;
    })))];
  }

  // --- tokens ---------------------------------------------------------------------

  private tokenAt(offset: number): number | null {
    const tokens = this.result.tokens;
    let lo = 0;
    let hi = tokens.length - 1;
    let found = -1;
    while (lo <= hi) {
      const mid = (lo + hi) >> 1;
      if (tokens[mid].start <= offset) {
        found = mid;
        lo = mid + 1;
      } else hi = mid - 1;
    }
    // Right behind a token counts as at it, if there is only space after it.
    if (found > 0 && tokens[found].start === offset && tokens[found - 1].end === offset && !this.tokenText(found).trim()) found--;
    return found >= 0 && offset <= tokens[found].end ? found : null;
  }

  private tokenText(i: number): string {
    const { start, end } = this.result.tokens[i];
    return this.host.textOf(start, end);
  }

  private nodeForToken(token: number): TreeNode | null {
    let node = this.result.tree;
    while (node && node.token === null) {
      node = node.children.find((c) =>
        c.first_token !== null && c.last_token !== null && c.first_token <= token && token <= c.last_token) ?? null;
    }
    return node;
  }

  private ancestors(id: number): TreeNode[] {
    const out: TreeNode[] = [];
    for (let cur: number | undefined = id; cur !== undefined; cur = this.parentOf.get(cur)) out.push(this.nodes.get(cur)!);
    return out;
  }

  private drawToken(): void {
    const el = this.tokenEl;
    clear(el);
    const i = this.copied ? this.copied.token : this.offset === null ? null : this.tokenAt(this.offset);
    if (i === null) {
      el.append(h("p", { class: "hint" }, t.inspector.noToken));
      return;
    }
    const token = this.result.tokens[i];
    const text = this.copied?.text ?? this.tokenText(i);
    const hex = Array.from(text).map((c) => c.codePointAt(0)!.toString(16).toUpperCase().padStart(2, "0")).join(" ");
    const at = (l: Location) => t.inspector.at(basename(l.resource), l.start.line, l.start.column);
    const section = (title: string, ...body: HTMLElement[]) => h("section", {}, h("h3", {}, title), body);
    el.append(
      section(t.inspector.text, h("pre", {}, text)),
      section(t.inspector.hex, h("pre", {}, hex)),
      section(t.inspector.tags, h("p", { class: "mono tags" }, [...token.categories, ...token.tags].map((c) => h("span", {}, c)))),
      section(t.inspector.source, h("p", {}, token.source ? at(token.source) : t.inspector.at(this.result.name, token.line, token.column))),
    );
    if (token.replacing.length) el.append(section(t.inspector.replaces, ...token.replacing.map((l) => h("p", {}, at(l)))));
  }

  // --- the tree, made as it is opened ------------------------------------------------

  private treeItem(node: TreeNode): Item {
    const leaf = node.token !== null;
    const water = leaf ? this.result.tokens[node.token!].categories.includes("water") : node.name === "water";
    const toggle = h("span", { class: "toggle" }, leaf ? "" : "▸");
    const row = h("div", { class: `tree-row${leaf ? " leaf" : ""}${water ? " water" : ""}` },
      toggle,
      h("span", { class: "label mono" }, node.name),
      node.start_pos ? h("span", { class: "dim pos" }, String(node.start_pos.line)) : null);
    const children = h("div", { class: "tree-children" });
    children.hidden = true;
    const item: Item = h("div", {}, row, children);
    item.expand = () => {
      if (leaf) return;
      if (!children.childElementCount) children.append(...node.children.filter((c) => !this.isFiller(c)).map((c) => this.treeItem(c)));
      children.hidden = false;
      toggle.textContent = "▾";
    };
    toggle.addEventListener("click", (e) => {
      e.stopPropagation();
      if (children.hidden) item.expand!();
      else {
        children.hidden = true;
        toggle.textContent = "▸";
      }
    });
    row.addEventListener("click", () => {
      this.markRow(row);
      if (node.start === null || node.end === null) return;
      this.offset = node.start;
      this.copied = null;
      this.node = node;
      this.host.markNode(node);
      this.drawName();
    });
    if (!leaf) row.addEventListener("dblclick", () => this.host.showRule(node.name));
    this.treeItems.set(node.id, item);
    return item;
  }

  /** Space and comments, which would bury the rest. */
  private isFiller(node: TreeNode): boolean {
    if (node.token === null) return false;
    const { categories } = this.result.tokens[node.token];
    return !node.name.trim() || categories.includes("comment") || categories.includes("skipped");
  }

  private markRow(row: HTMLElement): void {
    this.selectedRow?.classList.remove("selected");
    row.classList.add("selected");
    this.selectedRow = row;
  }

  /** Opens the tree down to the node at the cursor. */
  private showTree(): void {
    if (!this.node) {
      if (this.result?.tree) this.treeItems.get(this.result.tree.id)?.expand!();
      return;
    }
    const chain = this.ancestors(this.node.id).reverse();
    for (const n of chain.slice(0, -1)) this.treeItems.get(n.id)?.expand!();
    const row = this.treeItems.get(this.node.id)?.firstElementChild as HTMLElement | undefined;
    if (!row) return;
    this.markRow(row);
    row.scrollIntoView({ block: "nearest", inline: "nearest" });
  }
}
