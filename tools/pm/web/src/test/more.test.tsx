import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, expect, test } from "vitest";
import type { Cost, Pool, Run } from "../api/more";
import type { TransitionRow, WorkflowAnswer } from "../api/types";
import { routeTree } from "../routes";
import { head, workflow } from "./fixture";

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

const now = head.read_at;
const run = (id: string, more: Partial<Run>): Run => ({ id, issue: /^[TB]\d+$/.test(id) ? id : null, title: null, request: id, what: "提交前检查", machine: "i-0123456789abcdef0", asked: now - 600, began: now - 540, ended: null, exit_code: null, lost: false, ...more });
const pool: Pool = {
  head, reported: now - 30, from: now - 7200, spent: 9.2, limit: 45, most: 7, hours: 3,
  machines: [
    { id: "i-0123456789abcdef0", cores: 32, state: "running", since: now - 3600, until: now + 6120, answers: true, processor: 64, load: 48, most: 96, places: 5, memory_free_gb: 51.4, disk_percent: 78, held: "b308", runs: [run("T0001", {})], history: [[now - 120, 10], [now - 60, 48]] },
    { id: "i-0fedcba9876543210", cores: 8, state: "running", since: now - 60, until: now + 10740, answers: false, processor: null, load: null, most: 24, places: 2, memory_free_gb: null, disk_percent: null, held: null, runs: [], history: [] },
  ],
  queue: [run("B309", { began: null, machine: null, asked: now - 180, what: "整批测试" })],
  problems: [{ number: 1, kind: "disk", of: "i-0123456789abcdef0", since: now - 300 }],
  recent: [run("T0002", { ended: now - 60, exit_code: 1 }), run("trial", { ended: now - 90, lost: true })], ended: 40, today: [{ machine: "i-0123456789abcdef0", runs: 12, hours: 3.25 }],
};

test("a test machine shows its load, what runs on it and until when; what is not known stays empty", async () => {
  answers["/api/pool"] = pool;
  open("/pool");
  const [, one, two] = within(await screen.findByRole("region", { name: "机器" })).getAllByRole("row").map((r) => r.textContent);
  expect(one).toMatch(/i-01234567.*32 核，给交付 308 保留.*64%51 GB78%.*还有 102 分钟.*T0001 提交前检查 9 分钟/);
  expect(two).toMatch(/没有回应还没有数据.*没有$/);
  expect(two).not.toMatch(/%|GB/);
  expect(screen.getByRole("meter", { name: "今天的美元" }).getAttribute("aria-valuenow")).toBe("9.2");
  expect(screen.getByRole("region", { name: "排队" }).textContent).toMatch(/交付 309 整批测试 等了 3 分钟/);
  expect(screen.getByRole("region", { name: "要处理的问题" }).textContent).toMatch(/磁盘快满了/);
  expect(screen.getByText("没有成功（1）")).toBeTruthy();
  expect(screen.getByText("没有记录")).toBeTruthy();
  expect(screen.queryByText(/没有上报/)).toBeNull();
});

test("an old report is told, not shown as the state of now", async () => {
  answers["/api/pool"] = { ...pool, reported: now - 600 };
  open("/pool");
  expect(await screen.findByText(/超过 3 分钟没有上报/)).toBeTruthy();
});

const cost: Cost = {
  head, day: "2027-01-01", today: true, days: [{ day: "2026-12-30", usd: null, output: 2_000_000 }, { day: "2026-12-31", usd: 44.78, output: 4_000_000 }, { day: "2027-01-01", usd: 9.2, output: 3_100_000 }], limit: 45,
  usd: 9.2, hours: 29.8, agents: 64, input: 4460, output: 3_100_000, cache_read: 822_194_633, cache_write: 87_279_479, tool_uses: 3177, unknown: 2,
  items: [
    { id: "T0001", issue: "T0001", title: "文件名", hours: 1.9, usd: 0.585, output: 126_247, cache_read: 42_551_908, tool_uses: 93 },
    { id: "B308", issue: "B308", title: null, hours: 3.46, usd: 1.067, output: null, cache_read: null, tool_uses: null },
    { id: "", issue: null, title: null, hours: null, usd: null, output: 5000, cache_read: 10, tool_uses: 1 },
  ],
  roles: [{ id: "java-engineer", label: "Java 工程师", agents: 3, output: 131_198, cache_read: 1, tool_uses: 1 }],
};

test("the cost of a day stands by issue; what is not recorded is no zero", async () => {
  answers["/api/cost"] = cost;
  open("/cost");
  const rows = within(await screen.findByRole("region", { name: "按事项" })).getAllByRole("row").map((r) => within(r).queryAllByRole("cell").map((c) => c.textContent));
  expect(rows).toContainEqual(["T0001 文件名", "0.58", "1.9h", "0.1M", "42.6M", "93"]);
  expect(rows).toContainEqual(["交付 308", "1.07", "3.5h", "", "", ""]);
  expect(rows).toContainEqual(["没有写事项的成员", "", "", "5k", "10", "1"]);
  const money = within(screen.getByRole("region", { name: "测试机，美元" }));
  expect(money.getAllByRole("button").map((b) => b.getAttribute("aria-label"))).toEqual(["12-31 44.78", "01-01 9.20"]);
  expect(screen.getByText(/测试机的美元从 12-31 开始有记录/)).toBeTruthy();
  expect(screen.getByText(/有 2 个数量没有记录/)).toBeTruthy();
});
