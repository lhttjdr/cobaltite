import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRouter, RouterProvider } from "@tanstack/react-router";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import { beforeEach, expect, test } from "vitest";
import type { AgentInfo, Member, MemberPage, People, RolePage, RoleRow } from "../api/people";
import type { Head } from "../api/types";
import { idOf } from "../people";
import { routeTree } from "../routes";
import { delivery, head, workflow } from "./fixture";

const agentOf = (id: string, more: Partial<AgentInfo> = {}): AgentInfo =>
  id === "helper"
    ? { type: "general-purpose", builtin: true, path: null, description: null, tools: null, model: null, skills: [], ...more }
    : { type: id, builtin: false, path: `.claude/agents/${id}.md`, description: `做 ${id} 的事\n第二行`, tools: ["Read", "Grep"], model: null, skills: ["task-work"], ...more };
const java = { id: "java-engineer", label: "Java 工程师", at_work: [], agent: agentOf("java-engineer", { description: "写 Java 和纯 Java 运行时" }) };
const runtime = { id: "runtime-engineer", label: "运行时工程师", at_work: [], agent: agentOf("runtime-engineer", { description: "实现执行：语义、IR、解释器、运行时…" }) };
const runner: RoleRow = { id: "ec2-runner", label: "测试机操作员", at_work: [], agent: agentOf("ec2-runner", { description: "在构建池里跑 cargo 构建和测试，报告结果", tools: null, skills: [] }) };
const helper: RoleRow = { id: "helper", label: "助手", at_work: [], agent: agentOf("helper") };
const member = (id: string, name: string, role: Member["role"], more: Partial<Member> = {}): Member => ({
  id, name, role, good_at: [], active: true, version: 1, state: "free", task: null, kind: null, since: head.read_at - 7200, sign: null, in_file: true, ...more,
});
const ye = member("ye-qing", "叶青", java, { state: "working", task: "T1207-3", kind: { id: "code", label: "实装" }, sign: "LOST" });
const zhou = member("zhou-mu", "周牧", runtime, { state: "waiting", task: "T1213-3", kind: { id: "code", label: "实装" }, good_at: [{ id: "mf", label: "Micro Focus" }] });
const gone = member("jiu-ren", "旧人", java, { active: false, state: "retired" });
const service = { ...head, mode: "service" as const };
const all: People = { head: service, people: [ye, zhou, member("su-cheng", "苏澄", java, { in_file: false }), gone], roles: [java, runtime, runner], epics: [{ id: "mf", label: "Micro Focus" }] };
const mirror: People = { ...all, head, people: [ye, zhou].map((m) => ({ ...m, state: null, task: null, kind: null, since: null, sign: null })), roles: [{ ...java, at_work: ["T1207-3", "T1318-3"] }, { ...runtime, at_work: [] }] };
const rolePage = (row: RoleRow, members: Member[], head: Head = service): RolePage => ({ head, role: { id: row.id, label: row.label }, agent: row.agent, at_work: row.at_work, members });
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
    "/api/roles/java-engineer": rolePage(java, [member("su-cheng", "苏澄", java, { in_file: false }), ye, gone]),
    "/api/roles/runtime-engineer": rolePage(runtime, [zhou, member("chen-li", "陈砺", runtime, { state: "working", task: "T1213-4" })]),
    "/api/roles/ec2-runner": rolePage(runner, []),
    "/api/roles/helper": { head: service, role: { id: "helper", label: "助手" }, agent: helper.agent, at_work: [], members: [member("helper-a", "助手甲", helper)] },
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
  const h1 = await screen.findByRole("heading", { level: 1 });
  expect(h1.textContent).toBe("周牧运行时工程师");
  expect(h1.querySelector(".role-badge")?.textContent).toBe("运行时工程师");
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
  expect((await screen.findByRole("link", { name: "代码审查员" })).getAttribute("href")).toBe("/role/rules-reviewer");
  expect(document.querySelector(".history")!.textContent).not.toContain("rules-reviewer-b");
});

