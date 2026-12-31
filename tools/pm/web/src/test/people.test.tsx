import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { render, screen, within } from "@testing-library/react";
import { beforeEach, expect, test } from "vitest";
import type { Member, MemberPage, People } from "../api/people";
import { idOf } from "../people";
import { routeTree } from "../routes";
import { delivery, head, workflow } from "./fixture";

const java = { id: "java-engineer", label: "Java 工程师" };
const runtime = { id: "runtime-engineer", label: "运行时工程师" };
const member = (id: string, name: string, role: Member["role"], more: Partial<Member> = {}): Member => ({
  id, name, role, good_at: [], active: true, version: 1, state: "free", task: null, kind: null, since: head.read_at - 7200, sign: null, in_file: true, ...more,
});
const ye = member("ye-qing", "叶青", java, { state: "working", task: "T1207-3", kind: { id: "code", label: "实装" }, sign: "LOST" });
const zhou = member("zhou-mu", "周牧", runtime, { state: "waiting", task: "T1213-3", kind: { id: "code", label: "实装" }, good_at: [{ id: "mf", label: "Micro Focus" }] });
const gone = member("jiu-ren", "旧人", java, { active: false, state: "retired" });
const service = { ...head, mode: "service" as const };
const all: People = { head: service, people: [ye, zhou, member("su-cheng", "苏澄", java, { in_file: false }), gone], roles: [{ ...java, at_work: [] }, { ...runtime, at_work: [] }, { id: "ec2-runner", label: "测试机操作员", at_work: [] }], epics: [{ id: "mf", label: "Micro Focus" }] };
const mirror: People = { ...all, head, people: [ye, zhou].map((m) => ({ ...m, state: null, task: null, kind: null, since: null, sign: null })), roles: [{ ...java, at_work: ["T1207-3", "T1318-3"] }, { ...runtime, at_work: [] }] };
const page: MemberPage = {
  head: service, member: zhou,
  tasks: [{ task: "T1213-3", title: "文件名", kind: { id: "code", label: "实装" }, duty: "author", state: "review", category: "review", at: 1798728800 }, { task: "T1210-2", title: "索引", kind: { id: "design", label: "设计" }, duty: "reviewer", state: "done", category: "done", at: 1798720000 }],
  record: { tasks: 4, returned: 1, reviews: 2, worked_h: 6, estimate_h: 5, tokens: 1234567 },
  changes: [{ at: 1798728800, by: "human", text: "擅长 加 Micro Focus", why: "做过 T1213", commit: null }],
  runs: [{ id: "R0412", began: 1798725200, ended: 1798728800, task: "T1213-3", tokens: 1000, usd: 1.5 }],
};

let answers: Record<string, unknown>;
beforeEach(() => {
  Element.prototype.scrollIntoView = () => {};
  const users = all.people.map((p) => ({ id: p.id, name: p.name, role: p.role.id, kind: "agent", free: true, active: Number(p.active) }));
  const holder = { user: "zhou-mu", role: runtime.id, role_label: runtime.label, agent: null, alive: true, seen: null };
  const [first, ...others] = delivery.tasks;
  answers = {
    "/api/workflow": workflow, "/api/people": all, "/api/people/zhou-mu": page, "/api/users": { users: [...users, { id: "human", name: "用户", role: null, kind: "human", free: false }] }, "/api/resolve": { words: {} },
    "/api/issues/B309": { ...delivery, tasks: [{ ...first!, holder, events: [{ at: 1, verb: "pass", by: "ye-qing", role: java, round: 1, text: "ok", cause: null, fault: null }] }, ...others] },
  };
  globalThis.fetch = (async (path: string) => {
    const a = answers[new URL(path, "http://x").pathname];
    return { ok: !!a, status: a ? 200 : 404, json: async () => a ?? { message: "没有成员 x。" } } as Response;
  }) as typeof fetch;
});

function open(path: string) {
  const router = createRouter({ routeTree, history: createMemoryHistory({ initialEntries: [path] }) });
  render(<MantineProvider env="test"><QueryClientProvider client={new QueryClient()}><RouterProvider router={router as never} /></QueryClientProvider></MantineProvider>);
}
const item = (name: string) => screen.findByRole("listitem", { name });

