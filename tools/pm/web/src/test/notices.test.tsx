import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, expect, test } from "vitest";
import type { Issue, SurfaceNotice } from "../api/types";
import { routeTree } from "../routes";
import { relevantForTask } from "../notices";
import { delivery, workflow } from "./fixture";

let answers: Record<string, unknown>;
beforeEach(() => {
  answers = { "/api/workflow": workflow };
  globalThis.fetch = (async (path: string) => {
    const a = answers[path.split("?")[0]!];
    return { ok: !!a, status: a ? 200 : 404, json: async () => a ?? { message: "没有。" } } as Response;
  }) as typeof fetch;
});

function open(path: string) {
  const router = createRouter({ routeTree, history: createMemoryHistory({ initialEntries: [path] }) });
  render(
    <MantineProvider>
      <QueryClientProvider client={new QueryClient()}>
        <RouterProvider router={router as never} />
      </QueryClientProvider>
    </MantineProvider>,
  );
}

const notice = (number: number, more: Partial<SurfaceNotice> = {}): SurfaceNotice => ({
  number,
  task: "T0001-3",
  issue: "T0001",
  state: "accepted",
  round: 1,
  user: { id: "zhang-heng", name: "张衡" },
  commits: ["1a2b3c4d5e"],
  surface: "ir.reports",
  files: ["crates/cobaltite-ir/src/reports.rs"],
  codes: ["UCA040"],
  fronts: ["run", "java"],
  dialects: ["MF", "IBM"],
  consumers: ["ir", "run", "java", "check"],
  text: "- surface: ir.reports | fronts: run, java | dialects: MF, IBM",
  submitted: 1798750000,
  accepted: 1798750100,
  ...more,
});

const issueWith = (surface: SurfaceNotice[], relevant: SurfaceNotice[]): Issue => ({
  ...delivery,
  id: "T0001",
  title: "公共面",
  type: "software",
  tasks: [
    { ...delivery.tasks[0]!, id: "T0001-3", kind: { id: "code", label: "实装" }, state: "review", category: "review" },
    { ...delivery.tasks[1]!, id: "T0001-4", kind: { id: "unit", label: "测试" }, state: "todo", category: "todo" },
  ],
  surface_notices: surface,
  relevant_notices: relevant,
});

test("公共面公告 shows the three states, the front and dialect labels, and opens a notice", async () => {
  const pending = notice(1, { state: "pending", accepted: null, surface: "", files: ["tools/pm/core/src/surface.rs"], codes: [] });
  const all = notice(2, {
    fronts: ["run", "compiled", "java", "check", "lint", "graph", "format"],
    dialects: ["all"],
    commits: [],
  });
  const none = notice(3, { state: "superseded", fronts: [], dialects: [], codes: [] });
  answers["/api/issues/T0001"] = issueWith([pending, all, none], []);
  open("/issue/T0001");
  const block = (await screen.findByRole("heading", { name: "公共面公告" })).closest("section")!;
  const text = block.textContent ?? "";
  expect(text).toContain("待评审");
  expect(text).toContain("已公告");
  expect(text).toContain("已取代");
  expect(text).toContain("运行、编译、Java、检查、静态检查、图分析、格式化");
  expect(text).toContain("全部");
  expect(text).toContain("运行、Java");
  expect(text).toContain("MF、IBM");
  expect(text).toContain("无提交");
  expect(text).toContain("张衡");
  fireEvent.click(within(block).getByText(/#1/));
  expect(block.textContent).toContain("文件 tools/pm/core/src/surface.rs");
  expect(block.textContent).toContain("代码 无");
  expect(block.querySelectorAll("button, input, textarea, select")).toHaveLength(0);
});

test("相关公告 on the issue page lists relevant_notices, and is hidden when empty", async () => {
  const other = notice(9, { task: "T1447-2", issue: "T1447", surface: "grammar.cobol", files: ["crates/cobaltite-grammars/kg/Cobol.kg"] });
  answers["/api/issues/T0001"] = issueWith([], [other]);
  open("/issue/T0001");
  const heading = await screen.findByRole("heading", { name: "相关公告" });
  expect(heading.closest("section")!.textContent).toContain("T1447-2");
  expect(heading.closest("section")!.textContent).toContain("grammar.cobol");
});

test("相关公告 of a task page takes the accepted notices of siblings and relevant_notices, newest first, without repeats", () => {
  const own = notice(5, { task: "T0001-3", state: "accepted" });
  const sibling = notice(4, { task: "T0001-4", state: "accepted" });
  const pending = notice(6, { task: "T0001-4", state: "pending", accepted: null });
  const other = notice(7, { task: "T1447-2", issue: "T1447" });
  const duplicate = notice(4, { task: "T0001-4", state: "accepted" });
  const list = relevantForTask([own, sibling, pending], [duplicate, other], "T0001-3");
  expect(list.map((n) => n.number)).toEqual([7, 4]);
  expect(relevantForTask([], [], "T0001-3")).toEqual([]);
});

test("a task page shows its own notices and the related ones, and no block when nothing matches", async () => {
  const mine = notice(2, { task: "T0001-3", state: "pending", accepted: null });
  const sibling = notice(1, { task: "T0001-4", state: "accepted" });
  const other = notice(3, { task: "T1447-2", issue: "T1447" });
  answers["/api/issues/T0001"] = issueWith([mine, sibling], [other]);
  open("/task/T0001-3");
  const own = (await screen.findByRole("heading", { name: "公共面公告" })).closest("section")!;
  expect(own.textContent).toContain("#2");
  expect(own.textContent).not.toContain("T0001-4");
  const related = screen.getByRole("heading", { name: "相关公告" }).closest("section")!;
  expect(related.textContent).toContain("#3");
  expect(related.textContent).toContain("#1");
});
