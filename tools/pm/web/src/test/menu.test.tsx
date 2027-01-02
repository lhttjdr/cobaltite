import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { routeTree } from "../routes";
import { backlog, board, workflow } from "./fixture";

let answers: Record<string, unknown>;
const asked = vi.fn();
beforeEach(() => {
  asked.mockClear();
  localStorage.clear();
  answers = { "/api/board": board, "/api/backlog": backlog, "/api/workflow": workflow };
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

const PARENTS = ["工作", "知识", "团队", "报表"];
const LINKS = [
  "聊天",
  "待办清单", "Sprint 看板", "时间线", "工作流",
  "首页", "知识", "代码", "搜索",
  "成员",
  "燃尽图", "燃起图", "新增与完成", "累积流量图", "退回分析", "停留过久", "估算准不准", "负荷与瓶颈", "关键路径", "工作分解", "成本", "测试机",
];
const REPORTS = LINKS.slice(10);
const frameNode = () => document.querySelector(".frame")!;
const menuNav = () => screen.getByRole("navigation", { name: "主菜单" });
const parent = (label: string) => within(menuNav()).getByRole("button", { name: label });
const link = (label: string) => within(menuNav()).getByRole("link", { name: label });
const openBoard = async () => {
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
};

test("the menu groups: four parents, their children, all open with no stored value", async () => {
  await openBoard();
  const nav = menuNav();
  expect(nav.id).toBe("main-menu");
  expect(nav.getAttribute("aria-label")).toBe("主菜单");
  const buttons = within(nav).getAllByRole("button");
  expect(buttons.map((b) => b.querySelector(".label")?.textContent)).toEqual(PARENTS);
  expect(buttons.map((b) => b.getAttribute("aria-controls"))).toEqual([
    "menu-group-work", "menu-group-knowledge", "menu-group-team", "menu-group-reports",
  ]);
  for (const b of buttons) {
    expect(b.tagName).toBe("BUTTON");
    expect(b.getAttribute("type")).toBe("button");
    expect(b.className).toContain("menu-parent");
    expect(b.getAttribute("aria-expanded")).toBe("true");
    const container = document.getElementById(b.getAttribute("aria-controls")!);
    expect(container).not.toBeNull();
    expect(container?.className).toBe("menu-children");
    expect(container?.hasAttribute("hidden")).toBe(false);
  }
  const links = within(nav).getAllByRole("link");
  expect(links.map((a) => a.querySelector(".label")?.textContent)).toEqual(LINKS);
  for (const a of links) if (a.querySelector(".label")?.textContent !== "聊天") expect(a.className.split(" ")).toContain("under");
  for (const svg of nav.querySelectorAll("svg")) expect(svg.getAttribute("aria-hidden")).toBe("true");
  expect(within(document.getElementById("menu-group-work")!).getByRole("link", { name: "待办清单" })).toBeTruthy();
  expect(within(document.getElementById("menu-group-knowledge")!).getByRole("link", { name: "首页" })).toBeTruthy();
  expect(within(nav).queryByRole("link", { name: "报表" })).toBeNull();
  expect(localStorage.getItem("pm.menu.groups")).toBeNull();
  expect(document.querySelectorAll(".frame > aside .label")).toHaveLength(27);
});

test("a parent folds and unfolds: aria-expanded, hidden children, caret, focus", async () => {
  await openBoard();
  const nav = menuNav();
  const work = parent("工作");
  const container = document.getElementById("menu-group-work")!;
  expect(work.getAttribute("aria-expanded")).toBe("true");
  expect(container.hasAttribute("hidden")).toBe(false);
  const caret = () => work.querySelector("svg.caret path")!;
  expect(caret().getAttribute("d")).toBe("M6 9l6 6 6-6");
  work.focus();
  expect(document.activeElement).toBe(work);
  const n = asked.mock.calls.length;
  fireEvent.click(work);
  expect(parent("工作")).toBe(work);
  expect(document.activeElement).toBe(work);
  expect(work.getAttribute("aria-expanded")).toBe("false");
  expect(caret().getAttribute("d")).toBe("M9 6l6 6-6 6");
  expect(container.hasAttribute("hidden")).toBe(true);
  expect(within(nav).queryByRole("link", { name: "待办清单" })).toBeNull();
  expect([...container.querySelectorAll("a")].map((a) => a.querySelector(".label")?.textContent)).toEqual(LINKS.slice(1, 5));
  for (const label of ["知识", "团队", "报表"]) expect(parent(label).getAttribute("aria-expanded")).toBe("true");
  expect(localStorage.getItem("pm.menu.groups")).toBe('["work"]');
  expect(asked.mock.calls.length).toBe(n);

  fireEvent.click(work);
  expect(work.getAttribute("aria-expanded")).toBe("true");
  expect(container.hasAttribute("hidden")).toBe(false);
  expect(caret().getAttribute("d")).toBe("M6 9l6 6 6-6");
  for (const label of LINKS.slice(1, 5)) expect(link(label)).toBeTruthy();
  expect(localStorage.getItem("pm.menu.groups")).toBe("[]");
  expect(document.activeElement).toBe(work);
});

const ACTIVE: [string, string | null, string | null][] = [
  ["/board", "工作", "Sprint 看板"],
  ["/backlog", "工作", "待办清单"],
  ["/time", "工作", "时间线"],
  ["/workflow", "工作", "工作流"],
  ["/home", "知识", "首页"],
  ["/pages", "知识", "知识"],
  ["/pages/a/b", "知识", "知识"],
  ["/search", "知识", "搜索"],
  ["/people", "团队", "成员"],
  ["/people/liang-si", "团队", "成员"],
  ["/role/runtime-engineer", "团队", null],
  ["/issue/T0001", "工作", null],
  ["/task/T0001-1", "工作", null],
  ["/burn", "报表", "燃尽图"],
  ["/burnup", "报表", "燃起图"],
  ["/daily", "报表", "新增与完成"],
  ["/flow", "报表", "累积流量图"],
  ["/returns", "报表", "退回分析"],
  ["/ages", "报表", "停留过久"],
  ["/estimates", "报表", "估算准不准"],
  ["/load", "报表", "负荷与瓶颈"],
  ["/path", "报表", "关键路径"],
  ["/wbs", "报表", "工作分解"],
  ["/cost", "报表", "成本"],
  ["/pool", "报表", "测试机"],
  ["/code", "知识", "代码"],
  ["/chat", null, "聊天"],
  ["/file", null, null],
  ["/commit/abc12", null, null],
  ["/nowhere", null, null],
];

test("the parent of the active route is marked and its child carries aria-current", async () => {
  for (const [path, activeParent, activeLink] of ACTIVE) {
    cleanup();
    open(path);
    const nav = await screen.findByRole("navigation", { name: "主菜单" });
    const onParents = within(nav).getAllByRole("button").filter((b) => b.className.split(" ").includes("on"));
    expect(onParents.map((b) => b.querySelector(".label")?.textContent)).toEqual(activeParent ? [activeParent] : []);
    const links = within(nav).getAllByRole("link");
    const onLinks = links.filter((a) => a.className.split(" ").includes("on"));
    expect(onLinks.map((a) => a.querySelector(".label")?.textContent)).toEqual(activeLink ? [activeLink] : []);
    for (const a of onLinks) expect(a.getAttribute("aria-current")).toBe("page");
    for (const a of links) if (!onLinks.includes(a)) expect(a.getAttribute("aria-current")).toBeNull();
    for (const b of within(nav).getAllByRole("button")) {
      expect(b.getAttribute("type")).toBe("button");
      const label = b.querySelector(".label")?.textContent ?? "";
      expect(b.textContent).toBe(label);
      expect(document.getElementById(b.getAttribute("aria-controls")!)).toBeTruthy();
    }
  }
});

test("parents fold independently and closed ids are stored in menu order", async () => {
  await openBoard();
  fireEvent.click(parent("知识"));
  expect(parent("知识").getAttribute("aria-expanded")).toBe("false");
  for (const label of ["工作", "团队", "报表"]) expect(parent(label).getAttribute("aria-expanded")).toBe("true");
  expect(localStorage.getItem("pm.menu.groups")).toBe('["knowledge"]');

  fireEvent.click(parent("报表"));
  expect(localStorage.getItem("pm.menu.groups")).toBe('["knowledge","reports"]');

  fireEvent.click(parent("知识"));
  expect(parent("知识").getAttribute("aria-expanded")).toBe("true");
  expect(parent("报表").getAttribute("aria-expanded")).toBe("false");
  expect(localStorage.getItem("pm.menu.groups")).toBe('["reports"]');
  expect(link("首页")).toBeTruthy();
  expect(within(menuNav()).queryByRole("link", { name: "燃尽图" })).toBeNull();

  cleanup();
  localStorage.setItem("pm.menu.groups", '["nope"]');
  await openBoard();
  for (const label of PARENTS) expect(parent(label).getAttribute("aria-expanded")).toBe("true");
});

test("the group fold holds across views, reload and a new mount, apart from pm.menu", async () => {
  const router = open("/board");
  await screen.findByRole("region", { name: "T0001" });
  fireEvent.click(parent("工作"));
  expect(parent("工作").getAttribute("aria-expanded")).toBe("false");
  expect(localStorage.getItem("pm.menu.groups")).toBe('["work"]');

  fireEvent.click(link("知识"));
  await waitFor(() => expect(router.state.location.pathname).toBe("/pages"));
  expect(parent("工作").getAttribute("aria-expanded")).toBe("false");
  expect(localStorage.getItem("pm.menu.groups")).toBe('["work"]');

  fireEvent.click(link("首页"));
  await waitFor(() => expect(router.state.location.pathname).toBe("/home"));
  expect(parent("工作").getAttribute("aria-expanded")).toBe("false");
  expect(localStorage.getItem("pm.menu.groups")).toBe('["work"]');

  cleanup();
  localStorage.setItem("pm.menu.groups", '["work"]');
  open("/board");
  await screen.findByRole("navigation", { name: "主菜单" });
  expect(parent("工作").getAttribute("aria-expanded")).toBe("false");
  expect(parent("知识").getAttribute("aria-expanded")).toBe("true");

  cleanup();
  localStorage.setItem("pm.menu", "folded");
  localStorage.setItem("pm.menu.groups", '["knowledge"]');
  open("/board");
  await screen.findByRole("navigation", { name: "主菜单" });
  expect(frameNode().className).toBe("frame folded");
  expect(parent("知识").getAttribute("aria-expanded")).toBe("false");
  expect(parent("工作").getAttribute("aria-expanded")).toBe("true");

  cleanup();
  localStorage.setItem("pm.menu", "open");
  localStorage.setItem("pm.menu.groups", '["knowledge"]');
  open("/board");
  await screen.findByRole("navigation", { name: "主菜单" });
  expect(frameNode().className).toBe("frame");
  expect(parent("知识").getAttribute("aria-expanded")).toBe("false");
});

test("bad or unavailable storage opens every parent; a failed write still flips in the tab", async () => {
  for (const value of [null, "x", "{", '{"work":false}', '["nope"]']) {
    localStorage.clear();
    if (value !== null) localStorage.setItem("pm.menu.groups", value);
    open("/board");
    await screen.findByRole("navigation", { name: "主菜单" });
    for (const label of PARENTS) expect(parent(label).getAttribute("aria-expanded")).toBe("true");
    cleanup();
  }
  localStorage.clear();

  const get = vi.spyOn(Storage.prototype, "getItem").mockImplementation(() => {
    throw new Error("blocked");
  });
  open("/board");
  await screen.findByRole("navigation", { name: "主菜单" });
  for (const label of PARENTS) expect(parent(label).getAttribute("aria-expanded")).toBe("true");
  fireEvent.click(parent("工作"));
  expect(parent("工作").getAttribute("aria-expanded")).toBe("false");
  get.mockRestore();
  cleanup();
  localStorage.clear();

  const set = vi.spyOn(Storage.prototype, "setItem").mockImplementation(() => {
    throw new Error("full");
  });
  open("/board");
  await screen.findByRole("navigation", { name: "主菜单" });
  fireEvent.click(parent("工作"));
  expect(parent("工作").getAttribute("aria-expanded")).toBe("false");
  expect(within(menuNav()).queryByRole("link", { name: "待办清单" })).toBeNull();
  expect(localStorage.getItem("pm.menu.groups")).toBeNull();
  set.mockRestore();
});

test("a closed parent with an active child stays closed and marked", async () => {
  localStorage.setItem("pm.menu.groups", '["work"]');
  await openBoard();
  const work = parent("工作");
  expect(work.className).toContain("on");
  expect(work.getAttribute("aria-expanded")).toBe("false");
  expect(within(menuNav()).queryByRole("link", { name: "Sprint 看板" })).toBeNull();
  expect(localStorage.getItem("pm.menu.groups")).toBe('["work"]');
  for (const label of ["知识", "团队", "报表"]) expect(parent(label).className).not.toContain("on");

  cleanup();
  localStorage.clear();
  const router = open("/home");
  await screen.findByRole("navigation", { name: "主菜单" });
  expect(parent("知识").className).toContain("on");
  fireEvent.click(parent("工作"));
  expect(parent("工作").getAttribute("aria-expanded")).toBe("false");
  await router.navigate({ to: "/board" });
  await waitFor(() => expect(router.state.location.pathname).toBe("/board"));
  expect(parent("工作").className).toContain("on");
  expect(parent("工作").getAttribute("aria-expanded")).toBe("false");
  expect(within(menuNav()).queryByRole("link", { name: "Sprint 看板" })).toBeNull();
  expect(localStorage.getItem("pm.menu.groups")).toBe('["work"]');
  expect(parent("知识").className).not.toContain("on");
});

test("folded sidebar: parents and links keep their names and titles; icons and carets stay", async () => {
  await openBoard();
  fireEvent.click(screen.getByRole("button", { name: "折叠侧边栏" }));
  expect(frameNode().className).toBe("frame folded");
  const nav = menuNav();
  for (const label of PARENTS) {
    const b = parent(label);
    expect(b.getAttribute("title")).toBe(label);
    expect(b.getAttribute("aria-expanded")).toBe("true");
    expect(b.querySelector(".label")?.textContent).toBe(label);
  }
  expect(within(nav).getAllByRole("link")).toHaveLength(22);
  for (const label of LINKS) expect(link(label).getAttribute("title")).toBe(label);
  for (const div of document.querySelectorAll<HTMLElement>(".frame > aside .label")) expect(div.textContent).toBeTruthy();
  expect(document.querySelectorAll(".frame > aside .label")).toHaveLength(27);
  expect(nav.querySelectorAll("svg.icon")).toHaveLength(26);
  expect(document.querySelectorAll(".frame > aside svg.icon")).toHaveLength(27);
  expect(nav.querySelectorAll("svg.caret")).toHaveLength(4);

  const n = asked.mock.calls.length;
  fireEvent.click(parent("工作"));
  expect(parent("工作").getAttribute("aria-expanded")).toBe("false");
  expect(within(nav).queryByRole("link", { name: "待办清单" })).toBeNull();
  expect(nav.querySelectorAll("a")).toHaveLength(22);
  for (const a of nav.querySelectorAll("a")) expect(a.getAttribute("title")).toBe(a.querySelector(".label")?.textContent);
  expect(localStorage.getItem("pm.menu.groups")).toBe('["work"]');
  expect(asked.mock.calls.length).toBe(n);

  fireEvent.click(screen.getByRole("button", { name: "展开侧边栏" }));
  expect(frameNode().className).toBe("frame");
  expect(parent("工作").getAttribute("aria-expanded")).toBe("false");
  expect(parent("知识").getAttribute("aria-expanded")).toBe("true");
});

test("the 报表 parent folds its twelve report links", async () => {
  await openBoard();
  const nav = menuNav();
  const report = parent("报表");
  expect(report.tagName).toBe("BUTTON");
  expect(report.getAttribute("type")).toBe("button");
  expect(report.className.split(" ")).toContain("menu-parent");
  expect(report.className.split(" ")).not.toContain("on");
  expect(report.getAttribute("aria-expanded")).toBe("true");
  expect(report.getAttribute("aria-controls")).toBe("menu-group-reports");
  const container = document.getElementById("menu-group-reports")!;
  expect([...container.querySelectorAll("a")].map((a) => a.querySelector(".label")?.textContent)).toEqual(REPORTS);
  for (const label of REPORTS) expect(link(label)).toBeTruthy();
  expect(report.querySelector(".label")?.textContent).toBe("报表");
  const caret = report.querySelector("svg.caret")!;
  expect(caret.getAttribute("aria-hidden")).toBe("true");
  expect(caret.querySelector("path")!.getAttribute("d")).toBe("M6 9l6 6 6-6");
  expect(report.getAttribute("title")).toBeNull();
  for (const svg of report.querySelectorAll("svg")) expect(svg.getAttribute("aria-hidden")).toBe("true");

  fireEvent.click(report);
  expect(report.getAttribute("aria-expanded")).toBe("false");
  expect(container.hasAttribute("hidden")).toBe(true);
  expect(within(nav).queryByRole("link", { name: "燃尽图" })).toBeNull();
  expect(caret.querySelector("path")!.getAttribute("d")).toBe("M9 6l6 6-6 6");

  fireEvent.click(report);
  expect(report.getAttribute("aria-expanded")).toBe("true");
  expect(container.hasAttribute("hidden")).toBe(false);
  for (const label of REPORTS) expect(link(label)).toBeTruthy();

  fireEvent.click(screen.getByRole("button", { name: "折叠侧边栏" }));
  expect(report.getAttribute("title")).toBe("报表");
});

test("folding and unfolding a parent asks the server nothing", async () => {
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
  await waitFor(() => expect(asked.mock.calls.length).toBeGreaterThan(0));
  await new Promise((r) => setTimeout(r, 20));
  const n = asked.mock.calls.length;
  fireEvent.click(parent("工作"));
  fireEvent.click(parent("工作"));
  fireEvent.click(parent("报表"));
  fireEvent.click(parent("报表"));
  expect(asked.mock.calls.length).toBe(n);
  expect(localStorage.getItem("pm.menu.groups")).toBe("[]");
  expect(localStorage.getItem("pm.menu")).toBeNull();
});
