// Pictures of a program, of boxes and lines between them. They follow the
// cursor, and lead to the source.
import type { Place, ProgramFlow } from "./api";
import { h } from "./dom";
import { t } from "./i18n";

const SVG = "http://www.w3.org/2000/svg";
const [SMALLEST, LARGEST] = [0.1, 2];
export const BOX_HEIGHT = 26;

export interface Box {
  x: number;
  y: number;
  width: number;
}

export interface GraphNode {
  label: string;
  /** Before and after the label, less prominent. */
  prefix?: string;
  suffix?: string;
  cls: string;
  entry?: boolean;
  ends?: boolean;
  about: string;
  place: Place | null;
}

export interface GraphLink {
  from: number;
  to: number;
  cls: string;
  /** An SVG path. */
  d: string;
  arrows: { from: boolean; to: boolean };
  about: string;
  /** Clicking goes from one to the next. */
  places: Place[];
}

export interface Picture {
  nodes: GraphNode[];
  boxes: Box[];
  links: GraphLink[];
  width: number;
  height: number;
}

export function svg<K extends keyof SVGElementTagNameMap>(tag: K, attrs: Record<string, string | number> = {}, ...children: (Node | string)[]): SVGElementTagNameMap[K] {
  const el = document.createElementNS(SVG, tag);
  for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, String(v));
  el.append(...children);
  return el;
}

/** A line as it is in the picture, and what it means. */
export function legend(cls: string, text: string): HTMLElement {
  const el = h("span", {}, text);
  el.prepend(svg("svg", { width: 26, height: 10, class: "flow-key" },
    svg("g", { class: `flow-link ${cls}` }, svg("path", { class: "line", d: "M1 5H25" }))));
  return el;
}

export const lines = (places: Place[]): string => {
  const all = places.map((p) => p.line).filter((x) => x !== null);
  return all.length ? t.flow.lines(all) : "";
};

const measure = document.createElement("canvas").getContext("2d")!;

/** The widths of the boxes. */
export function widthsOf(nodes: GraphNode[]): number[] {
  measure.font = `12px ${getComputedStyle(document.documentElement).getPropertyValue("--mono")}`;
  return nodes.map((n) => Math.ceil(measure.measureText(text(n)).width) + 24 + (n.entry ? 15 : 0) + (n.ends ? 15 : 0));
}

const text = (n: GraphNode) => [n.prefix, n.label, n.suffix].filter(Boolean).join(" ");

let pictures = 0;

/** For the programs of a file, one of which is shown. */
export abstract class ProgramGraph {
  readonly el: HTMLElement;
  protected flow: ProgramFlow | null = null;
  private programs = h("select", { "aria-label": t.flow.program, onchange: () => this.choose(Number(this.programs.value)) });
  private note = h("span", { class: "hint" });
  private canvas = h("div", { class: "scroll flow-canvas" });
  private flows: ProgramFlow[] = [];
  private drawn = false;
  private offset = 0;
  private root: SVGSVGElement | null = null;
  private picture: Picture | null = null;
  private nodes: SVGGElement[] = [];
  private links: SVGGElement[] = [];
  /** The section or paragraph with the cursor, in `flow.nodes`. */
  private at = -1;
  private marked = -1;
  private scale = 1;
  /** For the arrows: those of a hidden picture would not be drawn in another. */
  private id = `graph-${++pictures}`;

  constructor(private goTo: (place: Place) => void, private nothing: string, ...tools: HTMLElement[]) {
    const button = (text: string, title: string, run: () => void) =>
      h("button", { class: "plain", title, "aria-label": title, onclick: run }, text);
    this.el = h("div", { class: "column" },
      h("div", { class: "tools flow-tools" }, this.programs, ...tools, this.note,
        h("span", { class: "flow-zoom" },
          button("−", t.flow.smaller, () => this.zoom(this.scale / 1.25)),
          button("+", t.flow.larger, () => this.zoom(this.scale * 1.25)),
          button(t.flow.fit, t.flow.fitHint, () => this.fit()))),
      this.canvas);
    this.canvas.addEventListener("wheel", (e) => {
      if (!e.ctrlKey && !e.metaKey) return;
      e.preventDefault();
      this.zoom(this.scale * Math.exp(-e.deltaY / 400), e);
    }, { passive: false });
    this.canvas.addEventListener("pointerdown", (e) => this.drag(e));
  }

  /** Null if there is nothing to show. */
  protected abstract draw(flow: ProgramFlow): Picture | null;

