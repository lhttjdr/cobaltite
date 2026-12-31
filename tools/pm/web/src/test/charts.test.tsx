import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, expect, test } from "vitest";
import type { Ages, Burn, BurnPoint, Returns, Sums, Waiting } from "../api/charts";
import type { Step, WbsItem } from "../api/charts-new";
import { ticksOf } from "../chart";
import { rowsOf } from "../path";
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
const rows = (box: HTMLElement) => within(box).getAllByRole("row", { hidden: true }).map((r) => within(r).queryAllByRole("cell", { hidden: true }).map((c) => c.textContent));

const now = new Date(2027, 0, 1, 12).getTime() / 1000;
const states = { todo: 1, doing: 1, review: 0, ready: 0, done: 5, dropped: 0 };
const point = (days: number, count: number[], hours: number[]): BurnPoint => {
  const sums = ([left, added, done, dropped]: number[]) => ({ left, added, done, dropped }) as Sums;
  const all = { count: sums(count), hours: sums(hours), states };
  return { at: now - days * 86400, all, high: { ...all, count: sums([1, 0, 9, 0]) } };
};
const burn: Burn = {
  head: { ...head, read_at: now },
  points: [point(4, [10, 0, 0, 0], [20, 0, 0, 0]), point(3, [10, 0, 0, 0], [20, 0, 0, 0]), point(1, [12, 20, 18, 0], [30, 40, 30, 0]), point(0, [15, 35, 29, 1], [33.5, 50, 36.5, 0])],
  without_estimate: { all: 2, high: 0 },
  sprint: { id: "2027-01-01", begin: now - 3 * 3600, end: now + 21 * 3600, goal: "推送 309", issues: 2, without_estimate: 1, points: [{ at: now - 3 * 3600, count: 2, hours: 8 }, { at: now, count: 1, hours: 5 }] },
};

test("clean steps on the axis", () => {
  expect(ticksOf(309)).toEqual([0, 100, 200, 300, 400]);
  expect(ticksOf(3)).toEqual([0, 1, 2, 3]);
  expect(ticksOf(0)).toEqual([0, 1]);
});

test("the burn chart says in words how it goes and when it ends", async () => {
  answers["/api/burn"] = burn;
  open("/burn");
  expect(await screen.findByText("待办在增加：最近 24 小时新增 15，完成 11，不做 1，还剩 15。")).toBeTruthy();
  // 29 in 3 days, 15 are left: a day and a half.
  expect(document.body.textContent).toMatch(/不再新增的话，01-03 做完；但每天也在新增 12，照现在的增减做不完/);
  const whole = screen.getByRole("region", { name: "整体" });
  // 剩余 alone; the forecasts without anything new, and with what comes and goes now.
  expect(whole.querySelectorAll(".chart .line-of")).toHaveLength(1);
  expect(whole.querySelectorAll(".chart path.guide")).toHaveLength(2);
  expect(within(whole).getByText("照现在的增减")).toBeTruthy();
  expect(rows(whole)).toContainEqual(["01-01", "15", "15", "11", "1"]);
  fireEvent.keyDown(whole.querySelector(".chart")!, { key: "ArrowLeft" });
  expect(within(whole).getByRole("status").textContent).toMatch(/01-01 12:00.*15 剩余$/);
  fireEvent.click(within(screen.getByRole("radiogroup", { name: "单位" })).getByRole("radio", { name: "工时" }));
  expect(await screen.findByText(/待办在增加：最近 24 小时新增 10h，完成 6.5h，还剩 33.5h/)).toBeTruthy();
  expect(screen.getByText(/有 2 个事项没有估算/)).toBeTruthy();
});

test("the burn-up has the whole and what is done; what lies between them is left", async () => {
  answers["/api/burn"] = burn;
  open("/burnup");
  expect(await screen.findByText("剩余在变多：最近 24 小时多了 3，现在 15。")).toBeTruthy();
  expect(document.body.textContent).toMatch(/高优先级完成 0 : 新增 0；全部完成 11 : 新增 15，每完成 1 个新增 1.4 个。/);
  const box = screen.getByRole("region", { name: "燃起" });
  expect(box.querySelectorAll(".chart .line-of")).toHaveLength(2);
  // 10 were there, 35 came, 1 is not done: 44, of which 29 are finished.
  expect(rows(box)).toContainEqual(["01-01", "44", "29", "15"]);
  expect([...box.querySelectorAll("svg .end-text")].map((t) => t.textContent)).toEqual(["总量 44", "完成 29", "剩余 15"]);
  fireEvent.keyDown(box.querySelector(".chart")!, { key: "ArrowLeft" });
  expect(within(box).getByRole("status").textContent).toMatch(/44 总量29 完成15 剩余/);
});

