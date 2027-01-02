import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import type { Card } from "../api/types";
import { rank } from "../board";
import { deliveriesOf } from "../home";
import { routeTree } from "../routes";
import { why } from "../ui";
import { backlog, board, delivery, head, workflow } from "./fixture";

let answers: Record<string, unknown>;
const asked = vi.fn();
beforeEach(() => {
  asked.mockClear();
  localStorage.clear();
  answers = { "/api/board": board, "/api/backlog": backlog, "/api/workflow": workflow, "/api/issues/B309": delivery, "/api/chat/unread": { head, total: 0, mentions: 0, channels: [] } };
  globalThis.fetch = (async (path: string, init?: RequestInit) => {
    asked(init?.method ?? "GET");
    const a = answers[path.split("?")[0]!];
    return { ok: !!a, status: a ? 200 : 404, json: async () => a ?? { message: "没有 T9999。" } } as Response;
  }) as typeof fetch;
});
afterEach(() => vi.restoreAllMocks());

function open(path: string) {
  const router = createRouter({ routeTree, history: createMemoryHistory({ initialEntries: [path] }) });
  render(
    <MantineProvider>
      <QueryClientProvider client={new QueryClient()}>
        <RouterProvider router={router as never} />
      </QueryClientProvider>
    </MantineProvider>,
  );
  return router;
}
const cells = async (issue: string) => within(await screen.findByRole("region", { name: issue })).getAllByRole("group").map((c) => c.textContent);

test("each task is a card in the column of its state, in the lane of its issue", async () => {
  open("/board");
  const [todo, doing, review, done] = await cells("T0001");
  expect(todo).toContain("实装");
  expect(doing).toMatch(/设计.*T0001-2.*退回 2 次.*设计师/);
  expect(review).toBe("");
  expect(done).toMatch(/调查.*调查员/);
  expect(screen.getByRole("heading", { name: "完成 4" })).toBeTruthy();
});

test("what is at work comes first, then what is blocked, and what is finished last", async () => {
  const [a, b, c] = board.cards as [Card, Card, Card];
  answers["/api/board"] = { ...board, cards: [c, b, a] };
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
  fireEvent.click(screen.getByRole("button", { name: "展开 完成，未推送" }));
  expect(screen.getAllByRole("region").map((r) => r.getAttribute("aria-label"))).toEqual(["T0001", "T0002", "T0003"]);
});

test("a blocked issue stays behind also while a task of it waits for its review", () => {
  const stuck = board.cards[1]!;
  const waits = { ...stuck.tasks[1]!, state: "review", category: "review" as const };
  expect(rank({ ...stuck, tasks: [waits] })).toBe(2);
  expect(rank({ ...stuck, flag: null, tasks: [{ ...waits, flag: null }] })).toBe(0);
});

test("首页 has the deliveries under way, and of the pushed ones the last with its time", () => {
  const of = (id: string, category: Card["category"], since: number | null, not_pushed = false): Card => ({ ...board.cards[0]!, id, issue: id, type: "delivery", category, not_pushed, tasks: [{ ...board.cards[0]!.tasks[0]!, since }] });
  const { open, last } = deliveriesOf([of("B306", "done", 60), of("B307", "done", 70), of("B308", "done", 80, true), of("B309", "doing", 90), of("B310", "todo", null), board.cards[0]!]);
  expect(open.map((c) => c.id)).toEqual(["B308", "B309", "B310"]);
  expect([last?.card.id, last?.at]).toEqual(["B307", 70]);
});

test("a flag without a reason says so", () => {
  expect(why({ since: null, reason: null, for: [], of_issue: true })).toBe("未写原因");
  expect(why({ since: null, reason: "code waits for T0001", for: [{ item: "T0001", comment: null, user: null, words: null }], of_issue: true })).toBe("code waits for T0001");
});

test("a long text of the history is cut to two lines and opens on a click", async () => {
  const high = vi.spyOn(HTMLElement.prototype, "scrollHeight", "get").mockReturnValue(200);
  open("/issue/B309");
  const text = await screen.findByText("<b>one point</b>");
  expect(text.className).toBe("two-lines");
  fireEvent.click(screen.getByRole("button", { name: "展开" }));
  expect(text.className).toBe("");
  high.mockRestore();
});

test("a blocked task is marked and its lane says for what it waits; a finished one is not", async () => {
  open("/board");
  const [todo, , , done] = await cells("T0002");
  expect(todo).toContain("受阻");
  expect(screen.getByRole("region", { name: "T0002" }).textContent).toContain("受阻 等 T0001");
  expect(done).not.toContain("受阻");
});