test("each role shows its agent type, counts and the first line of its description; a built-in says so", async () => {
  open("/people");
  const javaRole = await screen.findByRole("region", { name: "Java 工程师" });
  expect(javaRole.textContent).toContain("Java 工程师 · java-engineer");
  expect(javaRole.textContent).toContain("2 人 · 空闲 1 · 工作中 1 · 等评审 0");
  expect(javaRole.textContent).toContain("写 Java 和纯 Java 运行时");
  expect(javaRole.textContent).not.toContain("第二行");
  expect(within(javaRole).getByRole("link", { name: "看角色" }).getAttribute("href")).toBe("/role/java-engineer");
  const runnerRole = screen.getByRole("region", { name: "测试机操作员" });
  expect(runnerRole.textContent).toContain("ec2-runner");
  expect(runnerRole.textContent).toContain("在构建池里跑 cargo 构建和测试，报告结果");
  answers["/api/people"] = { ...all, roles: [...all.roles, helper], people: [...all.people, member("helper-a", "助手甲", helper)] };
  open("/people");
  const helperRole = await screen.findByRole("region", { name: "助手" });
  expect(helperRole.textContent).toContain("助手 · general-purpose（内置）");
});

test("the page of a role shows the agent metadata read-only, the file link and the members, free first", async () => {
  open("/role/java-engineer");
  expect((await screen.findByRole("heading", { level: 1 })).textContent).toContain("Java 工程师");
  const text = document.querySelector("main")!.textContent!;
  for (const t of ["Java 工程师 java-engineer", "2 人 · 空闲 1 · 工作中 1 · 等评审 0 · 已离开 1", "说明", "写 Java 和纯 Java 运行时", "工具", "Read · Grep", "模型", "默认（文件没有写 model）", "技能", "task-work", "以 main 为准，只读；要改请提交这个文件或 roles.toml", "空闲（可以派工） 1", "其他成员 2"]) expect(text).toContain(t);
  const view = screen.getByRole("link", { name: "查看文件" });
  expect(decodeURIComponent(view.getAttribute("href")!)).toContain("/file?path=.claude/agents/java-engineer.md");
  expect(screen.getByRole("button", { name: "添加成员" })).toBeTruthy();
  // Free first: 苏澄 is in the free group, before 叶青.
  const items = screen.getAllByRole("listitem");
  expect(items[0]!.getAttribute("aria-label")).toBe("苏澄");
});

test("a built-in role has no agent file", async () => {
  open("/role/helper");
  const text = (await screen.findByText(/内置 general-purpose/)).textContent!;
  expect(text).toContain("没有 agent 文件");
  expect(document.querySelector("main")!.textContent).toContain("general-purpose（内置）");
  expect(screen.queryByRole("link", { name: "查看文件" })).toBeNull();
});

test("a role without a member still shows its agent", async () => {
  open("/role/ec2-runner");
  const runner = await screen.findByText("还没有成员");
  expect(runner).toBeTruthy();
  expect(document.querySelector("main")!.textContent).toContain("ec2-runner");
  expect(document.querySelector("main")!.textContent).toContain("全部工具");
});

test("the page of a member links the role page and has the agent type and its model", async () => {
  open("/people/zhou-mu");
  await screen.findByRole("heading", { level: 1 });
  const text = document.querySelector("main")!.textContent!;
  expect(text).toContain("Agent 类型");
  expect(text).toContain("runtime-engineer");
  expect(text).toContain("模型 默认");
  expect(screen.getAllByRole("link", { name: "运行时工程师" }).every((a) => a.getAttribute("href") === "/role/runtime-engineer")).toBe(true);
});

