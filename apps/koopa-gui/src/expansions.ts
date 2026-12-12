// The text of copybooks, shown below the statements it took the place of.
// These are blocks between the lines, not part of the document: offsets and
// line numbers stay those of the file.
import { EditorState, type Extension, RangeSet, StateEffect, StateField } from "@codemirror/state";
import { Decoration, type DecorationSet, EditorView, GutterMarker, lineNumberWidgetMarker, WidgetType } from "@codemirror/view";
import type { ExpandedLine, Expansion, ParseResult } from "./api";
import { advance, markText } from "./columns";
import { h } from "./dom";
import { t } from "./i18n";
import type { OffsetMap } from "./offsets";
import { basename, isBuiltIn, samePath } from "./paths";

/** Longer ones are closed at first. */
const LONG = 300;
const LINE_HEIGHT = 19;

/** A word in the text of a copybook. */
export interface Copied {
  text: string;
  /** Index into the tokens of the file. */
  token: number;
  resource: string;
  line: number;
}

export interface ExpansionHost {
  pick(word: Copied): void;
  /** Ctrl+click on a word. */
  definition(word: Copied): void;
  openCopybook(resource: string, line: number): void;
}

interface Shown {
  expansion: Expansion;
  /** The end of the line it comes after. */
  pos: number;
  /** Null until the user opens or closes it. */
  open: boolean | null;
}

interface State {
  visible: boolean;
  shown: Shown[];
  decorations: DecorationSet;
}

const setShown = StateEffect.define<Shown[]>();
const setVisible = StateEffect.define<boolean>();
const toggle = StateEffect.define<Expansion>();

const isOpen = (s: Shown): boolean => s.open ?? s.expansion.lines.length <= LONG;

class NumbersMarker extends GutterMarker {
  constructor(readonly lines: ExpandedLine[]) {
    super();
  }
  eq(other: NumbersMarker): boolean {
    return other.lines === this.lines;
  }
  toDOM(): Node {
    return h("div", { class: "copied-numbers" }, h("div", {}, " "), this.lines.map((l) => h("div", {}, String(l.line))));
  }
}

class ExpansionWidget extends WidgetType {
  constructor(readonly expansion: Expansion, readonly open: boolean, private result: ParseResult, private host: ExpansionHost) {
    super();
  }
  eq(other: ExpansionWidget): boolean {
    return other.expansion === this.expansion && other.open === this.open;
  }
  get estimatedHeight(): number {
    return LINE_HEIGHT * (1 + (this.open ? this.expansion.lines.length : 0));
  }
  ignoreEvent(): boolean {
    return true;
  }

  toDOM(view: EditorView): HTMLElement {
    const { resource, lines } = this.expansion;
    const head = h("div", { class: "copied-head" },
      h("button", { class: "copied-toggle", "aria-expanded": String(this.open), onclick: () => view.dispatch({ effects: toggle.of(this.expansion) }) },
        h("span", { class: "toggle" }, this.open ? "▾" : "▸"), ` ${basename(resource)} `, h("span", { class: "dim" }, t.lines(lines.length))),
      isBuiltIn(resource) ? h("span", { class: "dim", title: t.file.builtInHint }, t.file.builtIn) : null,
      h("button", { class: "link", title: resource, onclick: () => this.host.openCopybook(resource, 1) }, t.file.openCopybook));
    const el = h("div", { class: "copied" }, head);
    if (this.open) el.append(...lines.map((l) => this.line(l)));
    el.addEventListener("mousedown", (e) => {
      if (e.button !== 0) return;
      const at = this.wordAt(e);
      if (at && (e.ctrlKey || e.metaKey)) {
        e.preventDefault();
        this.host.definition(at.word);
      }
    });
    el.addEventListener("click", (e) => {
      const at = this.wordAt(e);
      if (!at || e.ctrlKey || e.metaKey || !document.getSelection()?.isCollapsed) return;
      clearPicked(view);
      for (const s of at.spans) s.classList.add("picked");
      this.host.pick(at.word);
    });
    return el;
  }

