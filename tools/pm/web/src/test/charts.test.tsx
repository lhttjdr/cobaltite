import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { fireEvent, render, screen, within } from "@testing-library/react";
import { beforeEach, expect, test } from "vitest";
import type { Burn, BurnPoint, Sums } from "../api/charts";
import { ticksOf } from "../chart";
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
  expect(whole.querySelectorAll(".chart .line-of")).toHaveLength(2);
  expect(whole.querySelectorAll(".chart path.guide")).toHaveLength(1);
  expect(rows(whole)).toContainEqual(["01-01", "15", "15", "11", "1"]);
  fireEvent.keyDown(whole.querySelector(".chart")!, { key: "ArrowLeft" });
  expect(within(whole).getByRole("status").textContent).toMatch(/01-01 12:00.*15 剩余.*35 新增/);
  fireEvent.click(within(screen.getByRole("radiogroup", { name: "单位" })).getByRole("radio", { name: "工时" }));
  expect(await screen.findByText(/待办在增加：最近 24 小时新增 10h，完成 6.5h，还剩 33.5h/)).toBeTruthy();
  expect(screen.getByText(/有 2 个事项没有估算/)).toBeTruthy();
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
