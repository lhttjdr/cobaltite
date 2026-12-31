import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, expect, test, vi } from "vitest";
import type { Card } from "../api/types";
import { rank } from "../board";
import { deliveriesOf } from "../home";
import { routeTree } from "../routes";
import { why } from "../ui";
import { backlog, board, delivery, workflow } from "./fixture";

let answers: Record<string, unknown>;
const asked = vi.fn();
beforeEach(() => {
  asked.mockClear();
  answers = { "/api/board": board, "/api/backlog": backlog, "/api/workflow": workflow, "/api/issues/B309": delivery };
  globalThis.fetch = (async (path: string, init?: RequestInit) => {
    asked(init?.method ?? "GET");
    const a = answers[path.split("?")[0]!];
    return { ok: !!a, status: a ? 200 : 404, json: async () => a ?? { message: "没有 T9999。" } } as Response;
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
