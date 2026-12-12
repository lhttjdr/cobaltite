// The flow of control between the sections and paragraphs of a program.
import type { FlowLink, FlowNode, Place, ProgramFlow } from "./api";
import { h } from "./dom";
import { BOX_HEIGHT, layoutFlow, type Box } from "./flowlayout";
import { t } from "./i18n";

const SVG = "http://www.w3.org/2000/svg";
const KINDS = ["perform", "goto", "next"] as const;
const [SMALLEST, LARGEST] = [0.1, 2];

function svg<K extends keyof SVGElementTagNameMap>(tag: K, attrs: Record<string, string | number> = {}, ...children: (Node | string)[]): SVGElementTagNameMap[K] {
  const el = document.createElementNS(SVG, tag);
  for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, String(v));
  el.append(...children);
  return el;
}

const measure = document.createElement("canvas").getContext("2d")!;

export class FlowView {
  readonly el: HTMLElement;
  private programs = h("select", { "aria-label": t.flow.program, onchange: () => this.choose(Number(this.programs.value)) });
  private note = h("span", { class: "hint" });
  private canvas = h("div", { class: "scroll flow-canvas" });
  private flows: ProgramFlow[] = [];
  private current = 0;
  private drawn = false;
  private offset = 0;
  private picture: SVGSVGElement | null = null;
  private boxes: Box[] = [];
  private nodes: SVGGElement[] = [];
  private links: SVGGElement[] = [];
  private here = -1;
  private size = { width: 0, height: 0 };
  private scale = 1;

