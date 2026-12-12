// CodeMirror 6 source view. Highlighting is driven entirely by the backend
// token list (no CodeMirror language mode): every token becomes a mark
// decoration with one `tok-<category>` class per category.
import { EditorState, StateEffect, StateField, RangeSetBuilder, type Extension } from "@codemirror/state";
import {
  Decoration,
  type DecorationSet,
  EditorView,
  highlightActiveLine,
  highlightActiveLineGutter,
  keymap,
  lineNumbers,
  drawSelection,
} from "@codemirror/view";
import { defaultKeymap } from "@codemirror/commands";
import { search, searchKeymap, highlightSelectionMatches, gotoLine } from "@codemirror/search";
import type { Message, ParseResult } from "./api";
import { columnAfter, columns, setColumns } from "./columns";
import { type ExpansionHost, expansions, loadExpansions } from "./expansions";
import { backendText, t as texts } from "./i18n";
import type { OffsetMap } from "./offsets";

export interface Range {
  from: number; // doc positions
  to: number;
}

const setTokens = StateEffect.define<DecorationSet>();
const setMessages = StateEffect.define<DecorationSet>();
const setHits = StateEffect.define<DecorationSet>();
const setUses = StateEffect.define<DecorationSet>();
const setSelectedNode = StateEffect.define<DecorationSet>();

function layer(effect: typeof setTokens): StateField<DecorationSet> {
  return StateField.define<DecorationSet>({
    create: () => Decoration.none,
    update(value, tr) {
      for (const e of tr.effects) if (e.is(effect)) return e.value;
      return value.map(tr.changes);
    },
    provide: (f) => EditorView.decorations.from(f),
  });
}

const tokenField = layer(setTokens);
const messageField = layer(setMessages);
const hitField = layer(setHits);
const useField = layer(setUses);
const nodeField = layer(setSelectedNode);

const markCache = new Map<string, Decoration>();
function markFor(categories: string[]): Decoration {
  const key = categories.join(" ");
  let m = markCache.get(key);
  if (!m) {
    m = Decoration.mark({ class: categories.map((c) => `tok-${c}`).join(" ") });
    markCache.set(key, m);
  }
  return m;
}

/** The texts of CodeMirror's own panels. */
export const editorPhrases = (): Extension => EditorState.phrases.of(texts.editor);

export interface SourceViewOptions extends ExpansionHost {
  parent: HTMLElement;
  /** Called with the doc position when the user clicks/moves the cursor. */
  onCursor: (docPos: number) => void;
  /** Called with the line and column (from 1) whenever the cursor moved. */
  onPosition: (line: number, column: number) => void;
  /** F12, or Ctrl+click. */
  onDefinition: (docPos: number) => void;
  /** The parse which is shown. */
  result: () => ParseResult;
  /** Whether to show the text of copybooks. */
  copybooks: boolean;
}

export function createSourceView(opts: SourceViewOptions): EditorView {
  const extensions: Extension[] = [
    lineNumbers(),
    highlightActiveLineGutter(),
    highlightActiveLine(),
    drawSelection(),
    EditorState.readOnly.of(true),
    editorPhrases(),
    columns(),
    expansions(opts, opts.result, opts.copybooks),
    search({ top: true }),
    highlightSelectionMatches(),
    keymap.of([
      { key: "F12", run: (v) => { opts.onDefinition(v.state.selection.main.head); return true; }, preventDefault: true },
    ]),
    EditorView.domEventHandlers({
      mousedown: (e, v) => {
        if (e.button !== 0 || !(e.ctrlKey || e.metaKey)) return false;
        const pos = v.posAtCoords({ x: e.clientX, y: e.clientY });
        if (pos === null) return false;
        e.preventDefault();
        opts.onDefinition(pos);
        return true;
      },
    }),
    keymap.of([...searchKeymap, ...defaultKeymap, { key: "Mod-l", run: gotoLine, preventDefault: true }]),
    tokenField,
    messageField,
    hitField,
    nodeField,
    useField,
    EditorView.updateListener.of((u) => {
      if (u.selectionSet || u.docChanged) {
        const { head } = u.state.selection.main;
        const line = u.state.doc.lineAt(head);
        opts.onPosition(line.number, columnAfter(line.text.slice(0, head - line.from), u.state.tabSize));
      }
      if (u.selectionSet && u.transactions.some((t) => t.isUserEvent("select"))) {
        opts.onCursor(u.state.selection.main.head);
      }
    }),
  ];
  return new EditorView({ parent: opts.parent, state: EditorState.create({ doc: "", extensions }) });
}