test("a sprint shows its ideal and its real line, or why there is none", async () => {
  answers["/api/burn"] = burn;
  open("/burn");
  const sprint = await screen.findByRole("region", { name: "Sprint 01-01" });
  expect(sprint.querySelectorAll(".chart path.guide")).toHaveLength(1);
  expect(rows(sprint)).toContainEqual(["01-01 12:00", "1", "5h"]);
  // 8 hours at the begin, 3 of 24 hours are over: 7 should be left.
  expect(sprint.textContent).toMatch(/目标：推送 309还剩 5h，按理想应该剩 7h：快了 2h。/);
  expect(sprint.textContent).toMatch(/有 1 个事项没有估算/);
});

test.each([
  [{ begin: now + 60, points: [] }, /开始，那时起才有数据/],
  [{ begin: now - 60, issues: 0, points: [] }, /还没有给这个 Sprint 选事项/],
])("no line for a sprint %#", async (more, words) => {
  answers["/api/burn"] = { ...burn, sprint: { ...burn.sprint, ...more } };
  open("/burn");
  expect((await screen.findByRole("region", { name: "Sprint 01-01" })).textContent).toMatch(words);
});

test("each day has what came and what was finished; the table has it all", async () => {
  answers["/api/burn"] = burn;
  open("/daily");
  expect(await screen.findByText("昨天新增 20，完成 18：待办多了 2。")).toBeTruthy();
  expect(document.body.textContent).toMatch(/今天到 12:00 新增 15，完成 11/);
  const box = screen.getByRole("region", { name: "每天" });
  expect(rows(box)).toContainEqual(["01-01", "15", "11", "1", "+3", "15"]);
  fireEvent.focus(within(box).getByLabelText("01-01：新增 15，完成 11"));
  expect(within(box).getByRole("status").textContent).toMatch(/15 新增11 完成不做 1，待办多了 3/);
});

test("the flow names the state in which the work piles up", async () => {
  const last = burn.points.at(-1)!;
  const grown = { ...last, all: { ...last.all, states: { ...states, todo: 9, review: 2, done: 8 } } };
  answers["/api/burn"] = { ...burn, points: [...burn.points.slice(0, -1), grown] };
  open("/flow");
  expect(await screen.findByText("「待办」堆得最多：12-28 以来多了 8 个，现在 9 个。")).toBeTruthy();
  const box = screen.getByRole("region", { name: "累积流量" });
  expect(box.querySelectorAll(".chart path.area")).toHaveLength(5);
  // 完成 counts from the begin of the picture.
  expect(rows(box)).toContainEqual(["01-01", "9", "1", "2", "0", "3"]);
});

const returns: Returns = {
  head: burn.head, begin: now - 3 * 86400,
  kinds: [{ id: "design", label: "设计", reviewed: 10, first: 2, returned: 12 }, { id: "code", label: "实装", reviewed: 10, first: 6, returned: 5 }, { id: "it", label: "集成测试", reviewed: 1, first: 0, returned: 1 }],
  days: [{ day: "2026-12-31", reviewed: 21, first: 8, returned: 18 }], causes: [{ id: "case", label: "漏了情形", count: 1 }, { id: "docs", label: "文档没有同步", count: 1 }], unnamed: 1,
  items: [
    { at: now, issue: "T0001", task: "T0001-2", title: "文件名", kind: "design", causes: ["case"], text: "row missing" },
    { at: now, issue: "T0002", task: "T0002-3", title: "索引文件", kind: "code", causes: ["docs"], text: "guide" },
    { at: now, issue: "T0002", task: "T0002-2", title: "索引文件", kind: "design", causes: [], text: "something" },
  ],
};

test("returns: who passes at the first review, and of what the returns speak; a row narrows the rest", async () => {
  answers["/api/returns"] = returns;
  open("/returns");
  // One review says nothing about a kind of work.
  expect(await screen.findByText("第一次评审就通过的占 38%，设计最低，是 20%。")).toBeTruthy();
  expect(document.body.textContent).toMatch(/以来退回 18 次，其中设计 12 次/);
  const opinions = screen.getByRole("region", { name: "退回的意见" });
  expect(within(opinions).getAllByRole("row")).toHaveLength(3);
  fireEvent.click(screen.getByRole("button", { name: /^设计/ }));
  expect(within(opinions).getAllByRole("row")).toHaveLength(2);
  expect(screen.getByRole("region", { name: "按原因" }).textContent).toMatch(/漏了情形1.*文档没有同步0.*1 次归不进去/);
  fireEvent.click(screen.getByRole("button", { name: /^漏了情形/ }));
  expect(opinions.textContent).toMatch(/设计，漏了情形，1 次.*T0001-2 设计文件名row missing/);
});