test("the members stand by role with state, work and since when; a role without one says so", async () => {
  open("/people");
  expect((await item("叶青")).textContent).toContain("T1207-3 实装2 小时已停下，没有交付");
  expect((await item("周牧")).textContent).toContain("等评审");
  expect((await item("周牧")).textContent).toContain("Micro Focus");
  expect((await item("苏澄")).textContent).toContain("空闲2 小时还没有写进 people.toml");
  expect(screen.getByText("工作中 1，等评审 1，空闲 1")).toBeTruthy();
  expect(screen.getByRole("heading", { level: 1 }).textContent).toBe("成员 3");
  expect(within(screen.getByRole("region", { name: "测试机操作员" })).getByText(/还没有成员/)).toBeTruthy();
  expect(screen.queryByRole("listitem", { name: "旧人" })).toBeNull();
  expect(screen.getByRole("button", { name: "已离开 1" })).toBeTruthy();
});

test("who has a task cannot leave, and the button says which", async () => {
  open("/people");
  const leave = within(await item("叶青")).getByRole<HTMLButtonElement>("button", { name: "离开 叶青" });
  expect([leave.disabled, leave.title]).toEqual([true, "在做 T1207-3，交出以后才能离开"]);
  expect(within(await item("苏澄")).getByRole<HTMLButtonElement>("button", { name: "离开 苏澄" }).disabled).toBe(false);
});

test("where the ledger rules nothing can be changed, and work is told by role", async () => {
  answers["/api/people"] = mirror;
  open("/people");
  const role = await screen.findByRole("region", { name: "Java 工程师" });
  expect(role.textContent).toContain("在做 T1207-3T1318-3");
  expect((await item("叶青")).textContent).not.toContain("空闲");
  expect(screen.getByText(/台账里只有角色/)).toBeTruthy();
  expect(screen.queryByRole("button", { name: /^(改|离开)/ })).toBeNull();
  expect(screen.getByRole<HTMLButtonElement>("button", { name: "添加成员" }).disabled).toBe(true);
});

test("the roles stand as in the list of the members, those without one last", async () => {
  answers["/api/people"] = { ...all, roles: [all.roles[2]!, all.roles[1]!, all.roles[0]!] };
  open("/people");
  await item("叶青");
  expect(screen.getAllByRole("region").map((r) => r.getAttribute("aria-label"))).toEqual(["Java 工程师", "运行时工程师", "测试机操作员"]);
});

test("a change by the file has its commit once", async () => {
  answers["/api/people/zhou-mu"] = { ...page, changes: [{ at: 1, by: null, text: "成为成员", why: "f8dea453c5 the members", commit: "f8dea453c5" }] };
  open("/people/zhou-mu");
  expect((await screen.findByText("成为成员")).textContent).toBe("成为成员f8dea453c5 the members");
});

test("the page of a member: tasks, reviews, record, runs and the changes of the entry", async () => {
  open("/people/zhou-mu");
  expect((await screen.findByRole("heading", { level: 1 })).textContent).toBe("周牧");
  await screen.findByText("您");
  const text = document.querySelector("main")!.textContent!;
  for (const t of ["实装 文件名", "评审设计 索引", "1,234,567", "1.50 USD", "您 擅长 加 Micro Focus", "原因：做过 T1213"]) expect(text).toContain(t);
});

test("a list which the server does not have says so", async () => {
  answers["/api/people/zhou-mu"] = { ...page, head, tasks: null, runs: null, record: null };
  open("/people/zhou-mu");
  expect(await screen.findAllByText(/台账里没有成员的名字/)).toHaveLength(2);
  expect(screen.queryByText("记录")).toBeNull();
});

test("a name leads to the page of the member, a role to its members", async () => {
  open("/issue/B309");
  expect((await screen.findByRole("link", { name: "周牧" })).getAttribute("href")).toBe("/people/zhou-mu");
  expect((await screen.findByRole("link", { name: "叶青" })).getAttribute("href")).toBe("/people/ye-qing");
});

test("the id is proposed in pinyin, with the reading of a surname", async () => {
  expect([await idOf("魏澜"), await idOf("单雄"), await idOf("吕布"), await idOf("Ann Lee"), await idOf("")]).toEqual(["wei-lan", "shan-xiong", "lv-bu", "ann-lee", ""]);
});

test("the history tells the role once where the ledger gave no name, not the name of an agent", async () => {
  const issue = answers["/api/issues/B309"] as typeof delivery;
  const event = { at: 1, verb: "pass", role: { id: "rules-reviewer", label: "代码审查员" }, round: 1, text: "ok", cause: null, fault: null };
  answers["/api/issues/B309"] = { ...issue, tasks: [{ ...issue.tasks[0]!, events: [{ ...event, by: "rules-reviewer-b" }] }] };
  open("/issue/B309");
  expect((await screen.findByRole("link", { name: "代码审查员" })).getAttribute("href")).toBe("/people#rules-reviewer");
  expect(document.querySelector(".history")!.textContent).not.toContain("rules-reviewer-b");
});