test("a lane whose tasks are all done is folded, and opens on a click", async () => {
  open("/board");
  fireEvent.click(await screen.findByRole("button", { name: "展开 完成，未推送" }));
  const lane = screen.getByRole("region", { name: "T0003" });
  expect(within(lane).queryAllByRole("group")).toHaveLength(0);
  fireEvent.click(within(lane).getByRole("button", { name: "展开 T0003" }));
  expect(within(lane).getAllByRole("group")).toHaveLength(4);
});

test("the filter stands in the address", async () => {
  open("/board?epic=java");
  await screen.findByRole("region", { name: "T0002" });
  expect(screen.queryByRole("region", { name: "T0001" })).toBeNull();
});

test("the backlog shows an empty sprint, unfolds an issue and filters by words", async () => {
  const router = open("/backlog");
  expect((await screen.findByRole("region", { name: "Sprint 2027-01-01" })).textContent).toContain("还没有事项");
  const list = screen.getByRole("region", { name: "待办" });
  fireEvent.click(within(list).getByRole("button", { name: "展开 T0001" }));
  expect(within(list).getByRole("link", { name: "T0001-2" })).toBeTruthy();
  expect(list.textContent).not.toContain("已做完");
  const pushed = screen.getByRole("region", { name: "完成，未推送" });
  expect(within(pushed).queryByRole("link", { name: "T0003" })).toBeNull();
  fireEvent.click(within(pushed).getByRole("button", { name: "展开 完成，未推送" }));
  expect(within(pushed).getByRole("link", { name: "T0003" })).toBeTruthy();
  fireEvent.change(screen.getByLabelText("过滤"), { target: { value: "索引" } });
  await waitFor(() => expect(within(screen.getByRole("region", { name: "待办" })).queryByText("文件名")).toBeNull());
  expect(router.state.location.search).toMatchObject({ q: "索引" });
});

test("a delivery is an issue: its tasks, and what it contains", async () => {
  open("/issue/B309");
  expect(await screen.findByRole("heading", { name: "交付 309" })).toBeTruthy();
  expect(screen.getByRole("heading", { name: "包含 1 个事项" })).toBeTruthy();
  expect(screen.getByRole("link", { name: "T0003" })).toBeTruthy();
});

test("texts bring no HTML, no script link and no picture into the page", async () => {
  open("/issue/B309");
  await screen.findByRole("heading", { name: "交付 309" });
  expect(document.querySelector("main script, main img, a[href^='javascript']")).toBeNull();
  expect(screen.getByText("<b>one point</b>")).toBeTruthy();
});

test("while the files rule every transition is shown and none can be done", async () => {
  answers["/api/issues/T0001"] = { ...delivery, id: "T0001" };
  open("/task/T0001-2");
  fireEvent.click(await screen.findByRole("button", { name: "状态：进行中" }));
  const item = await screen.findByRole("menuitem", { name: /提交评审 → 评审中/ });
  expect(item).toHaveProperty("disabled", true);
  expect(asked.mock.calls.every(([m]) => m === "GET")).toBe(true);
});

test("an unknown issue says so", async () => {
  open("/issue/T9999");
  expect((await screen.findByRole("alert")).textContent).toBe("没有 T9999。");
});

const MENU_LABELS = ["聊天", "待办清单", "Sprint 看板", "时间线", "工作流", "首页", "知识", "代码", "搜索", "成员", "燃尽图", "燃起图", "新增与完成", "累积流量图", "退回分析", "停留过久", "估算准不准", "负荷与瓶颈", "关键路径", "工作分解", "成本", "测试机"];
const PARENTS = ["工作", "知识", "团队", "报表"];
const frameNode = () => document.querySelector(".frame")!;
const menuNav = () => screen.getByRole("navigation", { name: "主菜单" });
const menuLink = (label: string) => within(menuNav()).getByRole("link", { name: label });
const menuParent = (label: string) => within(menuNav()).getByRole("button", { name: label });
const sideLabels = () => [...document.querySelectorAll<HTMLElement>(".frame > aside .label")].map((s) => s.textContent);

test("the menu folds: the toggle sets folded, keeps the labels in the DOM, stores it and asks nothing", async () => {
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
  const button = screen.getByRole("button", { name: "折叠侧边栏" });
  expect(button.getAttribute("title")).toBe("折叠侧边栏");
  expect(button.getAttribute("aria-expanded")).toBe("true");
  const n = asked.mock.calls.length;
  fireEvent.click(button);
  expect(frameNode().className).toBe("frame folded");
  expect(localStorage.getItem("pm.menu")).toBe("folded");
  expect(sideLabels()).toEqual(["Cobaltite", "聊天", "工作", ...MENU_LABELS.slice(1, 5), "知识", ...MENU_LABELS.slice(5, 9), "团队", MENU_LABELS[9], "报表", ...MENU_LABELS.slice(10)]);
  const folded = screen.getByRole("button", { name: "展开侧边栏" });
  expect(folded.getAttribute("title")).toBe("展开侧边栏");
  expect(folded.getAttribute("aria-expanded")).toBe("false");
  expect(folded).toBe(button);
  expect(asked.mock.calls.length).toBe(n);
});