const item = (id: string, hours: number, more: Partial<Waiting>): Waiting => ({ id, title: `标题 ${id}`, high: false, state: "doing", since: now - hours * 3600, begun: null, at_least: false, task: null, reason: null, waits: [], ...more });

test("what takes longer than 85 % of the others did is named, and what is blocked with its reason", async () => {
  const ages: Ages = {
    head: burn.head, begin: now - 10 * 86400, took: { count: 40, median: 5, most: 17 },
    items: [item("T0001", 20, { task: { id: "T0001-2", kind: "设计", state: "doing", since: now - 3600, held: false } }), item("T0002", 3, {}), item("T0003", 240, { state: "blocked", at_least: true, reason: "等手册" }), item("T0004", 60, { state: "todo" })],
  };
  answers["/api/ages"] = ages;
  open("/ages");
  expect(await screen.findByText("在做的 2 个事项里，1 个做得太久；受阻 1 个，最久的 10 天以上。")).toBeTruthy();
  expect(screen.getByText(/超过 17 小时算太久：最近 7 天做完的 40 个事项/)).toBeTruthy();
  const list = screen.getByRole("region", { name: "事项" });
  const cells = () => within(list).getAllByRole("row").slice(1).map((r) => r.textContent);
  expect(cells()).toEqual(["20 小时 太久T0001 标题 T0001设计 进行中 1 小时，现在没有成员在做", "3 小时T0002 标题 T0002等下一个任务开始"]);
  fireEvent.click(screen.getByRole("radio", { name: "受阻 1" }));
  expect(cells()).toEqual(["10 天以上T0003 标题 T0003等手册"]);
  expect(screen.getByRole("region", { name: "停留多久" }).textContent).toMatch(/7 天以上1/);
});

test("estimates: the middle of real and estimated hours, by role and size; what is missing is counted", async () => {
  const one = (n: number, estimate: number, worked: number, more = {}) => ({ id: `T00${n}`, title: `标题 ${n}`, role: { id: "java-engineer", label: "Java 工程师" }, size: "S", estimate, worked, over: now - 3600, ...more });
  const items = [one(11, 2, 1), one(12, 2, 1), one(13, 2, 1), one(14, 2, 2), one(15, 2, 5), one(16, 1, 9, { role: null, size: "L", over: now - 20 * 86400 })];
  answers["/api/estimates"] = { head: burn.head, items, finished: 10, without_estimate: 1, without_hours: 3, begin: now - 30 * 86400 };
  open("/estimates");
  expect(await screen.findByText("估得偏多：实际用时一般是估算的 50%。")).toBeTruthy();
  expect(document.body.textContent).toMatch(/5 个做完的事项里，1 个（20%）和估算相差不到四分之一。一共估 10h，实际 10h/);
  expect(screen.getByRole("region", { name: "按角色" }).textContent).toMatch(/Java 工程师50%5 个/);
  expect(within(screen.getByRole("region", { name: "超出最多的" })).getAllByRole("row")).toHaveLength(2);
  expect(screen.getByText(/做完的 10 个事项里，3 个没有写实际用时，1 个没有估算/)).toBeTruthy();
  fireEvent.click(screen.getByRole("radio", { name: "全部" }));
  expect(screen.getByRole("region", { name: "超出最多的" }).textContent).toMatch(/T0016 标题 16/);
  // One of size L alone says nothing.
  expect(screen.getByRole("region", { name: "按大小" }).textContent).not.toContain("L");
});

test("load: where the issues waited longest, who is at work, and the queue before the reviewers", async () => {
  const ref = (id: string, hours: number) => ({ id, title: `标题 ${id}`, kind: "设计", since: now - hours * 3600 });
  answers["/api/load"] = {
    head: burn.head, since: now - 86400,
    roles: [{ id: "internal-designer", label: "设计师", at_work: [ref("T0001-2", 1)], write: 4, write_high: 2, review: [] }, { id: "design-reviewer", label: "设计审查员", at_work: [], write: 0, write_high: 0, review: [ref("T0002-2", 3), ref("T0003-2", 0.5)] }],
    stations: [{ id: "review:design-reviewer", label: "设计审查员", hours: 40.4, now: 2 }, { id: "push", label: "推送", hours: 3, now: 0 }],
  };
  open("/load");
  expect(await screen.findByText("瓶颈是设计审查员的评审：最近 24 小时里，事项在那里一共等了 40 小时，现在还有 2 个在等。")).toBeTruthy();
  expect(document.body.textContent).toMatch(/现在 1 个任务有成员在做；2 个等评审人，其中 1 个等了 1 小时以上/);
  expect(rows(screen.getByRole("region", { name: "按角色" }))).toContainEqual(["设计师", "T0001-2 设计", "4", "2", "", ""]);
  expect(rows(screen.getByRole("region", { name: "按角色" }))).toContainEqual(["设计审查员", "", "", "", "2", "3 小时"]);
  expect(rows(screen.getByRole("region", { name: "等评审人" }))[0]).toEqual(["3 小时", "T0002-2 设计 标题 T0002-2", "设计审查员"]);
});