  private line(l: ExpandedLine): HTMLElement {
    const nested = !samePath(l.resource, this.expansion.resource);
    const el = h("div", { class: `copied-line${nested ? " nested" : ""}`, title: nested ? `${basename(l.resource)} ${l.line}` : null });
    const tabs = { length: this.result.tab_length, stops: this.result.tab_stops };
    let column = 0;
    for (const token of l.tokens) {
      const info = this.result.tokens[token.token];
      // Those in the REPLACING phrase are words of that statement.
      const classes = info.categories.filter((c) => c !== "replaced" && !(token.replaced && c === "keyword")).map((c) => `tok-${c}`);
      if (token.replaced) classes.push("copied-replaced");
      const span = h("span", { class: classes.join(" "), title: token.replaced ? t.file.replaced : null }, markText(token.text, column, tabs));
      column = advance(column, token.text, tabs);
      span.dataset.token = String(token.token);
      el.append(span);
    }
    if (!l.tokens.length) el.append("​");
    el.dataset.line = String(l.line);
    el.dataset.resource = l.resource;
    return el;
  }

  /** The whole word at the mouse, which REPLACING can have made of several tokens. */
  private wordAt(e: MouseEvent): { word: Copied; spans: HTMLElement[] } | null {
    const span = (e.target as HTMLElement).closest<HTMLElement>("[data-token]");
    const line = span?.closest<HTMLElement>(".copied-line");
    if (!span || !line) return null;
    const part = /^[\p{L}\p{N}_$#@-]+$/u;
    if (!part.test(span.textContent!)) return null;
    const spans = [span];
    for (let s = span.previousElementSibling; s && part.test(s.textContent!); s = s.previousElementSibling) spans.unshift(s as HTMLElement);
    for (let s = span.nextElementSibling; s && part.test(s.textContent!); s = s.nextElementSibling) spans.push(s as HTMLElement);
    // A replaced token stands for its phrase, so others tell better where this is.
    const own = spans.find((s) => !s.classList.contains("copied-replaced")) ?? span;
    const text = spans.map((s) => s.textContent).join("");
    return { spans, word: { text, token: Number(own.dataset.token), resource: line.dataset.resource!, line: Number(line.dataset.line) } };
  }
}

/** Forgets the word which was clicked. */
export function clearPicked(view: EditorView): void {
  view.dom.querySelectorAll(".copied .picked").forEach((e) => e.classList.remove("picked"));
}

/** To be part of an editor for sources. `result` is the parse shown in it. */
export function expansions(host: ExpansionHost, result: () => ParseResult, visible: boolean): Extension {
  const decorate = (shown: Shown[]): DecorationSet =>
    RangeSet.of(shown.map((s) =>
      Decoration.widget({ widget: new ExpansionWidget(s.expansion, isOpen(s), result(), host), block: true, side: 1 }).range(s.pos)), true);
  return [
    StateField.define<State>({
      create: () => ({ visible, shown: [], decorations: Decoration.none }),
      update(value, tr) {
        let { visible, shown } = value;
        // A new text comes with its own.
        if (tr.docChanged) shown = [];
        for (const e of tr.effects) {
          if (e.is(setShown)) shown = e.value;
          else if (e.is(setVisible)) visible = e.value;
          else if (e.is(toggle)) shown = shown.map((s) => (s.expansion === e.value ? { ...s, open: !isOpen(s) } : s));
        }
        if (visible === value.visible && shown === value.shown) return value;
        return { visible, shown, decorations: visible ? decorate(shown) : Decoration.none };
      },
      provide: (f) => EditorView.decorations.from(f, (s) => s.decorations),
    }),
    lineNumberWidgetMarker.of((_view, widget) =>
      widget instanceof ExpansionWidget ? new NumbersMarker(widget.open ? widget.expansion.lines : []) : null),
  ];
}

/** Where the expansions of a result go in its document. */
export const loadExpansions = (state: EditorState, result: ParseResult, map: OffsetMap): StateEffect<unknown> =>
  setShown.of(result.expansions.map((expansion) =>
    ({ expansion, pos: state.doc.lineAt(Math.min(map.toDoc(expansion.at), state.doc.length)).to, open: null })));

export const showExpansions = (view: EditorView, visible: boolean): void => view.dispatch({ effects: setVisible.of(visible) });
