// Where the sections and paragraphs go in a picture of the flow of control.
//
// Columns go from left to right with each PERFORM. What is reached by GO TO,
// or by going on to what is next, is in the same column, further down.
import type { FlowLink, FlowNode, ProgramFlow } from "./api";
import { BOX_HEIGHT, type Box } from "./graph";

interface InColumn extends Box {
  column: number;
}

export interface FlowLayout {
  boxes: Box[];
  /** An SVG path for each link. */
  paths: string[];
  width: number;
  height: number;
}

export const MARGIN = 28;
const [GAP_X, GAP_Y] = [76, 16];

export function layoutFlow(flow: ProgramFlow, widths: number[]): FlowLayout {
  const { nodes, links } = flow;
  const { columns, order, dead } = arrange(nodes, links);

  const byColumn: number[][] = [];
  for (const n of order) (byColumn[columns[n]] ??= []).push(n);
  const boxes: InColumn[] = nodes.map((_, n) => ({ x: 0, y: 0, width: widths[n], column: columns[n] }));
  let x = MARGIN;
  for (const column of byColumn) {
    for (const n of column) boxes[n].x = x;
    x += Math.max(...column.map((n) => widths[n])) + GAP_X;
  }
  // What is never executed is on its own, below the rest.
  let y = MARGIN;
  for (const part of [order.slice(0, dead), order.slice(dead)]) {
    if (!part.length) continue;
    const inPart = new Set(part);
    const beside = links.filter((l) => inPart.has(l.from) && inPart.has(l.to) && Math.abs(columns[l.from] - columns[l.to]) === 1);
    stack(byColumn.map((c) => c.filter((n) => inPart.has(n))), boxes, beside);
    const top = Math.min(...part.map((n) => boxes[n].y));
    for (const n of part) boxes[n].y += y - top;
    y = Math.max(...part.map((n) => boxes[n].y)) + BOX_HEIGHT + 2 * MARGIN;
  }
  const below = new Map<number, number>();
  for (const column of byColumn) column.forEach((n, i) => { if (i + 1 < column.length) below.set(n, column[i + 1]); });
  return {
    boxes,
    paths: links.map((l) => path(l, boxes, below)),
    width: x - GAP_X + MARGIN + 20,
    height: Math.max(...boxes.map((b) => b.y)) + BOX_HEIGHT + MARGIN,
  };
}

/**
 * The column of each node: the fewest PERFORMs to get there. So no link goes
 * more than one column to the right. Also the order from top to bottom, and
 * from where on in it nothing is executed.
 */
function arrange(nodes: FlowNode[], links: FlowLink[]): { columns: number[]; order: number[]; dead: number } {
  const out: FlowLink[][] = nodes.map(() => []);
  const enteredBy = nodes.map(() => 0);
  for (const l of links) {
    out[l.from].push(l);
    if (l.from !== l.to) enteredBy[l.to]++;
  }
  // In the order of the statements; what is next comes last.
  const at = (l: FlowLink) => (l.kind === "next" ? Infinity : l.places[0]?.start ?? l.places[0]?.line ?? 0);
  for (const of of out) of.sort((a, b) => at(a) - at(b) || a.to - b.to);

  const columns: number[] = nodes.map(() => -1);
  const order: number[] = [];
  const all = nodes.map((_, n) => n);
  const from = (roots: number[]) => {
    const fresh = roots.filter((n) => columns[n] < 0);
    for (const n of fresh) columns[n] = 0;
    const found = [...fresh];
    for (let now = fresh, c = 0; now.length; c++) {
      const next: number[] = [];
      // It grows while it is gone through.
      for (const n of now) {
        for (const l of out[n]) {
          if (columns[l.to] >= 0 || l.kind === "perform") continue;
          columns[l.to] = c;
          now.push(l.to);
          found.push(l.to);
        }
      }
      for (const n of now) {
        for (const l of out[n]) {
          if (columns[l.to] >= 0) continue;
          columns[l.to] = c + 1;
          next.push(l.to);
          found.push(l.to);
        }
      }
      now = next;
    }
    const left = new Set(found);
    const visit = (root: number) => {
      const todo = [root];
      while (todo.length) {
        const n = todo.pop()!;
        if (!left.delete(n)) continue;
        order.push(n);
        for (const l of [...out[n]].reverse()) if (columns[l.to] >= columns[n]) todo.push(l.to);
      }
    };
    for (const n of fresh) visit(n);
    for (const n of [...left]) visit(n);
  };
  from(all.filter((n) => nodes[n].entry));
  from(all.filter((n) => nodes[n].declarative));
  const dead = order.length;
  // First what nothing else leads to.
  for (const n of all) if (!enteredBy[n]) from([n]);
  for (const n of all) from([n]);
  return { columns, order, dead };
}

