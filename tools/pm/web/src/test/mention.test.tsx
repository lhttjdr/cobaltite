import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRootRoute, createRouter, RouterProvider } from "@tanstack/react-router";
import { fireEvent, render, screen } from "@testing-library/react";
import { beforeEach, expect, test } from "vitest";
import type { User } from "../api/client";
import { teamOf } from "../api/people";
import type { Issue } from "../api/types";
import { Comments } from "../comments";
import { asked, choicesOf, matching, workedAt, written } from "../mention";
import { delivery, workflow } from "./fixture";

const agent = (id: string, name: string, role: string, more: Partial<User> = {}): User => ({ id, name, role, kind: "agent", free: true, active: 1, state: "free", ...more });
const USERS: User[] = [
  { id: "human", name: "用户", role: null, kind: "human", free: false, active: 1 },
  { id: "pool", name: "测试机池", role: null, kind: "system", free: false, active: 1 },
  agent("liang-si", "梁思", "internal-designer"),
  agent("shi-lei", "石磊", "design-reviewer"),
  agent("lin-zhou", "林舟", "runtime-engineer", { state: "working", task: "T1268-3" }),
  agent("ye-qing", "叶青", "java-engineer", { state: "waiting", task: "T1318-3" }),
  agent("shen-yan", "沈砚", "pm"),
  agent("old", "旧人", "java-engineer", { active: 0 }),
];
const LABEL: Record<string, string> = { "internal-designer": "内部设计师", "design-reviewer": "设计审查员", "runtime-engineer": "运行时工程师", "java-engineer": "Java 工程师", pm: "项目经理" };
const roleOf = (id: string) => LABEL[id] ?? id;
const nobody = { users: new Set<string>(), roles: new Map() };
const names = (l: { name: string }[]) => l.map((c) => c.name);

test("the project manager comes first, the user last, then the roles; systems and former members are not named", () => {
  const all = choicesOf(USERS, nobody, roleOf);
  expect(names(all)).toEqual(["沈砚", "梁思", "石磊", "林舟", "叶青", "用户", "项目经理", "内部设计师", "设计审查员", "运行时工程师", "Java 工程师"]);
  expect(all.map((c) => c.about).slice(3, 5)).toEqual(["在做 T1268-3", "T1318-3 等评审"]);
  expect([all[0]!.sign, all[5]!.sign]).toEqual(["项目经理", "您"]);
});

test("who worked at the issue stands before the others; where only a role is known, its members come next and the role tells it", () => {
  const worked = { users: new Set(["ye-qing"]), roles: new Map([["java-engineer", { label: "Java 工程师", kinds: new Set(["实装"]) }], ["design-reviewer", { label: "设计审查员", kinds: new Set(["设计"]) }]]) };
  const all = choicesOf(USERS, worked, roleOf);
  expect(names(all.filter((c) => c.group === "做过这个事项"))).toEqual(["叶青"]);
  expect(names(all).slice(0, 5)).toEqual(["叶青", "沈砚", "石磊", "梁思", "林舟"]);
  expect(all.filter((c) => c.id === "design-reviewer").map((c) => [c.group, c.about])).toEqual([["角色", "做过设计"]]);
  expect([...workedAt(delivery).roles.keys()].length).toBeGreaterThan(0);
});

test("found by name, pinyin, initials and role", () => {
  const find = (q: string) => names(matching(choicesOf(USERS, nobody, roleOf), q));
  for (const q of ["林", "lin-zhou", "linzhou", "zhou", "lz", "LZ"]) expect(find(q), q).toContain("林舟");
  expect(find("运行时")).toEqual(["林舟", "运行时工程师"]);
  expect(find("java")).toEqual(["叶青", "Java 工程师"]);
  expect(find("java 工")).toEqual(["Java 工程师"]);
  expect([find("林舟 "), find("nobody")]).toEqual([[], []]);
});

test("where an @ asks, and what the server gets", () => {
  expect([asked("请 @lin", 6), asked("请@", 2), asked("a@b", 3), asked("@林舟，看", 5), asked("无", 1)]).toEqual([{ from: 2, query: "lin" }, { from: 1, query: "" }, null, null, null]);
  expect(written("@林舟 和 @Java 工程师：a@林舟", choicesOf(USERS, nobody, roleOf))).toBe("@lin-zhou 和 @java-engineer：a@林舟");
});