test("the menu unfolds: open removes folded, stores open and clears the titles of links, group and brand", async () => {
  localStorage.setItem("pm.menu", "folded");
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
  expect(frameNode().className).toBe("frame folded");
  const n = asked.mock.calls.length;
  const button = screen.getByRole("button", { name: "展开侧边栏" });
  fireEvent.click(button);
  expect(frameNode().className).toBe("frame");
  expect(localStorage.getItem("pm.menu")).toBe("open");
  const openButton = screen.getByRole("button", { name: "折叠侧边栏" });
  expect(openButton.getAttribute("title")).toBe("折叠侧边栏");
  expect(openButton.getAttribute("aria-expanded")).toBe("true");
  expect(document.querySelectorAll("#main-menu a[title], #main-menu .menu-parent[title], .frame > aside .brand[title]")).toHaveLength(0);
  expect(asked.mock.calls.length).toBe(n);
});

test("the folded choice holds across views", async () => {
  const router = open("/board");
  await screen.findByRole("region", { name: "T0001" });
  fireEvent.click(screen.getByRole("button", { name: "折叠侧边栏" }));
  fireEvent.click(menuLink("待办清单"));
  await waitFor(() => expect(router.state.location.pathname).toBe("/backlog"));
  expect(frameNode().className).toBe("frame folded");
  expect(menuLink("待办清单").className).toContain("on");
  fireEvent.click(menuLink("Sprint 看板"));
  await waitFor(() => expect(router.state.location.pathname).toBe("/board"));
  expect(frameNode().className).toBe("frame folded");
  expect(menuLink("Sprint 看板").className).toContain("on");
  expect(localStorage.getItem("pm.menu")).toBe("folded");
});

test("a fresh mount starts from the stored value: folded or open", async () => {
  localStorage.setItem("pm.menu", "folded");
  open("/board");
  await screen.findByRole("link", { name: "Cobaltite" });
  expect(frameNode().className).toBe("frame folded");
  cleanup();
  localStorage.setItem("pm.menu", "open");
  open("/board");
  await screen.findByRole("link", { name: "Cobaltite" });
  expect(frameNode().className).toBe("frame");
});

test("without a key, with another value or with storage which throws the menu starts open; a failed write still flips it", async () => {
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
  expect(frameNode().className).toBe("frame");
  cleanup();

  localStorage.setItem("pm.menu", "x");
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
  expect(frameNode().className).toBe("frame");
  cleanup();
  localStorage.clear();

  const get = vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
    throw new Error("blocked");
  });
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
  expect(frameNode().className).toBe("frame");
  fireEvent.click(screen.getByRole("button", { name: "折叠侧边栏" }));
  expect(frameNode().className).toBe("frame folded");
  get.mockRestore();
  cleanup();
  localStorage.clear();

  const set = vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
    throw new Error("full");
  });
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
  fireEvent.click(screen.getByRole("button", { name: "折叠侧边栏" }));
  expect(frameNode().className).toBe("frame folded");
  expect(localStorage.getItem("pm.menu")).toBeNull();
  set.mockRestore();
});

test("the toggle is a button for the main menu; folded, every label stays as DOM text in its span and every icon is aria-hidden", async () => {
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
  const nav = menuNav();
  expect(nav.id).toBe("main-menu");
  const button = screen.getByRole("button", { name: "折叠侧边栏" });
  expect(button.getAttribute("aria-controls")).toBe("main-menu");
  expect(document.getElementById(button.getAttribute("aria-controls")!)).toBe(nav);
  expect(button.getAttribute("aria-expanded")).toBe("true");
  fireEvent.click(button);
  expect(button.getAttribute("aria-expanded")).toBe("false");
  const links = within(nav).getAllByRole("link");
  expect(links.map((a) => a.textContent)).toEqual(MENU_LABELS);
  for (const [i, a] of links.entries()) expect(a.querySelector(".label")?.textContent).toBe(MENU_LABELS[i]);
  expect(within(nav).queryByRole("link", { name: "报表" })).toBeNull();
  expect(nav.querySelector(".group")).toBeNull();
  const report = menuParent("报表");
  expect(report.tagName).toBe("BUTTON");
  expect(report.getAttribute("type")).toBe("button");
  expect(report.className).toContain("menu-parent");
  expect(report.querySelector(".label")?.textContent).toBe("报表");
  expect(report.querySelector("svg.caret")?.getAttribute("aria-hidden")).toBe("true");
  expect(report.querySelector("a")).toBeNull();
  for (const svg of document.querySelectorAll(".frame > aside svg.icon")) expect(svg.getAttribute("aria-hidden")).toBe("true");
  for (const caret of document.querySelectorAll("#main-menu svg.caret")) expect(caret.getAttribute("aria-hidden")).toBe("true");
  fireEvent.click(button);
  expect(button.getAttribute("aria-expanded")).toBe("true");
});