  /** The box for a section or paragraph, or -1. */
  protected abstract boxOf(node: number): number;

  load(flows: ProgramFlow[]): void {
    this.flows = flows;
    this.flow = flows[0] ?? null;
    this.drawn = false;
    this.programs.replaceChildren(...flows.map((f, i) => h("option", { value: i }, f.program)));
    this.programs.hidden = flows.length < 2;
    this.clear(flows.length ? "" : t.flow.none);
    this.follow();
  }

  /** It is drawn only when it can be seen. */
  show(): void {
    if (!this.drawn) this.redraw();
    this.reveal();
  }

  /** The cursor is at this char offset of the file. */
  cursor(offset: number): void {
    this.offset = offset;
    this.follow();
    this.reveal();
  }

  protected redraw(): void {
    if (!this.flow) return;
    this.drawn = true;
    this.picture = this.draw(this.flow);
    if (!this.picture) return this.clear(this.nothing);
    const { nodes, links, boxes, width, height } = this.picture;
    this.links = links.map((l) => this.drawLink(l));
    this.nodes = nodes.map((n, i) => this.drawNode(n, boxes[i], i));
    const arrows = ["perform", "goto", "next", "data", "seen"].map((k) => svg("marker", { id: `${this.id}-${k}`, class: k, viewBox: "0 0 8 8", refX: 7.5, refY: 4, markerWidth: 8, markerHeight: 8, markerUnits: "userSpaceOnUse", orient: "auto-start-reverse" },
      svg("path", { d: "M0 0.5L8 4L0 7.5z" })));
    this.root = svg("svg", { class: "flow", viewBox: `0 0 ${width} ${height}` }, svg("defs", {}, ...arrows), ...this.links, ...this.nodes);
    this.canvas.replaceChildren(this.root);
    this.note.textContent = this.flow.complete ? "" : t.flow.incomplete;
    this.resize();
    this.markHere();
  }

  private clear(text: string): void {
    this.root = null;
    this.picture = null;
    this.nodes = [];
    this.links = [];
    this.marked = -1;
    this.note.textContent = "";
    this.canvas.replaceChildren(...(text ? [h("p", { class: "hint pad" }, text)] : []));
  }

  private get visible(): boolean {
    return this.canvas.clientHeight > 0;
  }

  private choose(program: number): void {
    this.flow = this.flows[program];
    this.at = -1;
    this.redraw();
  }

  /** Marks the paragraph with the cursor, in whichever program it is. */
  private follow(): void {
    this.at = -1;
    for (const [i, f] of this.flows.entries()) {
      let found = -1;
      // Those in a section come after it.
      f.nodes.forEach((n, k) => {
        const { start, end } = n.extent;
        if (start !== null && end !== null && start < end && start <= this.offset && this.offset <= end) found = k;
      });
      if (found < 0) continue;
      this.at = found;
      if (f !== this.flow) {
        this.flow = f;
        this.drawn = false;
        this.programs.value = String(i);
        if (this.visible) this.redraw();
      }
    }
    this.markHere();
  }

  private markHere(): void {
    this.mark("here", false, this.marked);
    this.marked = this.drawn && this.picture && this.at >= 0 ? this.boxOf(this.at) : -1;
    this.mark("here", true, this.marked);
  }

  private mark(cls: string, on: boolean, node: number): void {
    if (node < 0 || !this.picture) return;
    this.nodes[node]?.classList.toggle(cls, on);
    this.picture.links.forEach((l, i) => {
      if (l.from === node || l.to === node) this.links[i].classList.toggle(cls, on);
    });
  }

  private hover(node: number, on: boolean): void {
    this.root?.classList.toggle("hovered", on);
    this.mark("on", on, node);
    if (!on) for (const n of this.nodes) n.classList.remove("on");
    else for (const l of this.picture?.links ?? []) {
      if (l.from === node || l.to === node) for (const n of [l.from, l.to]) this.nodes[n].classList.add("on");
    }
  }

