// Where data comes into a program and leaves it: files, tables, screens,
// queues and other programs. What is only read is at the left, what is
// written at the right, and the paragraphs which do so are in between.
import type { DataTransfer, Place, ProgramFlow } from "./api";
import { h } from "./dom";
import { MARGIN, stack } from "./flowlayout";
import { nameOf } from "./flowview";
import { BOX_HEIGHT, legend, lines, ProgramGraph, widthsOf, type Box, type GraphNode, type Picture } from "./graph";
import { t } from "./i18n";

const GAP_X = 150;
/** How far the lines in and out are from the middle of a box with both. */
const APART = 5;

export class DataView extends ProgramGraph {
  /** All of the program is one box. */
  private whole = false;
  /** The boxes of the sections and paragraphs in the picture. */
  private boxOfNode = new Map<number, number>();

  private executeButton: HTMLButtonElement;
  private seenLegend: HTMLElement;

  /** @param execute finds dynamic SQL by executing the program. */
  constructor(goTo: (place: Place) => void, execute: () => void) {
    const toggle = h("button", { class: "plain", "aria-pressed": "false", title: t.data.wholeHint, onclick: () => {
      this.whole = !this.whole;
      toggle.setAttribute("aria-pressed", String(this.whole));
      this.redraw();
    } }, t.data.whole);
    const button = h("button", { class: "plain", title: t.data.executeHint, onclick: execute }, t.data.execute);
    const seen = legend("seen", t.data.seen);
    super(goTo, t.data.none, toggle, button, h("span", { class: "flow-legend" },
      legend("data", t.data.flow), legend("data control", t.data.control), seen, h("span", { class: "flow-dead" }, t.flow.dead)));
    this.executeButton = button;
    this.seenLegend = seen;
    button.hidden = seen.hidden = true;
  }

  load(flows: ProgramFlow[]): void {
    super.load(flows);
    // Only where there is SQL.
    const sql = ["table", "cursor", "dynamicsql", "sqlprocedure"];
    this.executeButton.hidden = !flows.some((f) => f.stores.some((s) => sql.includes(s.kind)));
    this.seenLegend.hidden = !flows.some((f) => f.transfers.some((x) => x.inputs.length));
  }

  protected boxOf(node: number): number {
    return this.boxOfNode.get(node) ?? -1;
  }

