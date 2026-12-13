// Grammar view (Java `GrammarView`): rule list + read-only grammar source.
import { EditorState } from "@codemirror/state";
import { EditorView, lineNumbers, Decoration, ViewPlugin, type DecorationSet, type ViewUpdate, highlightActiveLine } from "@codemirror/view";
import { search, searchKeymap } from "@codemirror/search";
import { keymap } from "@codemirror/view";
import { RangeSetBuilder } from "@codemirror/state";
import { api, errorText, type GrammarText } from "./api";
import { h } from "./dom";
import { split } from "./split";
import { editorPhrases, revealLine } from "./editor";
import { t } from "./i18n";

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
  private grammar: Promise<GrammarText | null> | null = null;
  private rules: [string, number][] = [];
  private list = h("div", { class: "scroll mono" });
  private filter = h("input", { type: "search", placeholder: t.grammar.filter, "aria-label": t.grammar.filter, spellcheck: "false" });

  constructor() {
    const host = h("div", { class: "editor-host" });
    this.view = new EditorView({
      parent: host,
      state: EditorState.create({
        doc: t.grammar.loading,
        extensions: [lineNumbers(), highlightActiveLine(), EditorState.readOnly.of(true), editorPhrases(), search({ top: true }), keymap.of(searchKeymap), kgHighlight],
      }),
    });
    this.filter.addEventListener("input", () => this.drawRules());
    this.el = h("div", { class: "grammar" }, split("h", h("div", { class: "rules" }, this.filter, this.list), host, 0.22, "grammar"));
  }

  /** Reads the grammar, once. */
  load(): Promise<GrammarText | null> {
    this.grammar ??= api.grammar().then((g) => {
      this.setText(g.text);
      this.rules = [...g.rules].sort((a, b) => a[0].localeCompare(b[0]));
      this.drawRules();
      return g;
    }, (e) => {
      this.setText(t.grammar.failed(errorText(e)));
      return null;
    });
    return this.grammar;
  }

  async showRule(name: string): Promise<void> {
    await this.load();
    const rule = this.rules.find(([r]) => r === name);
    if (rule) revealLine(this.view, rule[1]);
  }

  private setText(text: string): void {
    this.view.dispatch({ changes: { from: 0, to: this.view.state.doc.length, insert: text } });
  }

  private drawRules(): void {
    const filter = this.filter.value.toLowerCase();
    this.list.replaceChildren(...this.rules.filter(([name]) => name.toLowerCase().includes(filter)).map(([name, line]) =>
      h("button", { onclick: () => revealLine(this.view, line) }, name)));
  }
}