test("a drift of roles.toml or .claude/agents is shown on top of every screen", async () => {
  answers["/api/people"] = { ...all, head: { ...service, roles_fault: "tools/pm/roles.toml line 57: runtime-engineer runs as runtime-engineer, but .claude/agents/runtime-engineer.md is not there" } };
  open("/people");
  expect(await screen.findByText(/roles\.toml 或 \.claude\/agents 有错，上一版继续有效：/)).toBeTruthy();
  expect(document.body.textContent).toContain("roles.toml 或 .claude/agents 有错，上一版继续有效：tools/pm/roles.toml line 57: runtime-engineer runs as runtime-engineer, but .claude/agents/runtime-engineer.md is not there");
});

test("while the files rule the role page shows no state, no counts, and its add button is grey with the reason", async () => {
  const row = mirror.roles[0]!;
  answers["/api/roles/java-engineer"] = rolePage(row, mirror.people, head);
  open("/role/java-engineer");
  await screen.findByRole("heading", { level: 1 });
  const main = document.querySelector("main")!.textContent!;
  expect(main).toContain("2 人");
  expect(main).not.toContain("空闲 0");
  expect(main).toContain("台账里只有角色，没有成员的名字。谁在做什么，切换后按成员显示。");
  expect(main).toContain("其他成员 2");
  expect(main).not.toContain("空闲（可以派工）");
  const list = screen.getAllByRole("listitem");
  expect(list[0]!.textContent).not.toContain("空闲");
  expect(list[0]!.textContent).not.toContain("小时");
  const add = screen.getByRole<HTMLButtonElement>("button", { name: "添加成员" });
  expect([add.disabled, add.title]).toEqual([true, "现在以台账文件为准，切换后可用"]);
});

// C16, C17 (DESIGN 2.7): the role select of 添加 and 改 shows label · agent type, and （内置） for a built-in.
test("the role select of 添加 and 改 shows the label, the agent type and a built-in mark", async () => {
  answers["/api/people"] = { ...all, roles: [...all.roles, helper] };
  open("/people");
  fireEvent.click(await screen.findByRole("button", { name: "添加成员" }));
  const select = (await screen.findByRole("combobox")) as HTMLInputElement;
  expect(select.value).toBe("");
  const listed = [...document.querySelectorAll('[role="option"]')].map((o) => o.textContent);
  expect(listed).toContain("Java 工程师 · java-engineer");
  expect(listed).toContain("助手 · general-purpose（内置）");
  fireEvent.click(screen.getByRole("button", { name: "取消" }));
  fireEvent.click(await screen.findByRole("button", { name: "改 叶青" }));
  const change = (await screen.findByRole("combobox")) as HTMLInputElement;
  expect(change.value).toBe("Java 工程师 · java-engineer");
});

// C16, C17 (DESIGN 2.7): 添加成员 on a role page opens the dialog with that role chosen, a built-in included.
test("添加成员 on a role page opens the dialog with that role chosen", async () => {
  answers["/api/people"] = { ...all, roles: [...all.roles, helper] };
  open("/role/java-engineer");
  await screen.findByRole("heading", { level: 1 });
  await waitFor(() => expect(screen.getByRole<HTMLButtonElement>("button", { name: "添加成员" }).disabled).toBe(false));
  fireEvent.click(screen.getByRole("button", { name: "添加成员" }));
  const select = (await screen.findByRole("combobox")) as HTMLInputElement;
  expect(select.value).toBe("Java 工程师 · java-engineer");
  expect(screen.getByRole("dialog")).toBeTruthy();
  answers["/api/roles/helper"] = { head: service, role: { id: "helper", label: "助手" }, agent: helper.agent, at_work: [], members: [] };
  open("/role/helper");
  await screen.findByRole("heading", { level: 1 });
  await waitFor(() => expect(screen.getAllByRole<HTMLButtonElement>("button", { name: "添加成员" }).at(-1)!.disabled).toBe(false));
  fireEvent.click(screen.getAllByRole("button", { name: "添加成员" }).at(-1)!);
  const builtin = (await screen.findAllByRole("combobox")).at(-1) as HTMLInputElement;
  expect(builtin.value).toBe("助手 · general-purpose（内置）");
});