  private drawNode(n: GraphNode, box: Box, index: number): SVGGElement {
    const y = BOX_HEIGHT / 2 + 4;
    const label = svg("text", { x: 12 + (n.entry ? 15 : 0), y });
    if (n.prefix) label.append(svg("tspan", { class: "flow-aside" }, `${n.prefix} `));
    label.append(n.label);
    if (n.suffix) label.append(svg("tspan", { class: "flow-aside" }, ` ${n.suffix}`));
    const el = svg("g", {
      class: `flow-node ${n.cls}`, transform: `translate(${box.x} ${box.y})`, tabindex: 0, role: "button", "aria-label": text(n),
    }, svg("rect", { width: box.width, height: BOX_HEIGHT, rx: /\b(section|store)\b/.test(n.cls) ? 2 : 7 }), label);
    if (n.entry) el.append(svg("text", { x: 9, y, class: "flow-mark" }, "▶"));
    if (n.ends) el.append(svg("text", { x: box.width - 18, y, class: "flow-mark" }, "■"));
    el.append(svg("title", {}, n.about));
    const go = () => { if (n.place) this.goTo(n.place); };
    el.addEventListener("click", go);
    el.addEventListener("keydown", (e) => { if (e.key === "Enter") go(); });
    el.addEventListener("pointerenter", () => this.hover(index, true));
    el.addEventListener("pointerleave", () => this.hover(index, false));
    return el;
  }

  private drawLink(l: GraphLink): SVGGElement {
    const marker = `url(#${this.id}-${l.cls.split(" ")[0]})`;
    const ends = { ...(l.arrows.from && { "marker-start": marker }), ...(l.arrows.to && { "marker-end": marker }) };
    const el = svg("g", { class: `flow-link ${l.cls}` },
      svg("path", { class: "line", d: l.d, ...ends }), svg("path", { class: "target", d: l.d }), svg("title", {}, l.about));
    let next = 0;
    if (l.places.length) {
      el.classList.add("goes");
      el.addEventListener("click", () => this.goTo(l.places[next++ % l.places.length]));
    }
    return el;
  }

  private resize(): void {
    if (!this.picture || !this.root) return;
    this.root.setAttribute("width", String(this.picture.width * this.scale));
    this.root.setAttribute("height", String(this.picture.height * this.scale));
  }

  /** Keeps what is at `at` there, or else in the middle. */
  private zoom(scale: number, at?: { clientX: number; clientY: number }): void {
    const c = this.canvas;
    const r = c.getBoundingClientRect();
    const [x, y] = at ? [at.clientX - r.left, at.clientY - r.top] : [c.clientWidth / 2, c.clientHeight / 2];
    const before = this.scale;
    this.scale = Math.max(SMALLEST, Math.min(LARGEST, scale));
    const [left, top] = [(c.scrollLeft + x) / before, (c.scrollTop + y) / before];
    this.resize();
    c.scrollLeft = left * this.scale - x;
    c.scrollTop = top * this.scale - y;
  }

  private fit(): void {
    if (!this.picture) return;
    const { width, height } = this.picture;
    this.scale = Math.max(SMALLEST, Math.min(1, this.canvas.clientWidth / width, this.canvas.clientHeight / height));
    this.resize();
  }

  /** Scrolls to the paragraph with the cursor, if it cannot be seen. */
  private reveal(): void {
    const b = this.picture?.boxes[this.marked];
    if (!b || !this.visible) return;
    const c = this.canvas;
    const [x, y, w, bottom] = [b.x * this.scale, b.y * this.scale, b.width * this.scale, (b.y + BOX_HEIGHT) * this.scale];
    if (y < c.scrollTop || bottom > c.scrollTop + c.clientHeight) c.scrollTop = y - c.clientHeight / 2;
    if (x < c.scrollLeft || x + w > c.scrollLeft + c.clientWidth) c.scrollLeft = x - 40;
  }

  /** The background moves the picture. */
  private drag(e: PointerEvent): void {
    if (e.button !== 0 || (e.target !== this.root && e.target !== this.canvas)) return;
    const c = this.canvas;
    // Not on a scroll bar.
    const r = c.getBoundingClientRect();
    if (e.clientX - r.left >= c.clientWidth || e.clientY - r.top >= c.clientHeight) return;
    const [x, y] = [c.scrollLeft + e.clientX, c.scrollTop + e.clientY];
    c.setPointerCapture(e.pointerId);
    c.classList.add("dragged");
    const move = (m: PointerEvent) => { c.scrollLeft = x - m.clientX; c.scrollTop = y - m.clientY; };
    const up = () => {
      c.classList.remove("dragged");
      for (const type of ["pointerup", "pointercancel"] as const) c.removeEventListener(type, up);
      c.removeEventListener("pointermove", move);
    };
    c.addEventListener("pointermove", move);
    for (const type of ["pointerup", "pointercancel"] as const) c.addEventListener(type, up);
  }
}