/** Stacks the nodes of each column, close to those in the columns beside it. */
export function stack(byColumn: number[][], boxes: Box[], links: { from: number; to: number }[]): void {
  const beside: number[][] = boxes.map(() => []);
  for (const l of links) {
    beside[l.from].push(l.to);
    beside[l.to].push(l.from);
  }
  const step = BOX_HEIGHT + GAP_Y;
  for (const column of byColumn) column.forEach((n, i) => { boxes[n].y = i * step; });
  for (let round = 0; round < 12; round++) {
    const columns = round % 2 ? [...byColumn].reverse() : byColumn;
    for (const column of columns) {
      const wanted = column.map((n, i) => {
        const b = beside[n];
        return b.length ? b.reduce((sum, x) => sum + boxes[x].y, 0) / b.length - i * step : null;
      });
      // Others are right below the one before, or above the first of these.
      let last = wanted.find((w) => w !== null);
      if (last === undefined || last === null) continue;
      for (let i = 0; i < wanted.length; i++) last = wanted[i] ??= last;
      // The closest to what is wanted which keeps the order: where two would
      // overlap, they and what was joined to them share their mean.
      const groups: { sum: number; count: number }[] = [];
      for (const w of wanted as number[]) {
        const group = { sum: w, count: 1 };
        while (groups.length) {
          const g = groups[groups.length - 1];
          if (g.sum / g.count <= group.sum / group.count) break;
          group.sum += g.sum;
          group.count += g.count;
          groups.pop();
        }
        groups.push(group);
      }
      let i = 0;
      for (const g of groups) for (let k = 0; k < g.count; k++, i++) boxes[column[i]].y = g.sum / g.count + i * step;
    }
  }
}

function path(link: FlowLink, boxes: InColumn[], below: Map<number, number>): string {
  const [a, b] = [boxes[link.from], boxes[link.to]];
  const [ay, by] = [a.y + BOX_HEIGHT / 2, b.y + BOX_HEIGHT / 2];
  const points = (...p: number[]) => p.map((n) => n.toFixed(1)).join(" ");
  if (link.from === link.to) {
    const x = a.x + a.width;
    return `M${points(x, ay - 6)}C${points(x + 30, ay - 16, x + 30, ay + 16, x, ay + 6)}`;
  }
  if (a.column === b.column) {
    if (below.get(link.from) === link.to && link.kind !== "perform") {
      // Side by side if it goes there in two ways.
      const x = a.x + (link.kind === "next" ? 16 : 32);
      return `M${points(x, a.y + BOX_HEIGHT)}L${points(x, b.y)}`;
    }
    const out = Math.min(16 + Math.abs(by - ay) / 12, GAP_X - 20);
    // Down at the right, up at the left.
    if (by > ay) {
      const [from, to] = [a.x + a.width, b.x + b.width];
      const x = Math.max(from, to) + out;
      return `M${points(from, ay + 5)}C${points(x, ay + 5, x, by - 5, to, by - 5)}`;
    }
    return `M${points(a.x, ay - 5)}C${points(a.x - out, ay - 5, b.x - out, by + 5, b.x, by + 5)}`;
  }
  if (b.column > a.column) {
    const [from, to] = [a.x + a.width, b.x];
    // Straight on past wider ones in the column, then across.
    const middle = Math.max(from, to - GAP_X);
    const bend = (to - middle) / 2;
    return `M${points(from, ay)}L${points(middle, ay)}C${points(middle + bend, ay, to - bend, by, to, by)}`;
  }
  const [from, to] = [a.x, b.x + b.width];
  const bend = Math.max(30, Math.min(90, (from - to) / 2));
  return `M${points(from, ay + 5)}C${points(from - bend, ay + 5, to + bend, by + 5, to, by + 5)}`;
}