test("folded every link and parent carries its label as title; open none does", async () => {
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
  for (const label of MENU_LABELS) expect(menuLink(label).getAttribute("title")).toBeNull();
  for (const label of PARENTS) expect(menuParent(label).getAttribute("title")).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "折叠侧边栏" }));
  for (const label of MENU_LABELS) expect(menuLink(label).getAttribute("title")).toBe(label);
  for (const label of PARENTS) expect(menuParent(label).getAttribute("title")).toBe(label);
  fireEvent.click(screen.getByRole("button", { name: "展开侧边栏" }));
  for (const label of MENU_LABELS) expect(menuLink(label).getAttribute("title")).toBeNull();
  for (const label of PARENTS) expect(menuParent(label).getAttribute("title")).toBeNull();
  expect(document.querySelector(".frame > aside .brand")?.getAttribute("title")).toBeNull();
});

test("folding and unfolding asks the server nothing", async () => {
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
  await waitFor(() => expect(asked.mock.calls.length).toBeGreaterThan(0));
  await new Promise((r) => setTimeout(r, 20));
  const n = asked.mock.calls.length;
  const toggle = document.querySelector<HTMLButtonElement>(".menu-toggle")!;
  fireEvent.click(toggle);
  fireEvent.click(toggle);
  expect(asked.mock.calls.length).toBe(n);
});

test("the 报表 parent is a button, its label in a span in the DOM, its title only folded", async () => {
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
  const parent = menuParent("报表");
  expect(parent.tagName).toBe("BUTTON");
  expect(parent.className).toContain("menu-parent");
  expect(parent.getAttribute("type")).toBe("button");
  expect(parent.querySelector(".label")?.textContent).toBe("报表");
  expect(parent.querySelector("svg.caret")?.getAttribute("aria-hidden")).toBe("true");
  expect(parent.getAttribute("title")).toBeNull();
  expect(parent.getAttribute("tabindex")).toBeNull();
  expect(parent.querySelector("svg.icon")?.getAttribute("aria-hidden")).toBe("true");
  expect(within(menuNav()).queryByRole("link", { name: "报表" })).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "折叠侧边栏" }));
  expect(parent.getAttribute("title")).toBe("报表");
  expect(parent.querySelector(".label")?.textContent).toBe("报表");
  expect(parent.querySelector("svg.icon")?.getAttribute("aria-hidden")).toBe("true");
});

test("the brand is a link home with the mark out of its name and its title only folded; the toggle is in the side head with it", async () => {
  const router = open("/board");
  await screen.findByRole("region", { name: "T0001" });
  const brand = screen.getByRole("link", { name: "Cobaltite" });
  expect(brand.getAttribute("href")).toBe("/home");
  expect(brand.getAttribute("title")).toBeNull();
  expect(brand.querySelector("i")?.getAttribute("aria-hidden")).toBe("true");
  expect(brand.querySelector(".label")?.textContent).toBe("Cobaltite");
  const head = document.querySelector(".frame > aside .side-head")!;
  expect(head.contains(brand)).toBe(true);
  expect(head.contains(screen.getByRole("button", { name: "折叠侧边栏" }))).toBe(true);
  fireEvent.click(brand);
  await waitFor(() => expect(router.state.location.pathname).toBe("/home"));
  expect(await screen.findByRole("heading", { name: "首页" })).toBeTruthy();
  fireEvent.click(menuLink("Sprint 看板"));
  await screen.findByRole("region", { name: "T0001" });
  fireEvent.click(screen.getByRole("button", { name: "折叠侧边栏" }));
  expect(screen.getByRole("link", { name: "Cobaltite" }).getAttribute("title")).toBe("Cobaltite");
  expect(brand.querySelector(".label")?.textContent).toBe("Cobaltite");
  fireEvent.click(brand);
  await waitFor(() => expect(router.state.location.pathname).toBe("/home"));
  expect(await screen.findByRole("heading", { name: "首页" })).toBeTruthy();
});
