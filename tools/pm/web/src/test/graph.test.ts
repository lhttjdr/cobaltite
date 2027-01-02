import { expect, test } from "vitest";
import type { GraphItem } from "../api/code";
import { groupControl, groupData, programsOf } from "../code/graph";

test("programs are the Module symbols; nested programs are joined with /", () => {
  const symbols = [
    { name: "OUTER", kind: 2, children: [{ name: "INNER", kind: 2, children: [] }, { name: "PARA", kind: 6 }] },
    { name: "OTHER", kind: 2 },
    { name: "DATA", kind: 13 },
  ];
  expect(programsOf(symbols)).toEqual(["OUTER", "OUTER/INNER", "OTHER"]);
  expect(programsOf([{ name: "COPYBOOK", kind: 13 }])).toEqual([]);
});

const node = (id: string, label: string, properties: Record<string, unknown>): GraphItem => ({ type: "node", id, labels: [label], properties });
const edge = (label: string, start: string, end: string, properties: Record<string, unknown> = {}): GraphItem => ({
  type: "relationship",
  label,
  start: { id: start },
  end: { id: end },
  properties,
});

test("control flow groups blocks by paragraph with its statements in order and FLOWS_TO cases", () => {
  const nodes = [
    node("program:P", "Program", { name: "PAYROLL" }),
    node("paragraph:P/MAIN", "Paragraph", { name: "MAIN" }),
    node("paragraph:P/END-PARA", "Paragraph", { name: "END-PARA" }),
    node("block:1", "BasicBlock", { statements: ["statement:1", "statement:2"] }),
    node("block:2", "BasicBlock", { statements: ["statement:3"] }),
    node("statement:1", "Statement", { verb: "MOVE", text: "MOVE 1 TO A", line: 5 }),
    node("statement:2", "Statement", { verb: "DISPLAY", text: "DISPLAY A", line: 6 }),
    node("statement:3", "Statement", { verb: "GOBACK", text: "GOBACK", line: 9 }),
  ];
  const edges = [
    edge("HAS_BLOCK", "paragraph:P/MAIN", "block:1"),
    edge("HAS_BLOCK", "paragraph:P/END-PARA", "block:2"),
    edge("FLOWS_TO", "block:1", "block:2", { case: "next" }),
    edge("FLOWS_TO", "block:2", "block:1", { case: "go-to:1" }),
  ];
  const control = groupControl(nodes, edges);
  expect(control.groups.map((g) => g.name)).toEqual(["MAIN", "END-PARA"]);
  expect(control.groups[0]!.blocks[0]!.statements).toEqual([
    { id: "statement:1", verb: "MOVE", text: "MOVE 1 TO A", line: 5 },
    { id: "statement:2", verb: "DISPLAY", text: "DISPLAY A", line: 6 },
  ]);
  expect(control.groups[0]!.blocks[0]!.edges).toEqual([{ case: "next", target: "block:2", targetLabel: "GOBACK" }]);
  expect(control.groups[1]!.blocks[0]!.edges[0]!.case).toBe("go-to:1");
});

test("data flow lists USES edges and Definitions with writes and reads", () => {
  const nodes = [
    node("statement:1", "Statement", { verb: "MOVE", text: "MOVE 1 TO A", line: 5 }),
    node("statement:2", "Statement", { verb: "DISPLAY", text: "DISPLAY A", line: 6 }),
    node("item:A", "DataItem", { name: "A", line: 3 }),
    node("definitions:1", "Definitions", { item: "item:A" }),
  ];
  const edges = [
    edge("USES", "statement:1", "item:A", { access: "write" }),
    edge("USES", "statement:2", "item:A", { access: "read" }),
    edge("DEFINES_INTO", "statement:1", "definitions:1"),
    edge("REACHES", "definitions:1", "statement:2"),
  ];
  const data = groupData(nodes, edges);
  expect(data.uses.map((u) => [u.statement.text, u.itemName, u.access])).toEqual([
    ["MOVE 1 TO A", "A", "write"],
    ["DISPLAY A", "A", "read"],
  ]);
  expect(data.definitions).toHaveLength(1);
  const definition = data.definitions[0]!;
  expect([definition.itemName, definition.writes.map((w) => w.text), definition.reads.map((r) => r.text)]).toEqual(["A", ["MOVE 1 TO A"], ["DISPLAY A"]]);
});
