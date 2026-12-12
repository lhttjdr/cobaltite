// The columns of the source: a ruler above it, and lines between the areas
// of its reference format. Columns count as the parser counts them: tabs go
// to the next stop, and full width characters take two.
import { Compartment, EditorState, type Extension, RangeSetBuilder } from "@codemirror/state";
import { Decoration, type DecorationSet, EditorView, type Panel, showPanel, ViewPlugin, type ViewUpdate } from "@codemirror/view";
import type { SourceFormat } from "./api";
import { h } from "./dom";
import { t } from "./i18n";

interface Area {
  id: "sequence" | "indicator" | "a" | "b" | "identification";
  /** 1-based, inclusive. */
  from: number;
  to: number;
}

const FIXED: Area[] = [
  { id: "sequence", from: 1, to: 6 },
  { id: "indicator", from: 7, to: 7 },
  { id: "a", from: 8, to: 11 },
  { id: "b", from: 12, to: 72 },
  { id: "identification", from: 73, to: 80 },
];

const AREAS: Record<SourceFormat, Area[]> = {
  fixed: FIXED,
  variable: [...FIXED.slice(0, 3), { id: "b", from: 12, to: Infinity }],
  tandem: [
    { id: "indicator", from: 1, to: 1 },
    { id: "a", from: 2, to: 5 },
    { id: "b", from: 6, to: Infinity },
  ],
  free: [],
  auto: [],
};

/** What the ruler shows, at least up to column 80. */
const LENGTH = 250;

const isWide = (code: number): boolean =>
  !(code <= 0xff || (code >= 0xff61 && code <= 0xffdc) || (code >= 0xffe8 && code <= 0xffee));

/** The column, from 1, behind a text at the start of a line. */
export function columnAfter(text: string, tabLength: number): number {
  let column = 0;
  for (const c of text) {
    if (c === "\t") column = (Math.floor(column / tabLength) + 1) * tabLength;
    else column += isWide(c.codePointAt(0)!) ? 2 : 1;
  }
  return column + 1;
}

/** The area a column is in, for showing; empty if there are none. */
export function areaAt(format: SourceFormat, column: number): string {
  const area = AREAS[format].find((a) => a.from <= column && column <= a.to);
  return area ? t.areas[area.id] : "";
}

/** Makes characters of East Asia exactly two columns wide. */
const wideMark = Decoration.mark({ class: "cm-wide" });
const WIDE = /[ᄀ-ᅟ⺀-〾ぁ-꓏가-힣豈-﫿︰-﹯！-｠￠-￦]+/g;

/** The same for text which is not part of a document. */
export function markWide(text: string): (Node | string)[] {
  const out: (Node | string)[] = [];
  let from = 0;
  for (const m of text.matchAll(WIDE)) {
    out.push(text.slice(from, m.index), h("span", { class: "cm-wide" }, m[0]));
    from = m.index + m[0].length;
  }
  out.push(text.slice(from));
  return out;
}

const wide = ViewPlugin.fromClass(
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
        for (const m of view.state.sliceDoc(from, to).matchAll(WIDE)) b.add(from + m.index, from + m.index + m[0].length, wideMark);
      }
      return b.finish();
    }
  },
  { decorations: (v) => v.decorations },
);

function ruler(format: SourceFormat): (view: EditorView) => Panel {
  return (view) => {
    const at = (el: HTMLElement, from: number, columns: number) => {
      el.style.left = `${from - 1}ch`;
      el.style.width = `${columns}ch`;
      return el;
    };
    const areas = AREAS[format].map((a) => {
      const to = Math.min(a.to, LENGTH);
      const range = a.from === a.to ? `${a.from}` : a.to === Infinity ? `${a.from}+` : `${a.from}-${a.to}`;
      // The names of the first two do not fit in their columns.
      const label = a.id === "indicator" ? "" : a.id === "a" ? "A" : t.areas[a.id];
      return at(h("div", { class: `area ${a.id}`, title: `${t.areas[a.id]} (${range})` }, h("span", {}, label)), a.from, to - a.from + 1);
    });
    const scale: HTMLElement[] = [];
    for (let c = 5; c <= LENGTH; c += 5) scale.push(at(h("div", { class: c % 10 ? "tick" : "ten" }, c % 10 ? null : h("span", {}, String(c))), c, 1));
    const cursor = h("div", { class: "cursor" });
    const inner = h("div", { class: "ruler-inner" },
      areas.length ? h("div", { class: "areas" }, areas) : null, h("div", { class: "digits" }, cursor, scale));
    const dom = h("div", { class: "ruler", "aria-hidden": "true" }, inner);

    const place = () => view.requestMeasure({
      key: inner,
      read: () => {
        const { left } = view.dom.getBoundingClientRect();
        const gutters = view.dom.querySelector(".cm-gutters")?.getBoundingClientRect().right ?? left;
        return { text: view.contentDOM.getBoundingClientRect().left - left, gutters: gutters - left };
      },
      write: ({ text, gutters }) => {
        inner.style.transform = `translateX(${text}px)`;
        // Scrolled text goes behind the line numbers; so does the ruler.
        inner.style.clipPath = `inset(0 -${LENGTH}ch 0 ${Math.max(0, gutters - text)}px)`;
      },
    });
    const mark = () => {
      const { head } = view.state.selection.main;
      const line = view.state.doc.lineAt(head);
      at(cursor, columnAfter(line.text.slice(0, head - line.from), view.state.tabSize), 1);
    };
    const onScroll = () => place();
    return {
      dom,
      top: true,
      mount: () => {
        view.scrollDOM.addEventListener("scroll", onScroll);
        place();
        mark();
      },
      update: (u) => {
        if (u.geometryChanged || u.docChanged) place();
        if (u.selectionSet || u.docChanged) mark();
      },
      destroy: () => view.scrollDOM.removeEventListener("scroll", onScroll),
    };
  };
}

const compartment = new Compartment();

const extensions = (format: SourceFormat, tabLength: number): Extension => [
  showPanel.of(ruler(format)),
  EditorView.editorAttributes.of({ class: `columns-${format}` }),
  EditorState.tabSize.of(tabLength),
];

/** To be part of an editor for sources. */
export const columns = (): Extension => [wide, compartment.of(extensions("free", 8))];

/** Shows the columns of a format. */
export const setColumns = (format: SourceFormat, tabLength: number) => compartment.reconfigure(extensions(format, tabLength));