test("the names come from the list of the members: also who left, and the user himself", () => {
  const member = { good_at: [], version: 1, kind: null, since: null, sign: null, in_file: true, task: null };
  const people = [{ ...member, id: "lin-zhou", name: "林舟", role: { id: "runtime-engineer", label: "运行时工程师" }, active: true, state: "free" as const }, { ...member, id: "old", name: "旧人", role: { id: "pm", label: "项目经理" }, active: false, state: "retired" as const }];
  expect(teamOf({ people }).map((u) => [u.id, u.role, u.active, u.kind])).toEqual([["lin-zhou", "runtime-engineer", 1, "agent"], ["old", "pm", 0, "agent"], ["human", null, 1, "human"]]);
});

let sent: { text: string }[];
beforeEach(() => {
  sent = [];
  Element.prototype.scrollIntoView = () => {};
  globalThis.fetch = (async (path: string, how?: RequestInit) => {
    if (how?.method === "POST") sent.push(JSON.parse(String(how.body)));
    const roles = Object.entries(LABEL).map(([id, label]) => ({ id, label }));
    const a = path.startsWith("/api/people") ? { people: USERS.filter((u) => u.role).map((u) => ({ ...u, role: { id: u.role, label: LABEL[u.role!] }, active: u.active === 1, task: u.task ?? null })) } : path.startsWith("/api/workflow") ? { ...workflow, roles } : path.startsWith("/api/resolve") ? { words: {} } : { id: "x", change: 1 };
    return { ok: true, status: 200, json: async () => a } as Response;
  }) as typeof fetch;
});

const show = (text = "") => {
  const issue: Issue = { ...delivery, head: { ...delivery.head, mode: "service" } };
  const list = text ? [{ number: 1, at: 1798728800, by: null, of_user: true, item: "B309", text } as Issue["comments"][number]] : [];
  const router = createRouter({ routeTree: createRootRoute({ component: () => <Comments issue={issue} item="B309" list={list} /> }), history: createMemoryHistory({ initialEntries: ["/"] }) });
  render(<MantineProvider env="test"><QueryClientProvider client={new QueryClient()}><RouterProvider router={router as never} /></QueryClientProvider></MantineProvider>);
};
const type = (text: string) => {
  const f = screen.getByLabelText<HTMLTextAreaElement>("写评论");
  fireEvent.change(f, { target: { value: text } });
  return f;
};

test("@ opens the list; arrows and Enter choose; the server gets the id", async () => {
  show();
  await screen.findByLabelText("写评论");
  await new Promise((r) => setTimeout(r, 50));
  const field = type("请 @工程师");
  await screen.findByRole("option", { name: /林舟\s*· 运行时工程师/, hidden: true });
  expect(document.querySelector('[role="option"]')!.textContent).toBe("林舟 · 运行时工程师在做 T1268-3");
  type("请 @linz");
  fireEvent.keyDown(field, { key: "Enter", isComposing: true });
  expect(field.value).toBe("请 @linz");
  fireEvent.keyDown(field, { key: "Enter" });
  expect(field.value).toBe("请 @林舟 ");
  expect(document.querySelector('[role="option"]')).toBeNull();
  fireEvent.click(screen.getByRole("button", { name: "发送" }));
  await new Promise((r) => setTimeout(r, 50));
  expect(sent[0]!.text).toBe("请 @lin-zhou");
});

test("a comment names members and roles by their names; an unknown one stays", async () => {
  show("@lin-zhou @java-engineer @nobody a@lin-zhou `@types/node`");
  expect((await screen.findByText("@林舟")).title).toBe("运行时工程师");
  expect(screen.getByText("@Java 工程师")).toBeTruthy();
  expect(document.querySelectorAll(".mention")).toHaveLength(2);
  expect(document.querySelector(".history")!.textContent).toContain("@nobody a@lin-zhou @types/node");
});

test("while the members are read, or cannot be, the list says so", async () => {
  const answers = globalThis.fetch;
  globalThis.fetch = (async (path: string, how?: RequestInit) => (path.startsWith("/api/people") ? ({ ok: false, status: 404, json: async () => ({ message: "x" }) } as Response) : answers(path, how))) as typeof fetch;
  show();
  await screen.findByLabelText("写评论");
  type("@");
  expect(await screen.findByText("读不到成员")).toBeTruthy();
});