export function loadDocument(
  view: EditorView,
  result: ParseResult,
  map: OffsetMap,
): void {
  const { text, tokens, messages, format, tab_length } = result;
  const docLen = () => view.state.doc.length;
  view.dispatch({ changes: { from: 0, to: view.state.doc.length, insert: text }, effects: setColumns(format, tab_length) });

  const tb = new RangeSetBuilder<Decoration>();
  for (const t of tokens) {
    const from = map.toDoc(t.start);
    const to = Math.min(map.toDoc(t.end), docLen());
    if (to > from && t.categories.length) tb.add(from, to, markFor(t.categories));
  }

  view.dispatch({
    effects: [loadExpansions(view.state, result, map), setTokens.of(tb.finish()), setHits.of(Decoration.none), setSelectedNode.of(Decoration.none), setUses.of(Decoration.none)],
  });
  showMessages(view, messages, map);
}

/** Underlines what messages are about. */
export function showMessages(view: EditorView, messages: Message[], map: OffsetMap): void {
  const docLen = () => view.state.doc.length;
  const ranges = messages
    .filter((m) => m.start !== null && m.end !== null)
    .map((m) => {
      const from = map.toDoc(m.start!);
      const to = Math.min(Math.max(map.toDoc(m.end!), from + 1), docLen());
      return { from, to, m };
    })
    .filter((r) => r.to > r.from)
    .sort((a, b) => a.from - b.from || a.to - b.to);
  const mb = new RangeSetBuilder<Decoration>();
  for (const { from, to, m } of ranges) {
    mb.add(
      from,
      to,
      Decoration.mark({ class: `cm-squiggle-${m.severity}`, attributes: { title: backendText(m.text) } }),
    );
  }

  view.dispatch({ effects: setMessages.of(mb.finish()) });
}

const hitMark = Decoration.mark({ class: "cm-xpath-hit" });
const useMark = Decoration.mark({ class: "cm-use" });
const nodeMark = Decoration.mark({ class: "cm-selected-node" });

export function showHits(view: EditorView, ranges: Range[]): void {
  view.dispatch({ effects: setHits.of(marked(ranges, hitMark)) });
}

/** Marks the places where the selected name is used. */
export function showUses(view: EditorView, ranges: Range[]): void {
  view.dispatch({ effects: setUses.of(marked(ranges, useMark)) });
}

function marked(ranges: Range[], mark: Decoration): DecorationSet {
  const sorted = ranges.filter((r) => r.to > r.from).sort((a, b) => a.from - b.from || a.to - b.to);
  const b = new RangeSetBuilder<Decoration>();
  for (const r of sorted) b.add(r.from, r.to, mark);
  return b.finish();
}

export function showSelectedNode(view: EditorView, range: Range | null): void {
  view.dispatch({
    effects: setSelectedNode.of(range && range.to > range.from ? Decoration.set([nodeMark.range(range.from, range.to)]) : Decoration.none),
  });
}

/** Selects a range and scrolls it into view (without firing onCursor). */
export function revealRange(view: EditorView, range: Range): void {
  const len = view.state.doc.length;
  const from = Math.min(range.from, len);
  const to = Math.min(range.to, len);
  view.dispatch({ selection: { anchor: from, head: to }, effects: EditorView.scrollIntoView(from, { y: "center" }) });
}

export function revealLine(view: EditorView, line: number): void {
  const l = view.state.doc.line(Math.max(1, Math.min(line, view.state.doc.lines)));
  revealRange(view, { from: l.from, to: l.from });
}
