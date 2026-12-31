import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, expect, test } from "vitest";
import type { TransitionRow, WorkflowAnswer } from "../api/types";
import { routeTree } from "../routes";
import { workflow } from "./fixture";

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

test("the menu has every page", async () => {
  open("/nowhere");
  const menu = within(await screen.findByRole("navigation", { name: "主菜单" }));
  expect(menu.getAllByRole("link").map((l) => l.textContent)).toEqual(["首页", "待办清单", "Sprint 看板", "时间线", "成本", "测试机", "知识", "工作流"]);
});

const move = (id: string, label: string, from: string[], to: string, roles: string[], more: Partial<TransitionRow> = {}): TransitionRow => ({ id, label, from, to, roles, needs: [], counts: false, ...more });
const flows: WorkflowAnswer = {
  ...workflow,
  text: '# remark\n[groups]\nauthors = ["internal-designer", "docs-writer"]\n\n[[state]]\nid = "todo"\n',
  states: [...workflow.states, { id: "dropped", label: "不做", category: "out", column: null }],
  kinds: [{ id: "push", label: "推送" }],
  roles: [{ id: "human", label: "用户" }, { id: "internal-designer", label: "设计师" }],
  workflows: [
    {
      name: "default", label: "默认", kinds: [], start: "todo", states: ["todo", "doing", "review", "done", "dropped"],
      transitions: [
        move("start", "开始", ["todo"], "doing", ["human", "internal-designer", "docs-writer"], { needs: ["own", "free"] }),
        move("return", "退回修改", ["review"], "doing", ["human"], { needs: ["reason"], counts: true }),
        move("leave_out", "不做", ["todo", "doing"], "dropped", ["internal-designer"]),
      ],
    },
    { name: "push", label: "推送", kinds: ["push"], start: "todo", states: ["todo", "done"], transitions: [move("push", "推送", ["todo"], "done", ["human"])] },
  ],
};

test("the workflow of the file stands beside its text: states, who may do what, and what it needs", async () => {
  answers["/api/workflow"] = flows;
  open("/workflow");
  const picture = await screen.findByRole("img", { name: "默认的状态图" });
  for (const word of ["待办", "进行中", "评审中", "完成", "退回修改"]) expect(picture.textContent).toContain(word);
  expect(picture.querySelectorAll(".way")).toHaveLength(4);
  const rows = screen.getAllByRole("row").map((r) => within(r).queryAllByRole("cell").map((c) => c.textContent));
  expect(rows).toContainEqual(["开始", "待办 → 进行中", "用户、成员", "任务是自己的，没有受阻"]);
  expect(rows).toContainEqual(["退回修改", "评审中 → 进行中", "用户", "写原因，算一次退回"]);
  expect(rows).toContainEqual(["不做", "待办、进行中 → 不做", "设计师", "没有"]);
  expect(screen.getByLabelText("workflow.toml").textContent).toContain('id = "todo"');
  fireEvent.click(screen.getByRole("radio", { name: "推送" }));
  expect(await screen.findByRole("img", { name: "推送的状态图" })).toBeTruthy();
  expect(screen.getByText("用于：推送")).toBeTruthy();
});