  constructor(private goTo: (place: Place) => void) {
    const button = (text: string, title: string, run: () => void) =>
      h("button", { class: "plain", title, "aria-label": title, onclick: run }, text);
    const key = (kind: string, text: string) => {
      const line = svg("svg", { width: 26, height: 10, class: "flow-key" },
        svg("g", { class: `flow-link ${kind}` }, svg("path", { class: "line", d: "M1 5H25" })));
      const el = h("span", {}, text);
      el.prepend(line);
      return el;
    };
    this.el = h("div", { class: "column" },
      h("div", { class: "tools flow-tools" }, this.programs,
        h("span", { class: "flow-legend" }, key("perform", "PERFORM"), key("goto", "GO TO"), key("next", t.flow.next),
          h("span", {}, `▶ ${t.flow.entry}`), h("span", {}, `■ ${t.flow.ends}`), h("span", { class: "flow-dead" }, t.flow.dead)),
        this.note,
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

  load(flows: ProgramFlow[]): void {
    this.flows = flows;
    this.current = 0;
    this.drawn = false;
    this.programs.replaceChildren(...flows.map((f, i) => h("option", { value: i }, f.program)));
    this.programs.hidden = flows.length < 2;
    this.canvas.replaceChildren(...(flows.length ? [] : [h("p", { class: "hint pad" }, t.flow.none)]));
    this.picture = null;
    this.note.textContent = "";
    this.follow();
  }

  /** It is drawn only when it can be seen. */
  show(): void {
    if (!this.drawn) this.draw();
    this.reveal();
  }

  /** The cursor is at this char offset of the file. */
  cursor(offset: number): void {
    this.offset = offset;
    this.follow();
    this.reveal();
  }

  private get visible(): boolean {
    return this.canvas.clientHeight > 0;
  }

  private choose(program: number): void {
    this.current = program;
    this.drawn = false;
    this.here = -1;
    this.draw();
  }

  /** Marks the paragraph with the cursor, in whichever program it is. */
  private follow(): void {
    this.mark("here", false);
    this.here = -1;
    for (const [i, f] of this.flows.entries()) {
      let found = -1;
      // Those in a section come after it.
      f.nodes.forEach((n, k) => {
        const { start, end } = n.extent;
        if (start !== null && end !== null && start < end && start <= this.offset && this.offset <= end) found = k;
      });
      if (found < 0) continue;
      if (i !== this.current) {
        this.current = i;
        this.drawn = false;
        this.programs.value = String(i);
        if (this.visible) this.draw();
      }
      this.here = found;
    }
    this.mark("here", true);
  }

  private mark(cls: string, on: boolean, node = this.here): void {
    if (!this.drawn || node < 0) return;
    this.nodes[node].classList.toggle(cls, on);
    this.flows[this.current].links.forEach((l, i) => {
      if (l.from === node || l.to === node) this.links[i].classList.toggle(cls, on);
    });
  }

  private hover(node: number, on: boolean): void {
    this.picture?.classList.toggle("hovered", on);
    this.mark("on", on, node);
    if (on) for (const l of this.flows[this.current].links) {
      if (l.from === node || l.to === node) for (const n of [l.from, l.to]) this.nodes[n].classList.add("on");
    }
    else for (const n of this.nodes) n.classList.remove("on");
  }

  private draw(): void {
    const flow = this.flows[this.current];
    if (!flow) return;
    this.drawn = true;
    measure.font = `12px ${getComputedStyle(document.documentElement).getPropertyValue("--mono")}`;
    const label = (n: FlowNode) => n.name ?? t.flow.first;
    const widths = flow.nodes.map((n) => Math.ceil(measure.measureText(label(n) + (n.is_section ? " SECTION" : "")).width) + 24
      + (n.entry || n.declarative ? 15 : 0) + (n.ends ? 15 : 0));
    const { boxes, paths, width, height } = layoutFlow(flow, widths);
    this.boxes = boxes;
    this.size = { width, height };

    this.links = flow.links.map((l, i) => this.link(flow, l, paths[i], label));
    this.nodes = flow.nodes.map((n, i) => this.node(n, boxes[i], label(n), i));
    const arrows = KINDS.map((k) => svg("marker", { id: `flow-${k}`, class: k, viewBox: "0 0 8 8", refX: 7.5, refY: 4, markerWidth: 8, markerHeight: 8, markerUnits: "userSpaceOnUse", orient: "auto" },
      svg("path", { d: "M0 0.5L8 4L0 7.5z" })));
    this.picture = svg("svg", { class: "flow", viewBox: `0 0 ${width} ${height}` }, svg("defs", {}, ...arrows), ...this.links, ...this.nodes);
    this.canvas.replaceChildren(this.picture);
    this.note.textContent = flow.complete ? "" : t.flow.incomplete;
    this.resize();
    this.mark("here", true);
  }

  private node(n: FlowNode, box: Box, label: string, index: number): SVGGElement {
    const text = svg("text", { x: 12 + (n.entry || n.declarative ? 15 : 0), y: BOX_HEIGHT / 2 + 4 }, label);
    if (n.is_section) text.append(svg("tspan", { class: "flow-section" }, " SECTION"));
    const el = svg("g", {
      class: `flow-node${n.is_section ? " section" : ""}${n.reached ? "" : " dead"}`,
      transform: `translate(${box.x} ${box.y})`, tabindex: 0, role: "button", "aria-label": label,
    }, svg("rect", { width: box.width, height: BOX_HEIGHT, rx: n.is_section ? 2 : 7 }), text);
    if (n.entry || n.declarative) el.append(svg("text", { x: 9, y: BOX_HEIGHT / 2 + 4, class: "flow-mark" }, "▶"));
    if (n.ends) el.append(svg("text", { x: box.width - 18, y: BOX_HEIGHT / 2 + 4, class: "flow-mark" }, "■"));
    const about = [label + (n.place.line === null ? "" : ` · ${t.line(n.place.line)}`),
      n.entry && t.flow.entry, n.declarative && t.flow.declarative, n.ends && t.flow.ends, !n.reached && t.flow.dead];
    el.append(svg("title", {}, about.filter(Boolean).join("\n")));
    el.addEventListener("click", () => this.goTo(n.place));
    el.addEventListener("keydown", (e) => { if (e.key === "Enter") this.goTo(n.place); });
    el.addEventListener("pointerenter", () => this.hover(index, true));
    el.addEventListener("pointerleave", () => this.hover(index, false));
    return el;
  }

  private link(flow: ProgramFlow, l: FlowLink, d: string, label: (n: FlowNode) => string): SVGGElement {
    const [from, to] = [label(flow.nodes[l.from]), label(flow.nodes[l.to])];
    const through = l.through === null ? "" : ` THRU ${label(flow.nodes[l.through])}`;
    const what = l.kind === "next" ? `${from} → ${to}\n${t.flow.next}` : `${from} → ${l.kind === "goto" ? "GO TO" : "PERFORM"} ${to}${through}`;
    const lines = l.places.map((p) => p.line).filter((x) => x !== null);
    const el = svg("g", { class: `flow-link ${l.kind}${l.reached ? "" : " dead"}` },
      svg("path", { class: "line", d, "marker-end": `url(#flow-${l.kind})` }), svg("path", { class: "target", d }),
      svg("title", {}, [what, lines.length ? t.flow.lines(lines) : ""].filter(Boolean).join("\n")));
    // One statement after the other.
    let next = 0;
    if (l.places.length) {
      el.classList.add("goes");
      el.addEventListener("click", () => this.goTo(l.places[next++ % l.places.length]));
    }
    return el;
  }

  private resize(): void {
    this.picture?.setAttribute("width", String(this.size.width * this.scale));
    this.picture?.setAttribute("height", String(this.size.height * this.scale));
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
    this.scale = Math.max(SMALLEST, Math.min(1, this.canvas.clientWidth / this.size.width, this.canvas.clientHeight / this.size.height));
    this.resize();
  }

  /** Scrolls to the paragraph with the cursor, if it cannot be seen. */
  private reveal(): void {
    const b = this.boxes[this.here];
    if (!b || !this.drawn || !this.visible) return;
    const c = this.canvas;
    const [x, y, w, bottom] = [b.x * this.scale, b.y * this.scale, b.width * this.scale, (b.y + BOX_HEIGHT) * this.scale];
    if (y < c.scrollTop || bottom > c.scrollTop + c.clientHeight) c.scrollTop = y - c.clientHeight / 2;
    if (x < c.scrollLeft || x + w > c.scrollLeft + c.clientWidth) c.scrollLeft = x - 40;
  }

  /** The background moves the picture. */
  private drag(e: PointerEvent): void {
    if (e.button !== 0 || (e.target !== this.picture && e.target !== this.canvas)) return;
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
