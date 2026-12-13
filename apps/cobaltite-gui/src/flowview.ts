// The flow of control between the sections and paragraphs of a program.
import type { FlowNode, Place, ProgramFlow } from "./api";
import { h } from "./dom";
import { layoutFlow } from "./flowlayout";
import { legend, lines, ProgramGraph, widthsOf, type GraphNode, type Picture } from "./graph";
import { t } from "./i18n";

export const nameOf = (n: FlowNode): string => n.name ?? t.flow.first;

export class FlowView extends ProgramGraph {
  constructor(goTo: (place: Place) => void) {
    super(goTo, t.flow.none, h("span", { class: "flow-legend" },
      legend("perform", "PERFORM"), legend("goto", "GO TO"), legend("next", t.flow.next),
      h("span", {}, `▶ ${t.flow.entry}`), h("span", {}, `■ ${t.flow.ends}`), h("span", { class: "flow-dead" }, t.flow.dead)));
  }

  protected boxOf(node: number): number {
    return node;
  }

  protected draw(flow: ProgramFlow): Picture {
    const nodes = flow.nodes.map((n): GraphNode => ({
      label: nameOf(n),
      suffix: n.is_section ? "SECTION" : undefined,
      cls: `${n.is_section ? "section" : ""} ${n.reached ? "" : "dead"}`,
      entry: n.entry || n.declarative,
      ends: n.ends,
      about: [nameOf(n) + (n.place.line === null ? "" : ` · ${t.line(n.place.line)}`), n.entry && t.flow.entry,
        n.declarative && t.flow.declarative, n.ends && t.flow.ends, !n.reached && t.flow.dead].filter(Boolean).join("\n"),
      place: n.place,
    }));
    const { boxes, paths, width, height } = layoutFlow(flow, widthsOf(nodes));
    const links = flow.links.map((l, i) => {
      const [from, to] = [nodes[l.from].label, nodes[l.to].label];
      const through = l.through === null ? "" : ` THRU ${nodes[l.through].label}`;
      const what = l.kind === "next" ? `${from} → ${to}\n${t.flow.next}` : `${from} → ${l.kind === "goto" ? "GO TO" : "PERFORM"} ${to}${through}`;
      return {
        from: l.from, to: l.to, d: paths[i], places: l.places, arrows: { from: false, to: true },
        cls: `${l.kind}${l.reached ? "" : " dead"}`, about: [what, lines(l.places)].filter(Boolean).join("\n"),
      };
    });
    return { nodes, boxes, links, width, height };
  }
}
