/** Reading a `cobaltite analyze` graph for the CFG/DFD panel (DESIGN.md 9.14): programs, blocks, data flow. */

import type { GraphItem } from "../api/code";
import type { LspSymbol } from "./lsp";

/** Module symbols; a nested program is joined to its parent by `/` (OUTER/INNER). */
export function programsOf(symbols: LspSymbol[]): string[] {
  const found: string[] = [];
  const walk = (list: LspSymbol[], parent: string | null) => {
    for (const symbol of list) {
      if (symbol.kind === 2) {
        const name = parent ? `${parent}/${symbol.name}` : symbol.name;
        found.push(name);
        walk(symbol.children ?? [], name);
      } else {
        walk(symbol.children ?? [], parent);
      }
    }
  };
  walk(symbols, null);
  return found;
}

export interface StatementView {
  id: string;
  verb: string;
  text: string;
  line: number | null;
}

export interface FlowEdgeView {
  case: string;
  target: string;
  targetLabel: string;
}

export interface BlockView {
  id: string;
  statements: StatementView[];
  edges: FlowEdgeView[];
}

export interface ParagraphGroup {
  name: string;
  blocks: BlockView[];
}

export interface ControlFlow {
  groups: ParagraphGroup[];
}

export interface UseView {
  statement: StatementView;
  item: string;
  itemName: string;
  itemLine: number | null;
  access: string;
}

export interface DefinitionView {
  id: string;
  item: string;
  itemName: string;
  writes: StatementView[];
  reads: StatementView[];
}

export interface DataFlow {
  uses: UseView[];
  definitions: DefinitionView[];
}

const props = (item: GraphItem | undefined): Record<string, unknown> => item?.properties ?? {};
const labels = (item: GraphItem | undefined): string[] => item?.labels ?? [];

function statementOf(id: string, nodes: Map<string, GraphItem>): StatementView {
  const node = nodes.get(id);
  const p = props(node);
  return {
    id,
    verb: typeof p.verb === "string" ? p.verb : "",
    text: typeof p.text === "string" ? p.text : id,
    line: typeof p.line === "number" ? p.line : null,
  };
}

function indexById(items: GraphItem[]): Map<string, GraphItem> {
  const map = new Map<string, GraphItem>();
  for (const item of items) if (item.id) map.set(item.id, item);
  return map;
}

/** Each BasicBlock with its statements in order and its FLOWS_TO edges, grouped by what HAS_BLOCK joins it to. */
export function groupControl(nodes: GraphItem[], edges: GraphItem[]): ControlFlow {
  const byId = indexById(nodes);
  const blocks = nodes.filter((n) => labels(n).includes("BasicBlock"));
  const owner = new Map<string, GraphItem | undefined>();
  for (const edge of edges) {
    if (edge.label === "HAS_BLOCK" && edge.end?.id && edge.start?.id) {
      owner.set(edge.end.id, byId.get(edge.start.id));
    }
  }
  const flow = (id: string) => {
    const out: FlowEdgeView[] = [];
    for (const edge of edges) {
      if (edge.label !== "FLOWS_TO" || edge.start?.id !== id) continue;
      const target = edge.end?.id ?? "";
      const block = byId.get(target);
      const ids = Array.isArray(props(block).statements) ? (props(block).statements as unknown[]) : [];
      const firstId = typeof ids[0] === "string" ? ids[0] : "";
      const first = firstId ? statementOf(firstId, byId) : null;
      const p = props(edge);
      out.push({
        case: typeof p.case === "string" ? p.case : "",
        target,
        targetLabel: first ? first.text : target,
      });
    }
    return out;
  };
  const groups: ParagraphGroup[] = [];
  const groupOf = new Map<string, ParagraphGroup>();
  for (const block of blocks) {
    const id = block.id ?? "";
    const source = owner.get(id);
    const sourceName = typeof props(source).name === "string" ? (props(source).name as string) : null;
    const name = sourceName ?? "未分组";
    let group = groupOf.get(source?.id ?? name);
    if (!group) {
      group = { name, blocks: [] };
      groupOf.set(source?.id ?? name, group);
      groups.push(group);
    }
    const ids = Array.isArray(props(block).statements) ? (props(block).statements as unknown[]) : [];
    const statements = ids.filter((x): x is string => typeof x === "string").map((sid) => statementOf(sid, byId));
    group.blocks.push({ id, statements, edges: flow(id) });
  }
  return { groups };
}

/** USES edges and each Definitions vertex with the writes reaching it and the reads it reaches. */
export function groupData(nodes: GraphItem[], edges: GraphItem[]): DataFlow {
  const byId = indexById(nodes);
  const itemOf = (id: string) => {
    const node = byId.get(id);
    const p = props(node);
    return {
      item: id,
      itemName: typeof p.name === "string" ? p.name : id,
      itemLine: typeof p.line === "number" ? p.line : null,
    };
  };
  const uses: UseView[] = [];
  for (const edge of edges) {
    if (edge.label !== "USES" || !edge.start?.id || !edge.end?.id) continue;
    const p = props(edge);
    const item = itemOf(edge.end.id);
    uses.push({
      statement: statementOf(edge.start.id, byId),
      item: item.item,
      itemName: item.itemName,
      itemLine: item.itemLine,
      access: typeof p.access === "string" ? p.access : "",
    });
  }
  const definitions: DefinitionView[] = [];
  for (const node of nodes) {
    if (!labels(node).includes("Definitions")) continue;
    const id = node.id ?? "";
    const p = props(node);
    const itemId = typeof p.item === "string" ? p.item : "";
    const item = itemOf(itemId);
    const writes: StatementView[] = [];
    const reads: StatementView[] = [];
    for (const edge of edges) {
      if (edge.label === "DEFINES_INTO" && edge.end?.id === id && edge.start?.id) {
        writes.push(statementOf(edge.start.id, byId));
      }
      if (edge.label === "REACHES" && edge.start?.id === id && edge.end?.id) {
        reads.push(statementOf(edge.end.id, byId));
      }
    }
    definitions.push({ id, item: item.item, itemName: item.itemName, writes, reads });
  }
  return { uses, definitions };
}
