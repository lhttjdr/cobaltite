import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, expect, test } from "vitest";
import type { Found, Hit } from "../api/find";
import { routeTree } from "../routes";
import { Marked } from "../search";
import { workflow } from "./fixture";

const hit = (id: string, title: string, more: Partial<Hit> = {}): Hit => ({ id, title, state: null, category: null, place: [], heading: null, text: "", ...more });
const found: Found = {
  q: "lock", words: ["lock"],
  groups: [
    { kind: "issue", count: 12, hits: [hit("T0002", "Lock of files", { state: "doing", category: "doing", text: "a block, <b>locked</b>" })] },
    { kind: "task", count: 0, hits: [] },
    { kind: "page", count: 2, hits: [hit("docs/zh/a.md", "甲", { place: ["手册"], heading: "`LOCK` mode" }), hit("design/cases/f.tsv", "f.tsv", { place: ["设计"], heading: "FILES-001" })] },
  ],
};
let asked: string[];
beforeEach(() => {
  asked = [];
  globalThis.fetch = (async (path: string) => {
    asked.push(path);
    const a = path.startsWith("/api/find") ? found : path === "/api/workflow" ? workflow : null;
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
  return router;
}
const type = async (words: string) => {
  const field = await screen.findByRole("textbox", { name: "搜索" });
  fireEvent.change(field, { target: { value: words } });
  fireEvent.submit(field.closest("form")!);
};

test("/ leads into the field, but not out of another one", async () => {
  open("/search");
  const field = await screen.findByRole("textbox", { name: "搜索" });
  expect(fireEvent.keyDown(document.body, { key: "/" })).toBe(false);
  expect(document.activeElement).toBe(field);
  expect(fireEvent.keyDown(field, { key: "/" })).toBe(true);
  fireEvent.keyDown(field, { key: "Escape" });
  expect(document.activeElement).not.toBe(field);
});

test("Enter: a number leads to its issue or task, words to the results, nothing to nothing", async () => {
  const router = open("/pages");
  for (const [words, address] of [
    [" ", "/pages"],
    ["t0002", "/issue/T0002"],
    ["T0002-3", "/task/T0002-3"],
    ["B309", "/issue/B309"],
    ["编译 & 缓存", "/search?q=%E7%BC%96%E8%AF%91+%26+%E7%BC%93%E5%AD%98"],
  ] as const) {
    await type(words);
    await waitFor(() => expect(router.state.location.href).toBe(address));
  }
  await waitFor(() => expect(asked.some((a) => new URLSearchParams(a.split("?")[1]).get("q") === "编译 & 缓存")).toBe(true));
  expect((screen.getByRole("textbox", { name: "搜索" }) as HTMLInputElement).value).toBe("编译 & 缓存");
});

test("the results stand in groups, each leads to its place", async () => {
  open("/search?q=lock");
  const issues = await screen.findByRole("region", { name: "事项" });
  expect(within(issues).getByRole("link", { name: "T0002 Lock of files" }).getAttribute("href")).toBe("/issue/T0002");
  expect([...issues.querySelectorAll("mark")].map((m) => m.textContent)).toEqual(["Lock", "lock"]);
  expect(issues.querySelector("p b")).toBeNull();
  expect(within(issues).getByRole("link", { name: "全部 12 个事项" }).getAttribute("href")).toBe("/search?q=lock&kind=issue");
  expect(screen.getByRole("region", { name: "任务" }).textContent).toContain("没有");
  const pages = screen.getByRole("region", { name: "页面" });
  expect(within(pages).getAllByRole("link").map((a) => a.getAttribute("href"))).toEqual(["/pages/docs/zh/a.md#lock-mode", "/pages/design/cases/f.tsv#FILES-001"]);
});

test("signs in a question are signs", () => {
  render(<Marked text="a.b (c) axb" words={["a.b", "(c)"]} />);
  expect([...document.querySelectorAll("mark")].map((m) => m.textContent)).toEqual(["a.b", "(c)"]);
});