  protected draw(flow: ProgramFlow): Picture | null {
    this.boxOfNode.clear();
    const transfers = this.whole ? joined(flow.transfers) : flow.transfers;
    if (!transfers.length) return null;

    const nodes: GraphNode[] = [];
    if (this.whole) {
      nodes.push({ label: flow.program, cls: "", about: flow.program, place: flow.nodes.find((n) => n.entry)?.place ?? null });
    } else {
      flow.nodes.forEach((n, i) => {
        if (!transfers.some((x) => x.node === i)) return;
        this.boxOfNode.set(i, nodes.length);
        const about = [nameOf(n) + (n.place.line === null ? "" : ` · ${t.line(n.place.line)}`), !n.reached && t.flow.dead];
        nodes.push({ label: nameOf(n), cls: n.reached ? "" : "dead", about: about.filter(Boolean).join("\n"), place: n.place });
      });
    }
    const parts = nodes.length;
    const isWritten = flow.stores.map(() => false);
    const isReached = flow.stores.map(() => false);
    for (const x of transfers) {
      isWritten[x.store] ||= x.writes || !x.reads;
      isReached[x.store] ||= x.reached;
    }
    for (const [i, s] of flow.stores.entries()) {
      const kind = t.data.kinds[s.kind];
      nodes.push({
        label: s.name || kind,
        prefix: s.name ? kind : undefined,
        suffix: s.kind === "container" && s.detail ? `(${s.detail})` : undefined,
        cls: `store ${isReached[i] ? "" : "dead"}`,
        about: [`${kind} ${s.name}`, s.detail && `${s.kind === "container" ? "CHANNEL" : "ASSIGN"} ${s.detail}`].filter(Boolean).join("\n"),
        place: s.place ?? transfers.find((x) => x.store === i)?.places[0] ?? null,
      });
    }

    const ends = transfers.map((x) => ({ from: this.whole ? 0 : this.boxOfNode.get(x.node)!, to: parts + x.store }));
    const middle = nodes.slice(0, parts).map((_, i) => i);
    // Close to the paragraphs which use them.
    const beside = (n: number) => {
      const at = ends.filter((e) => e.to === n).map((e) => e.from);
      return at.reduce((a, b) => a + b, 0) / at.length;
    };
    const stores = flow.stores.map((_, i) => parts + i).sort((a, b) => beside(a) - beside(b) || a - b);
    const columns = [stores.filter((n) => !isWritten[n - parts]), middle, stores.filter((n) => isWritten[n - parts])];
    const widths = widthsOf(nodes);
    const boxes: Box[] = widths.map((width) => ({ x: 0, y: 0, width }));
    stack(columns, boxes, ends);
    let x = MARGIN;
    for (const column of columns) {
      if (!column.length) continue;
      const width = Math.max(...column.map((n) => widths[n]));
      for (const n of column) boxes[n].x = x + (column === columns[0] ? width - widths[n] : 0);
      x += width + GAP_X;
    }
    const top = Math.min(...boxes.map((b) => b.y));
    for (const b of boxes) b.y += MARGIN - top;

    // Where a box has both, lines in and out end at different heights: at the
    // same one, all of them would seem to go both ways.
    const isBoth = nodes.map((_, n) => {
      const here = transfers.filter((x, i) => isWritten[x.store] && (ends[i].from === n || ends[i].to === n));
      return here.some((x) => x.reads) && here.some((x) => x.writes || !x.reads);
    });
    const links = transfers.map((x, i) => {
      const { from, to } = ends[i];
      const [a, b] = [boxes[from], boxes[to]];
      const isRight = isWritten[x.store];
      const [ax, bx] = isRight ? [a.x + a.width, b.x] : [a.x, b.x + b.width];
      // Level up to the widest one in the column.
      const turn = isRight ? Math.max(ax, bx - GAP_X) : ax;
      const bend = (bx - turn) / 2;
      const line = (isRead: boolean) => {
        const height = (n: number) => boxes[n].y + BOX_HEIGHT / 2 + (!isRight || !isBoth[n] ? 0 : isRead ? APART : -APART);
        const [ay, by] = [height(from), height(to)];
        // A part without a length would leave an arrow there without a direction.
        return `M${ax} ${ay}${turn === ax ? "" : `H${turn}`}C${turn + bend} ${ay} ${bx - bend} ${by} ${bx} ${by}`;
      };
      const arrow = x.reads && x.writes ? "↔" : x.reads ? "←" : "→";
      return {
        from, to, places: x.places, arrows: { from: x.reads, to: x.writes },
        cls: `${x.inputs.length ? "seen" : "data"}${x.reads || x.writes ? "" : " control"}${x.reached ? "" : " dead"}`,
        // The first one starts with an arrow, the last one ends with it.
        d: (x.reads ? line(true) : "") + (x.writes || !x.reads ? line(false) : ""),
        about: [`${nodes[from].label} ${arrow} ${nodes[to].label}`, !x.reads && !x.writes && t.data.control, x.unsure && t.data.unsure,
          x.inputs.length && t.data.seenWith(x.inputs), x.partial && t.data.partial, ...x.texts.map(shown), lines(x.places)].filter(Boolean).join("\n"),
      };
    });
    return { nodes, boxes, links, width: x - GAP_X + MARGIN, height: Math.max(...boxes.map((b) => b.y)) + BOX_HEIGHT + MARGIN };
  }
}

/** Those of all paragraphs together, by store. */
function joined(transfers: DataTransfer[]): DataTransfer[] {
  const out = new Map<number, DataTransfer>();
  for (const x of transfers) {
    const all = out.get(x.store);
    if (!all) {
      out.set(x.store, { ...x, places: [...x.places], inputs: [...x.inputs], texts: [...x.texts] });
      continue;
    }
    // Found from all of a text somewhere.
    all.partial &&= x.partial;
    all.texts = [...new Set([...all.texts, ...x.texts])];
    all.reads ||= x.reads;
    all.writes ||= x.writes;
    all.unsure ||= x.unsure;
    all.reached ||= x.reached;
    // What the text tells somewhere does not need an input.
    all.inputs = all.inputs.length && x.inputs.length ? [...new Set([...all.inputs, ...x.inputs])] : [];
    all.places.push(...x.places);
  }
  return [...out.values()];
}

/** A text of dynamic SQL: a part which is not known is `…`, as in the terminal. */
function shown(text: string): string {
  return text.replaceAll("\uFFFC", "…");
}