const step = (id: string, left: number, begin: number, level: number, more: Partial<Step> = {}): Step => ({ id, title: `标题 ${id}`, high: true, state: "todo", blocked: false, left, begin, end: begin + left, slack: 0, critical: true, level, without_estimate: false, waits: [], after: [], ...more });

test("a chain stands in one row, and what leaves it in the next", () => {
  const items = [step("T0001", 1, 0, 0), step("T0002", 5, 1, 1, { waits: ["T0001"] }), step("T0003", 1, 1, 1, { waits: ["T0001"] }), step("T0004", 1, 6, 2, { after: ["T0002"] }), step("T0005", 1, 0, 0)];
  const { row, rows } = rowsOf(items);
  expect(Object.fromEntries(row)).toEqual({ T0001: 0, T0002: 0, T0004: 0, T0003: 1, T0005: 2 });
  expect(rows).toBe(3);
});

test("the critical path says how long it takes at least, what decides it, and what waits for what", async () => {
  const items = [step("T0001", 0, 0, 0), step("T0002", 5, 0, 1, { waits: ["T0001"] }), step("T0004", 2, 5, 2, { after: ["T0002"] }), step("T0005", 1, 0, 0, { critical: false, slack: 6, without_estimate: true })];
  answers["/api/path"] = { head: burn.head, items, hours: 7, left: 8, circle: [] };
  open("/path");
  expect(await screen.findByText("高优先级的事项最快还要 7h，由 2 个事项决定；现在该盯着 T0001：标题 T0001（活已干完，等评审）。")).toBeTruthy();
  const net = screen.getByRole("group", { name: "先后关系图" });
  expect(within(net).getAllByRole("link")).toHaveLength(3);
  expect(net.querySelectorAll(".arrow.hot")).toHaveLength(2);
  expect(net.querySelectorAll(".arrow.soft")).toHaveLength(1);
  expect(rows(screen.getByRole("region", { name: "互不相干的" }))).toContainEqual(["T0005 标题 T0005", "没有估算", "0h", "1h", "6h", ""]);
  fireEvent.click(screen.getByRole("radio", { name: "表" }));
  expect(rows(screen.getByRole("region", { name: "先后关系" }))).toContainEqual(["T0004 标题 T0004", "2h", "5h", "7h", "0h", "T0002（排队）"]);
});

test("issues which wait for one another are named", async () => {
  answers["/api/path"] = { head: burn.head, items: [], hours: null, left: 0, circle: ["T0001", "T0002"] };
  open("/path");
  expect(await screen.findByText(/互相等待，算不出先后：T0001 → T0002/)).toBeTruthy();
});

test("the tree of the work: system, area, issue with its tasks and what was cut from it", async () => {
  const one = (id: string, more: Partial<WbsItem>): WbsItem => ({ id, title: `标题 ${id}`, group: null, parent: null, state: "todo", blocked: false, high: false, estimate: 2, left: 2, tasks: [{ id: `${id}-1`, kind: "调查", state: "todo" }], ...more });
  answers["/api/wbs"] = {
    head: burn.head, made: now - 86400,
    groups: [{ id: "D", title: "Execution", parent: null, listed: 0, finished: 0 }, { id: "D.3", title: "Files & record I/O", parent: "D", listed: 2, finished: 1 }, { id: "D.4", title: "Something new", parent: "D", listed: 1, finished: 1 }],
    items: [one("T0001", { group: "D.3" }), one("T0002", { parent: "T0001", left: null, estimate: null }), one("T0003", {})],
  };
  open("/wbs");
  expect(await screen.findByText("还有 3 个事项，剩 4h；最大的一块是「执行」，剩 2h。")).toBeTruthy();
  const tree = screen.getByRole("region", { name: "分解树" });
  const lines = () => [...tree.querySelectorAll(".wbs-line .name")].map((l) => l.textContent);
  expect(lines()).toEqual(["D 执行", "还没有归类"]);
  fireEvent.click(within(tree).getByRole("button", { name: "展开 执行" }));
  fireEvent.click(within(tree).getByRole("button", { name: "展开 文件读写" }));
  fireEvent.click(within(tree).getByRole("button", { name: "展开 T0001" }));
  expect(lines()).toEqual(["D 执行", "D.3 文件读写", "标题 T0001，拆出 1 个", "调查", "标题 T0002", "D.4 Something new", "还没有归类"]);
  fireEvent.change(screen.getByRole("textbox", { name: "在树里找" }), { target: { value: "t0003" } });
  expect(lines()).toContain("标题 T0003");
  expect(lines()).not.toContain("标题 T0001");
});
