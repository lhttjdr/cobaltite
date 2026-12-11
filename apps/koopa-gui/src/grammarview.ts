// Grammar view (Java `GrammarView`): rule list + read-only grammar source.
import { EditorState } from "@codemirror/state";
import { EditorView, lineNumbers, Decoration, ViewPlugin, type DecorationSet, type ViewUpdate, highlightActiveLine } from "@codemirror/view";
import { search, searchKeymap } from "@codemirror/search";
import { keymap } from "@codemirror/view";
import { RangeSetBuilder } from "@codemirror/state";
import { api, errorText, type GrammarText, type ParserSettings } from "./api";
import { h } from "./dom";
import { split } from "./split";
import { revealLine } from "./editor";

// Tiny regex highlighter for the grammar text (keywords, comments, rule names).
const kgHighlight = ViewPlugin.fromClass(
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
        const text = view.state.sliceDoc(from, to);
        const re = /(#.*$)|\b(def|end|returns|tree|grammar|extends|is)\b|(\$\w+)|\b([A-Z][A-Z0-9-]+)\b/gm;
        let m: RegExpExecArray | null;
        while ((m = re.exec(text))) {
          const cls = m[1] ? "kg-comment" : m[2] ? "kg-keyword" : m[3] ? "kg-special" : "kg-literal";
          b.add(from + m.index, from + m.index + m[0].length, Decoration.mark({ class: cls }));
        }
      }
      return b.finish();
    }
  },
  { decorations: (v) => v.decorations },
);

export class GrammarView {
  readonly el: HTMLElement;
  private view: EditorView;
  private grammar: GrammarText | null = null;
  private ruleList = h("ul", { class: "rule-list" });
  private filter = h("input", { type: "search", placeholder: "Filter rules" });

  /** @param settings current parser settings (they may name a grammar folder). */
  constructor(private settings: () => ParserSettings) {
    const host = h("div", { class: "editor-host" });
    this.view = new EditorView({
      parent: host,
      state: EditorState.create({
        doc: "Loading grammar…",
        extensions: [lineNumbers(), highlightActiveLine(), EditorState.readOnly.of(true), search({ top: true }), keymap.of(searchKeymap), kgHighlight],
      }),
    });
    this.filter.addEventListener("input", () => this.renderRules());
    const side = h("div", { class: "rules-side" }, this.filter, this.ruleList);
    this.el = h("div", { class: "grammar-view" }, split("h", side, host, 0.22));
  }

  async load(): Promise<void> {
    if (this.grammar) return;
    try {
      this.grammar = await api.grammar(this.settings());
      this.view.dispatch({ changes: { from: 0, to: this.view.state.doc.length, insert: this.grammar.text } });
      this.renderRules();
    } catch (e) {
      this.view.dispatch({ changes: { from: 0, to: this.view.state.doc.length, insert: `Grammar not available: ${errorText(e)}` } });
    }
  }

  /** Reloads the grammar (e.g. after the grammar folder changed). */
  async reload(): Promise<void> {
    this.grammar = null;
    await this.load();
  }

  async showRule(name: string | null): Promise<void> {
    await this.load();
    if (!name || !this.grammar) return;
    const rule = this.grammar.rules.find(([r]) => r === name);
    if (rule) revealLine(this.view, rule[1]);
  }

  private renderRules(): void {
    this.ruleList.replaceChildren();
    if (!this.grammar) return;
    const f = this.filter.value.toLowerCase();
    for (const [name, line] of [...this.grammar.rules].sort((a, b) => a[0].localeCompare(b[0]))) {
      if (f && !name.toLowerCase().includes(f)) continue;
      this.ruleList.append(h("li", { onclick: () => revealLine(this.view, line) }, name));
    }
  }
}
