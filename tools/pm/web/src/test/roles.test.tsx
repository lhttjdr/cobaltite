import { MantineProvider } from "@mantine/core";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { createMemoryHistory, createRootRoute, createRouter, RouterProvider } from "@tanstack/react-router";
import { cleanup, fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, expect, test } from "vitest";
// @ts-expect-error the test reads the stylesheet as text, as node does at run time
import { readFileSync } from "node:fs";
import type { User } from "../api/client";
import { type AgentInfo, type Member, type MemberPage, type People, type RolePage, type RoleRow, teamOf } from "../api/people";
import type { Backlog, Board, Card, Entry, Event, Flag, Issue, Task, TaskRow } from "../api/types";
import { nameOfPerson } from "../board";
import { RoleBadge, RoleLegend, nameAndRole, toneOf } from "../role-badge";
import { routeTree } from "../routes";
import { Blocked, Waits, waitsOf, why } from "../ui";
import { backlog as backlogFixture, board as boardFixture, delivery, head, row, task, workflow } from "./fixture";

const css = readFileSync("src/styles.css", "utf8");
const runtime = { id: "runtime-engineer", label: "运行时工程师" };
const java = { id: "java-engineer", label: "Java 工程师" };
const reviewer = { id: "design-reviewer", label: "设计审查员" };
const agentOf = (id: string): AgentInfo => ({ type: id, builtin: false, path: `.claude/agents/${id}.md`, description: null, tools: [], model: null, skills: [] });
const roleRow = (r: { id: string; label: string }): RoleRow => ({ ...r, at_work: [], agent: agentOf(r.id) });
const member = (id: string, name: string, role: Member["role"], more: Partial<Member> = {}): Member => ({
  id, name, role, good_at: [], active: true, version: 1, state: "free", task: null, kind: null, since: head.read_at - 7200, sign: null, in_file: true, ...more,
});
const zhou = member("zhou-mu", "周牧", runtime);
const lin = member("lin-zhou", "林舟", runtime, { state: "working", task: "T1268-3", kind: { id: "code", label: "实装" } });
const ye = member("ye-qing", "叶青", java);
const su = member("su-cheng", "苏澄", java);
const gone = member("jiu-ren", "旧人", java, { active: false, state: "retired" });
const service = { ...head, mode: "service" as const };
const all: People = { head: service, people: [ye, zhou, lin, su, gone], roles: [roleRow(java), roleRow(runtime), roleRow(reviewer)], epics: [] };
const users: User[] = [
  { id: "runtime-a", name: "运行时工程师甲", role: "runtime-engineer", role_label: "运行时工程师", kind: "agent", free: true, active: 1 },
  { id: "runtime-b", name: "运行时工程师乙", role: "runtime-engineer", role_label: "运行时工程师", kind: "agent", free: false, active: 1 },
  { id: "java-a", name: "Java 工程师甲", role: "java-engineer", kind: "agent", free: true, active: 1 },
  { id: "human", name: "用户", role: null, kind: "human", free: false, active: 1 },
];
const page: MemberPage = {
  head: service, member: zhou, tasks: [], record: null,
  changes: [
    { at: 1798728800, by: "ye-qing", text: "改了擅长", why: null, commit: null },
    { at: 1798720000, by: "human", text: "加了说明", why: null, commit: null },
  ],
  runs: [],
};
const rolePage = (r: { id: string; label: string }, members: Member[]): RolePage => ({ head: service, role: r, agent: agentOf(r.id), at_work: [], members });

let answers: Record<string, unknown>;
let calls: { path: string; method: string; body?: unknown }[];
let pending: Set<string>;
beforeEach(() => {
  Element.prototype.scrollIntoView = () => {};
  calls = [];
  pending = new Set();
  answers = {
    "/api/workflow": workflow,
    "/api/people": all,
    "/api/users": { users },
    "/api/resolve": { words: {} },
    "/api/people/zhou-mu": page,
    "/api/roles/java-engineer": rolePage(java, [ye, su, gone]),
  };
  globalThis.fetch = (async (path: string, init?: RequestInit) => {
    const p = new URL(path, "http://x").pathname;
    const method = init?.method ?? "GET";
    calls.push({ path: p, method, body: init?.body ? JSON.parse(String(init.body)) : undefined });
    if (pending.has(p)) return new Promise<Response>(() => {});
    if (method !== "GET") return { ok: true, status: 200, json: async () => ({ id: "B309", version: 2, number: 1 }) } as Response;
    const a = answers[p];
    return { ok: !!a, status: a ? 200 : 404, json: async () => a ?? { message: `没有 ${p}。` } } as Response;
  }) as typeof fetch;
});

const ui = (node: ReactNode, client = new QueryClient({ defaultOptions: { queries: { retry: false } } })) => {
  const router = createRouter({ routeTree: createRootRoute({ component: () => <>{node}</> }), history: createMemoryHistory({ initialEntries: ["/"] }) });
  render(<MantineProvider env="test"><QueryClientProvider client={client}><RouterProvider router={router as never} /></QueryClientProvider></MantineProvider>);
  return client;
};
function open(path: string) {
  const router = createRouter({ routeTree, history: createMemoryHistory({ initialEntries: [path] }) });
  render(
    <MantineProvider env="test">
      <QueryClientProvider client={new QueryClient({ defaultOptions: { queries: { retry: false } } })}>
        <RouterProvider router={router as never} />
      </QueryClientProvider>
    </MantineProvider>,
  );
  return router;
}

const fullTask = (t: TaskRow): Task => ({ ...t, worked_h: null, left_out: null, events: [], transitions: [] });
const issueOf = (tasks: Task[], more: Partial<Issue> = {}): Issue => ({ ...delivery, head: service, tasks, comments: [], log: [], ...more });
const entry = (number: number, by: string | null, text: string, more: Partial<Entry> = {}): Entry => ({ number, at: 1798728800, by, of_user: false, item: "B309", text, ...more });
const flagOf = (forList: Flag["for"], reason: string | null = null, more: Partial<Flag> = {}): Flag => ({ since: null, reason, for: forList, of_issue: false, ...more });
const card = (issue: string, tasks: TaskRow[], more: Partial<Card> = {}): Card => ({ ...boardFixture.cards[0]!, id: issue, issue, title: issue, flag: null, tasks, ...more });
const boardWith = (cards: Card[]): Board => ({ ...boardFixture, cards });

// C1 (DESIGN 9.13): the badge is a span with a hidden dot, the label as text, the id when the label is empty, no title.
test("C1 RoleBadge: span with tone and data-role, dot aria-hidden, label or id, nothing for an empty id, no title", () => {
  const { container, rerender } = render(<RoleBadge id="runtime-engineer" label="运行时工程师" />);
  expect(container.innerHTML).toBe('<span class="role-badge tone-3" data-role="runtime-engineer"><i aria-hidden="true"></i>运行时工程师</span>');
  rerender(<RoleBadge id="" label="运行时工程师" />);
  expect(container.innerHTML).toBe("");
  rerender(<RoleBadge id="new-role" label="" />);
  expect(container.textContent).toBe("new-role");
  expect(container.firstElementChild!.getAttribute("title")).toBeNull();
  rerender(<RoleBadge id="new-role" />);
  expect(container.textContent).toBe("new-role");
});

// C2 (DESIGN 9.13): DJB2 mod 8 of the role id; the 21 roles of roles.toml; all eight tones in use.
test("C2 toneOf: the table of the 21 roles, all eight tones, a stable tone for an unknown id", () => {
  const table: [string, number][] = [
    ["pm", 2], ["wbs-planner", 6], ["dispatcher", 4], ["process-coach", 7], ["task-investigator", 4], ["feasibility-checker", 4],
    ["internal-designer", 0], ["design-reviewer", 5], ["runtime-engineer", 3], ["grammar-engineer", 6], ["java-engineer", 1],
    ["procobol-engineer", 7], ["web-engineer", 5], ["rules-reviewer", 6], ["test-reviewer", 3], ["integration-designer", 7],
    ["merge-tester", 1], ["manual-researcher", 4], ["docs-writer", 0], ["ec2-runner", 6], ["helper", 5],
  ];
  for (const [id, tone] of table) expect(toneOf(id), id).toBe(tone);
  expect(new Set(table.map(([, t]) => t)).size).toBe(8);
  expect(toneOf("runtime-engineer")).toBe(toneOf("runtime-engineer"));
  for (const id of ["", "new-role", "a", "some-long-unknown-role"]) {
    const tone = toneOf(id);
    expect(Number.isInteger(tone)).toBe(true);
    expect(tone).toBeGreaterThanOrEqual(0);
    expect(tone).toBeLessThan(8);
  }
});

// C3 (DESIGN 9.13): the label comes from the answer pair beside the role id, not from /api/workflow.
test("C3 a member's label stays Member.role.label while /api/workflow lacks, names wrongly, fails or pends for the role", async () => {
  answers["/api/workflow"] = { ...workflow, roles: [{ id: "runtime-engineer", label: "旧名字" }, { id: "internal-designer", label: "设计师" }] };
  open("/people");
  expect((await screen.findByRole("listitem", { name: "周牧" })).querySelector(".role-badge")!.textContent).toBe("运行时工程师");
  cleanup();
  delete answers["/api/workflow"];
  open("/people");
  expect((await screen.findByRole("listitem", { name: "周牧" })).querySelector(".role-badge")!.textContent).toBe("运行时工程师");
  cleanup();
  pending.add("/api/workflow");
  open("/people");
  expect((await screen.findByRole("listitem", { name: "周牧" })).querySelector(".role-badge")!.textContent).toBe("运行时工程师");
});

test("C3 Mention in a comment takes the role label from /api/people, not /api/workflow; an empty label reads as its id", async () => {
  answers["/api/workflow"] = { ...workflow, roles: [{ id: "runtime-engineer", label: "旧名字" }] };
  answers["/api/issues/B309"] = issueOf([fullTask(task("B309", 1, "design", "done"))], { comments: [entry(1, "ye-qing", "看 @lin-zhou 和 @java-engineer")] });
  open("/issue/B309");
  await screen.findByRole("heading", { name: "交付 309" });
  fireEvent.click(screen.getByRole("tab", { name: /评论/ }));
  expect((await screen.findByText("@林舟")).title).toBe("运行时工程师");
  const badge = document.querySelector(".mention .role-badge")!;
  expect(badge.textContent).toBe("运行时工程师");
  expect(badge.className).toContain(`tone-${toneOf("runtime-engineer")}`);
  expect(screen.getByText("@Java 工程师")).toBeTruthy();
  expect(document.querySelector(".history")!.textContent).not.toContain("旧名字");
  cleanup();
  answers["/api/people"] = { ...all, people: [...all.people, member("new-one", "新人", { id: "new-role", label: "" })], roles: [...all.roles, roleRow({ id: "new-role", label: "" })] };
  open("/people");
  expect((await screen.findByRole("listitem", { name: "新人" })).querySelector(".role-badge")!.textContent).toBe("new-role");
});

// C4 (DESIGN 9.13): a member by id or name: link, sibling badge, title, retired member.
test("C4 MemberName: link named by the name to the member page, badge as sibling after it, title with the role and 已离开", async () => {
  open("/people");
  const item = await screen.findByRole("listitem", { name: "周牧" });
  const box = item.querySelector(".member-name")! as HTMLElement;
  const link = within(box).getByRole("link", { name: "周牧" });
  expect(link.getAttribute("href")).toBe("/people/zhou-mu");
  expect(link.getAttribute("title")).toBe("运行时工程师");
  expect(box.textContent).toBe("周牧运行时工程师");
  const badge = box.querySelector(".role-badge")!;
  expect(badge.textContent).toBe("运行时工程师");
  expect(badge.className).toBe("role-badge tone-3");
  expect(link.nextSibling).toBe(badge);
  expect(link.querySelector(".role-badge")).toBeNull();
  expect(link.textContent).toBe("周牧");
  fireEvent.click(screen.getByRole("button", { name: "已离开 1" }));
  const old = await screen.findByRole("listitem", { name: "旧人" });
  expect(within(old).getByRole("link", { name: "旧人" }).getAttribute("title")).toBe("Java 工程师，已离开");
  expect(old.querySelector(".role-badge")!.textContent).toBe("Java 工程师");
});

// C5 (DESIGN 9.13): old words, system ids and the human stay plain.
test("C5 MemberName outside the members: an old word, nobody, server, pool or human is plain text with no link and no badge", async () => {
  answers["/api/people/zhou-mu"] = {
    ...page,
    changes: [
      { at: 5, by: "pm", text: "改", why: null, commit: null },
      { at: 4, by: "nobody", text: "改", why: null, commit: null },
      { at: 3, by: "server", text: "改", why: null, commit: null },
      { at: 2, by: "pool", text: "改", why: null, commit: null },
      { at: 1, by: "human", text: "改", why: null, commit: null },
    ],
  };
  open("/people/zhou-mu");
  await screen.findByRole("heading", { level: 1 });
  const items = [...document.querySelectorAll<HTMLElement>(".history li")];
  expect(items.map((li) => li.querySelector("b")!.textContent!.trim())).toEqual(["pm", "nobody", "server", "pool", "您"]);
  for (const li of items) {
    expect(li.querySelector(".role-badge")).toBeNull();
    expect(li.querySelector("b a")).toBeNull();
  }
});

// C6 (DESIGN 9.13): the badge beside a member's name is his present role, not the step role of the holder (component fixture).
test("C6 a board card of a member found by name shows his present role, not the holder's differing step role", async () => {
  const holder = { user: "周牧", role: "internal-designer", role_label: "设计师", agent: null, alive: true, seen: null };
  answers["/api/board"] = boardWith([card("T0001", [task("T0001", 2, "design", "doing", { holder })])]);
  open("/board");
  const lane = await screen.findByRole("region", { name: "T0001" });
  const link = await within(lane).findByRole("link", { name: "周牧" });
  expect(link.getAttribute("href")).toBe("/people/zhou-mu");
  expect(lane.querySelector(".role-badge")!.textContent).toBe("运行时工程师");
  expect(lane.querySelector(".role-badge")!.className).toContain("tone-3");
  expect(lane.textContent).not.toContain("设计师");
});

// C7 (DESIGN 9.13): mirror role-only holder and handed_over_by stay RoleName, no badge.
test("C7 a mirror holder with only a role and a role-only handed_over_by are RoleName links with no badge", async () => {
  const mirrorHolder = { user: null, role: "internal-designer", role_label: "设计师", agent: null, alive: true, seen: null };
  answers["/api/board"] = boardWith([card("T0001", [
    task("T0001", 2, "design", "doing", { holder: mirrorHolder }),
    task("T0001", 1, "study", "done", { handed_over_by: { id: "task-investigator", label: "调查员" } }),
  ])]);
  open("/board");
  const lane = await screen.findByRole("region", { name: "T0001" });
  expect(within(lane).getByRole("link", { name: "设计师" }).getAttribute("href")).toBe("/role/internal-designer");
  expect(within(lane).getByRole("link", { name: "调查员" }).getAttribute("href")).toBe("/role/task-investigator");
  expect(lane.querySelector(".role-badge")).toBeNull();
});

// C8 (DESIGN 9.13): Person in 首页, 待办, the issue task table and the task 详情.
test("C8 a member holder carries the badge in 首页 正在做, 待办 an opened issue, the issue task table and the task 详情", async () => {
  const holder = { user: "周牧", role: "runtime-engineer", role_label: "运行时工程师", agent: null, alive: true, seen: null };
  const doing = task("T0001", 2, "design", "doing", { holder });
  answers["/api/board"] = boardWith([card("T0001", [doing])]);
  answers["/api/backlog"] = { ...backlogFixture, sprints: [], backlog: { count: 1, after: null, issues: [row("T0001", "文件名", [doing])], not_pushed: [] } } as Backlog;
  open("/home");
  const work = await screen.findByRole("region", { name: "正在做" });
  expect((await within(work).findByRole("link", { name: "周牧" })).getAttribute("href")).toBe("/people/zhou-mu");
  expect(work.querySelector(".role-badge")!.textContent).toBe("运行时工程师");
  cleanup();
  open("/backlog");
  const list = await screen.findByRole("region", { name: "待办" });
  fireEvent.click(within(list).getByRole("button", { name: "展开 T0001" }));
  expect((await within(list).findByRole("link", { name: "周牧" })).getAttribute("href")).toBe("/people/zhou-mu");
  expect(within(list).getByRole("link", { name: "周牧" }).closest(".person")!.querySelector(".role-badge")!.textContent).toBe("运行时工程师");
  cleanup();
  answers["/api/issues/B309"] = issueOf([fullTask(task("B309", 1, "design", "doing", { holder }))]);
  open("/issue/B309");
  await screen.findByRole("heading", { name: "交付 309" });
  expect((await screen.findByRole("link", { name: "周牧" })).closest(".person")!.querySelector(".role-badge")!.textContent).toBe("运行时工程师");
  cleanup();
  open("/task/B309-1");
  await screen.findByRole("heading", { name: /设计：/ });
  expect((await screen.findByRole("link", { name: "周牧" })).closest(".person")!.querySelector(".role-badge")!.textContent).toBe("运行时工程师");
});

// C9 (DESIGN 9.13): history By: a member is the name link + badge once; a role-only entry stays RoleName.
test("C9 history By: a member stands as name link + badge with no second copy of the role; role-only stays RoleName", async () => {
  const events: Event[] = [
    { at: 10, verb: "submit", by: "ye-qing", role: java, round: 1, text: "做了", cause: null, fault: null },
    { at: 9, verb: "pass", by: null, role: reviewer, round: 1, text: "过了", cause: null, fault: null },
  ];
  answers["/api/issues/B309"] = issueOf([{ ...fullTask(task("B309", 1, "design", "done")), events }]);
  open("/issue/B309");
  await screen.findByRole("heading", { name: "交付 309" });
  const items = [...document.querySelectorAll<HTMLElement>(".history li")];
  const member = items[0]!;
  expect((await within(member).findByRole("link", { name: "叶青" })).getAttribute("href")).toBe("/people/ye-qing");
  expect(member.querySelector(".role-badge")!.textContent).toBe("Java 工程师");
  expect(member.textContent).toContain("提交评审，叶青Java 工程师");
  expect(member.querySelector(".muted")).toBeNull();
  const byRole = items[1]!;
  expect(within(byRole).getByRole("link", { name: "设计审查员" }).getAttribute("href")).toBe("/role/design-reviewer");
  expect(byRole.querySelector(".role-badge")).toBeNull();
});

// C10 (DESIGN 9.13): comment and log authors, and mentions inside a comment.
test("C10 comments and logs: member author link + badge, 您 no badge, old word text; @member and @role in the text", async () => {
  answers["/api/issues/B309"] = issueOf([fullTask(task("B309", 1, "design", "done"))], {
    comments: [
      entry(1, "ye-qing", "看看 @lin-zhou @java-engineer @nobody"),
      entry(2, null, "用户说", { of_user: true }),
      entry(3, "old-agent", "旧的"),
    ],
    log: [entry(1, "ye-qing", "跑完"), entry(2, null, "手动", { of_user: true })],
  });
  open("/issue/B309");
  await screen.findByRole("heading", { name: "交付 309" });
  fireEvent.click(screen.getByRole("tab", { name: /评论/ }));
  const items = [...document.querySelectorAll<HTMLElement>(".history li")];
  expect((await within(items[0]!).findByRole("link", { name: "叶青" })).getAttribute("href")).toBe("/people/ye-qing");
  expect(items[0]!.querySelector(".role-badge")!.textContent).toBe("Java 工程师");
  expect(within(items[1]!).getByText("用户说")).toBeTruthy();
  expect(items[1]!.querySelector("b")!.textContent).toBe("您");
  expect(items[1]!.querySelector(".role-badge")).toBeNull();
  expect(items[2]!.querySelector("b")!.textContent).toBe("old-agent");
  expect(items[2]!.querySelector("b a, .role-badge")).toBeNull();
  expect((await screen.findByText("@林舟")).title).toBe("运行时工程师");
  expect(document.querySelectorAll(".mention")).toHaveLength(2);
  expect(screen.getByText("@Java 工程师").closest("a")!.getAttribute("href")).toBe("/role/java-engineer");
  expect(screen.getByText("@Java 工程师").closest(".mention")!.querySelector(".role-badge")).toBeNull();
  expect(document.querySelector(".history")!.textContent).toContain("@nobody");
  fireEvent.click(screen.getByRole("tab", { name: /日志/ }));
  const log = [...document.querySelectorAll<HTMLElement>(".history li")];
  expect(await within(log[0]!).findByRole("link", { name: "叶青" })).toBeTruthy();
  expect(log[0]!.querySelector(".role-badge")!.textContent).toBe("Java 工程师");
  expect(log[1]!.querySelector("b")!.textContent).toBe("您");
  expect(log[1]!.querySelector(".role-badge")).toBeNull();
});

// C11 (DESIGN 9.13): the mention dropdown: badge in a member option, plain role option, human without badge, labels from /api/people, Enter sends the id.
test("C11 mention dropdown: member 林舟 · badge from /api/people though /api/workflow lacks the role; role plain; human 用户 + 您; Enter sends @lin-zhou", async () => {
  answers["/api/workflow"] = { ...workflow, roles: [{ id: "internal-designer", label: "设计师" }] };
  answers["/api/issues/B309"] = issueOf([fullTask(task("B309", 1, "design", "done"))]);
  open("/issue/B309");
  await screen.findByRole("heading", { name: "交付 309" });
  fireEvent.click(screen.getByRole("tab", { name: /评论/ }));
  const field = await screen.findByLabelText("写评论");
  fireEvent.change(field, { target: { value: "请 @工程师" } });
  const option = await screen.findByRole("option", { name: /林舟\s*· 运行时工程师/, hidden: true });
  expect(option.textContent).toBe("林舟 · 运行时工程师在做 T1268-3");
  expect(option.querySelector(".role-badge")!.textContent).toBe("运行时工程师");
  expect(option.querySelector(".role-badge")!.className).toContain("tone-3");
  const roleOption = [...document.querySelectorAll('[role="option"]')].find((o) => o.querySelector("span")?.textContent === "运行时工程师")!;
  expect(roleOption).toBeTruthy();
  expect(roleOption.querySelector(".role-badge")).toBeNull();
  fireEvent.change(field, { target: { value: "请 @" } });
  await waitFor(() => expect([...document.querySelectorAll('[role="option"]')].some((o) => o.textContent!.includes("用户"))).toBe(true));
  const human = [...document.querySelectorAll('[role="option"]')].find((o) => o.textContent!.startsWith("用户"))!;
  expect(human.textContent).toContain("您");
  expect(human.querySelector(".role-badge")).toBeNull();
  fireEvent.change(field, { target: { value: "请 @linz" } });
  fireEvent.keyDown(field, { key: "Enter" });
  expect((field as HTMLTextAreaElement).value).toBe("请 @林舟 ");
  fireEvent.click(screen.getByRole("button", { name: "发送" }));
  await waitFor(() => expect(calls.some((c) => c.method === "POST" && c.path === "/api/items/B309/comments")).toBe(true));
  expect(calls.find((c) => c.method === "POST")!.body).toEqual({ text: "请 @lin-zhou" });
});

test("C11 a member whose role has an empty label reads name · id in the mention dropdown", async () => {
  answers["/api/people"] = { ...all, people: [...all.people, member("new-one", "新人", { id: "new-role", label: "" })], roles: [...all.roles, roleRow({ id: "new-role", label: "" })] };
  answers["/api/issues/B309"] = issueOf([fullTask(task("B309", 1, "design", "done"))]);
  open("/issue/B309");
  await screen.findByRole("heading", { name: "交付 309" });
  fireEvent.click(screen.getByRole("tab", { name: /评论/ }));
  const field = await screen.findByLabelText("写评论");
  fireEvent.change(field, { target: { value: "@new" } });
  const option = await screen.findByRole("option", { name: /新人 · new-role/, hidden: true });
  expect(option.textContent).toBe("新人 · new-role空闲");
  expect(option.querySelector(".role-badge")!.textContent).toBe("new-role");
});

// C12 (DESIGN 9.13): MoveDialog 交给谁: label from /api/users role_label with a real badge, empty label reads the id, sent user is the id.
test("C12 交给谁: option text and badge from /api/users role_label, empty label reads the id, input shows the label, the sent user is the id", async () => {
  expect(nameAndRole("甲", "运行时工程师", "runtime-engineer")).toBe("甲 · 运行时工程师");
  expect(nameAndRole("甲", "", "runtime-engineer")).toBe("甲 · runtime-engineer");
  expect(nameAndRole("甲", null, "runtime-engineer")).toBe("甲 · runtime-engineer");
  expect(nameAndRole("甲", null, null)).toBe("甲");
  const t: Task = {
    ...fullTask(task("T0001", 3, "code", "todo")),
    transitions: [{ id: "start", label: "开始", to: "doing", roles: ["runtime-engineer", "java-engineer"], needs: ["own"], counts: false, confirm: [], hint: null, refused: null }],
  };
  answers["/api/issues/T0001"] = issueOf([t]);
  open("/task/T0001-3");
  await screen.findByRole("heading", { name: /实装：/ });
  fireEvent.click(await screen.findByRole("button", { name: "状态：待办" }));
  await waitFor(() => expect(calls.some((c) => c.path === "/api/people")).toBe(true));
  const peopleAsked = calls.filter((c) => c.path === "/api/people").length;
  fireEvent.click(await screen.findByRole("menuitem", { name: /开始/ }));
  const dialog = await screen.findByRole("dialog");
  const select = within(dialog).getByRole("combobox");
  fireEvent.click(select);
  const a = await screen.findByRole("option", { name: /运行时工程师甲 · 运行时工程师/, hidden: true });
  expect(a.querySelector(".role-badge")!.textContent).toBe("运行时工程师");
  expect(a.querySelector(".role-badge")!.className).toContain("tone-3");
  const b = await screen.findByRole("option", { name: /Java 工程师甲 · java-engineer/, hidden: true });
  expect(b.querySelector(".role-badge")!.textContent).toBe("java-engineer");
  expect(b.querySelector(".role-badge")!.className).toContain(`tone-${toneOf("java-engineer")}`);
  fireEvent.click(a);
  expect((select as HTMLInputElement).value).toBe("运行时工程师甲 · 运行时工程师");
  expect(calls.filter((c) => c.path === "/api/people").length).toBe(peopleAsked);
  expect(calls.some((c) => c.path === "/api/users")).toBe(true);
  fireEvent.click(within(dialog).getByRole("button", { name: "开始" }));
  await waitFor(() => expect(calls.some((c) => c.method === "POST" && c.path === "/api/tasks/T0001-3/move")).toBe(true));
  expect(calls.find((c) => c.method === "POST")!.body).toMatchObject({ user: "runtime-a", transition: "start" });
});

// C13 (DESIGN 9.13): the board 成员 filter: member option with badge found by id or name, role-only plain, ?person=<id> normalized.
test("C13 board 成员 filter: options with badge, role-only plain, ?person=zhou-mu resolves to 周牧 and filters, choosing stores the name", async () => {
  const team = teamOf({ people: all.people });
  expect(nameOfPerson("zhou-mu", team)).toBe("周牧");
  expect(nameOfPerson("周牧", team)).toBe("周牧");
  expect(nameOfPerson("设计师", team)).toBe("设计师");
  expect(nameOfPerson("zhou-mu", undefined)).toBe("zhou-mu");
  const memberHolder = { user: "周牧", role: "internal-designer", role_label: "设计师", agent: null, alive: true, seen: null };
  const roleHolder = { user: null, role: "internal-designer", role_label: "设计师", agent: null, alive: true, seen: null };
  answers["/api/board"] = boardWith([
    card("T0001", [task("T0001", 2, "design", "doing", { holder: memberHolder })]),
    card("T0002", [task("T0002", 2, "design", "doing", { holder: roleHolder })]),
  ]);
  const router = open("/board?person=zhou-mu");
  await screen.findByRole("region", { name: "T0001" });
  expect(screen.queryByRole("region", { name: "T0002" })).toBeNull();
  const select = screen.getByRole("combobox", { name: "成员" }) as HTMLInputElement;
  expect(select.value).toBe("周牧 · 运行时工程师");
  fireEvent.click(select);
  const options = await waitFor(() => {
    const list = [...document.querySelectorAll('[role="option"]')];
    expect(list.length).toBeGreaterThan(1);
    return list;
  });
  const memberOption = options.find((o) => o.textContent!.startsWith("周牧 · 运行时工程师"))!;
  expect(memberOption.querySelector(".role-badge")!.textContent).toBe("运行时工程师");
  const roleOption = options.find((o) => o.textContent === "设计师")!;
  expect(roleOption).toBeTruthy();
  expect(roleOption.querySelector(".role-badge")).toBeNull();
  fireEvent.click(roleOption);
  await screen.findByRole("region", { name: "T0002" });
  await waitFor(() => expect(router.state.location.search).toMatchObject({ person: "设计师" }));
  expect(screen.queryByRole("region", { name: "T0001" })).toBeNull();
  fireEvent.click(screen.getByRole("combobox", { name: "成员" }));
  const again = await waitFor(() => {
    const o = [...document.querySelectorAll('[role="option"]')].find((x) => x.querySelector(".role-badge"));
    expect(o).toBeTruthy();
    return o!;
  });
  fireEvent.click(again);
  await waitFor(() => expect(router.state.location.search).toMatchObject({ person: "周牧" }));
  await screen.findByRole("region", { name: "T0001" });
  cleanup();
  open("/people/zhou-mu");
  await screen.findByRole("heading", { level: 1 });
  const link = screen.getByRole("link", { name: "看板上的任务" });
  expect(decodeURIComponent(link.getAttribute("href")!)).toBe("/board?person=周牧");
});

test("C13 while /api/people is away the filter options are plain values; ?person=周牧 still filters, ?person=zhou-mu matches no card", async () => {
  const memberHolder = { user: "周牧", role: "internal-designer", role_label: "设计师", agent: null, alive: true, seen: null };
  answers["/api/board"] = boardWith([card("T0001", [task("T0001", 2, "design", "doing", { holder: memberHolder })])]);
  delete answers["/api/people"];
  open("/board?person=zhou-mu");
  expect(await screen.findByText("没有符合条件的任务。")).toBeTruthy();
  fireEvent.click(screen.getByRole("combobox", { name: "成员" }));
  const plain = await waitFor(() => {
    const o = [...document.querySelectorAll('[role="option"]')].find((x) => x.textContent === "zhou-mu");
    expect(o).toBeTruthy();
    return o!;
  });
  expect(plain.querySelector(".role-badge")).toBeNull();
  cleanup();
  open("/board?person=周牧");
  const lane = await screen.findByRole("region", { name: "T0001" });
  await waitFor(() => expect(lane.textContent).toContain("周牧"));
  expect(lane.querySelector(".role-badge")).toBeNull();
  fireEvent.click(screen.getByRole("combobox", { name: "成员" }));
  const option = await waitFor(() => {
    const o = [...document.querySelectorAll('[role="option"]')].find((x) => x.textContent === "周牧");
    expect(o).toBeTruthy();
    return o!;
  });
  expect(option.querySelector(".role-badge")).toBeNull();
});

// C14 (DESIGN 9.13): 成员 rows and the legend; mirror keeps badges; empty roles hide the legend.
test("C14 成员 rows carry badges; RoleLegend lists data.roles in order with the same badges, drops human and empty ids, none when empty; mirror too", async () => {
  open("/people");
  await screen.findByRole("listitem", { name: "周牧" });
  const legend = await screen.findByRole("group", { name: "角色图例" });
  const links = within(legend).getAllByRole("link");
  expect(links.map((a) => a.getAttribute("href"))).toEqual(["/role/java-engineer", "/role/runtime-engineer", "/role/design-reviewer"]);
  expect(links.map((a) => a.querySelector(".role-badge")!.textContent)).toEqual(["Java 工程师", "运行时工程师", "设计审查员"]);
  const javaRow = await screen.findByRole("listitem", { name: "叶青" });
  expect(javaRow.querySelector(".role-badge")!.className).toBe(links[0]!.querySelector(".role-badge")!.className);
  expect(javaRow.querySelector(".role-badge")!.textContent).toBe("Java 工程师");
  const runtimeRow = screen.getByRole("listitem", { name: "林舟" });
  expect(runtimeRow.querySelector(".role-badge")!.className).toBe(links[1]!.querySelector(".role-badge")!.className);
  fireEvent.click(screen.getByRole("button", { name: "已离开 1" }));
  expect((await screen.findByRole("listitem", { name: "旧人" })).querySelector(".role-badge")!.textContent).toBe("Java 工程师");
  cleanup();
  answers["/api/people"] = { ...all, roles: [{ id: "human", label: "用户", at_work: [], agent: agentOf("human") }, { id: "", label: "空", at_work: [], agent: agentOf("x") }, roleRow(runtime)] };
  open("/people");
  const leg2 = await screen.findByRole("group", { name: "角色图例" });
  expect(within(leg2).getAllByRole("link").map((a) => a.getAttribute("href"))).toEqual(["/role/runtime-engineer"]);
  cleanup();
  answers["/api/people"] = { ...all, roles: [] };
  open("/people");
  await screen.findByRole("heading", { level: 1 });
  expect(screen.queryByRole("group", { name: "角色图例" })).toBeNull();
  cleanup();
  answers["/api/people"] = { ...all, head, people: [ye, zhou].map((m) => ({ ...m, state: null as null, task: null, kind: null, since: null, sign: null })) };
  open("/people");
  expect((await screen.findByRole("listitem", { name: "叶青" })).querySelector(".role-badge")!.textContent).toBe("Java 工程师");
  expect(screen.getByRole("group", { name: "角色图例" })).toBeTruthy();
});

// C15 (DESIGN 9.13): the member page.
test("C15 member page: h1 holds name and badge without a link; 名单的改动 badge by a member and 您 by the human; crumb and 角色 row unchanged", async () => {
  open("/people/zhou-mu");
  const h1 = await screen.findByRole("heading", { level: 1 });
  expect(h1.textContent).toBe("周牧运行时工程师");
  expect(h1.querySelector("a")).toBeNull();
  expect(h1.querySelector(".role-badge")!.textContent).toBe("运行时工程师");
  expect(document.querySelector(".crumb")!.textContent).toBe("成员 › 运行时工程师");
  expect(screen.getAllByRole("link", { name: "运行时工程师" }).map((a) => a.getAttribute("href"))).toContain("/role/runtime-engineer");
  const changes = [...document.querySelectorAll<HTMLElement>(".history li")];
  expect((await within(changes[0]! as HTMLElement).findByRole("link", { name: "叶青" })).getAttribute("href")).toBe("/people/ye-qing");
  expect(changes[0]!.querySelector(".role-badge")!.textContent).toBe("Java 工程师");
  expect(changes[1]!.querySelector("b")!.textContent!.trim()).toBe("您");
  expect(changes[1]!.querySelector(".role-badge")).toBeNull();
});

// C16 (DESIGN 9.13): 改成员, 离开 and 回来 dialog titles carry the badge after the name; 添加成员 stays plain.
test("C16 the 改成员, 离开 and 回来 dialog titles carry the badge after the name; buttons keep their names; 添加成员 stays plain", async () => {
  open("/people");
  fireEvent.click(await screen.findByRole("button", { name: "改 周牧" }));
  let dialog = await screen.findByRole("dialog");
  expect(dialog.querySelector(".member-name")!.textContent).toBe("改成员：周牧运行时工程师");
  expect(dialog.querySelector(".member-name .role-badge")!.textContent).toBe("运行时工程师");
  fireEvent.click(within(dialog).getByRole("button", { name: "取消" }));
  fireEvent.click(screen.getByRole("button", { name: "离开 周牧" }));
  dialog = await screen.findByRole("dialog");
  expect(dialog.querySelector(".member-name")!.textContent).toBe("离开：周牧运行时工程师");
  expect(dialog.querySelector(".member-name .role-badge")!.textContent).toBe("运行时工程师");
  fireEvent.click(within(dialog).getByRole("button", { name: "取消" }));
  fireEvent.click(screen.getByRole("button", { name: "已离开 1" }));
  const old = await screen.findByRole("listitem", { name: "旧人" });
  expect(within(old).getByRole("button", { name: "回来 旧人" })).toBeTruthy();
  fireEvent.click(within(old).getByRole("button", { name: "回来 旧人" }));
  dialog = await screen.findByRole("dialog");
  expect(dialog.querySelector(".member-name")!.textContent).toBe("回来：旧人Java 工程师");
  expect(dialog.querySelector(".member-name .role-badge")!.textContent).toBe("Java 工程师");
  fireEvent.click(within(dialog).getByRole("button", { name: "取消" }));
  fireEvent.click(screen.getByRole("button", { name: "添加成员" }));
  dialog = await screen.findByRole("dialog");
  expect(dialog.querySelector(".member-name")).toBeNull();
  expect(dialog.querySelector(".role-badge")).toBeNull();
  expect(dialog.textContent).toContain("添加成员");
});

// C17 (DESIGN 9.13): /role/java-engineer rows carry the badge; title and counts unchanged.
test("C17 the role page rows are a name link with the badge; title and counts unchanged", async () => {
  open("/role/java-engineer");
  const heading = await screen.findByRole("heading", { level: 1 });
  expect(heading.textContent).toContain("Java 工程师");
  const items = screen.getAllByRole("listitem");
  expect(items.map((li) => li.getAttribute("aria-label"))).toEqual(["叶青", "苏澄", "旧人"]);
  for (const name of ["苏澄", "叶青", "旧人"]) {
    const li = items.find((x) => x.getAttribute("aria-label") === name)!;
    expect((await within(li).findByRole("link", { name })).getAttribute("href")).toBe(`/people/${name === "苏澄" ? "su-cheng" : name === "叶青" ? "ye-qing" : "jiu-ren"}`);
    expect(li.querySelector(".role-badge")!.textContent).toBe("Java 工程师");
  }
  expect(document.querySelector("main")!.textContent).toContain("2 人 · 空闲 2 · 工作中 0 · 等评审 0 · 已离开 1");
});

// C19 (DESIGN 9.13): a flag waiting for a member shows 等 + name + badge everywhere; human 等 您; never the raw id while the team answers.
test("C19 a flag waiting for a member: card, lane, issue and 解除受阻 show 等 周牧 + badge, never zhou-mu; the title names him", async () => {
  const userWait = flagOf([{ item: null, comment: null, user: "zhou-mu", words: null }]);
  answers["/api/board"] = boardWith([
    card("T0001", [task("T0001", 2, "design", "doing", { flag: userWait })]),
    card("T0002", [task("T0002", 1, "study", "todo")], { flag: userWait }),
  ]);
  answers["/api/issues/T0001"] = issueOf([fullTask(task("T0001", 2, "design", "doing", { flag: userWait }))], { id: "T0001", flag: userWait, title: "文件名" });
  open("/board");
  const lane = await screen.findByRole("region", { name: "T0001" });
  const cardBlock = await waitFor(() => {
    const b = lane.querySelector(".card .blocked");
    expect(b?.textContent).toContain("等 周牧");
    return b! as HTMLElement;
  });
  expect(cardBlock.textContent).not.toContain("zhou-mu");
  expect(cardBlock.getAttribute("title")).toBe("等 周牧");
  expect(within(cardBlock).getByRole("link", { name: "周牧" }).getAttribute("href")).toBe("/people/zhou-mu");
  expect(cardBlock.querySelector(".role-badge")!.textContent).toBe("运行时工程师");
  const laneB = screen.getByRole("region", { name: "T0002" });
  const laneBlock = laneB.querySelector(".reason .blocked")! as HTMLElement;
  expect(laneBlock.textContent).toContain("等 周牧");
  expect(laneBlock.textContent).not.toContain("zhou-mu");
  expect(laneBlock.getAttribute("title")).toBe("等 周牧");
  expect(laneBlock.querySelector(".role-badge")!.textContent).toBe("运行时工程师");
  cleanup();
  open("/issue/T0001");
  await screen.findByRole("heading", { name: "文件名" });
  const blocked = await waitFor(() => {
    const b = document.querySelector(".fields .blocked");
    expect(b?.textContent).toContain("等 周牧");
    return b! as HTMLElement;
  });
  expect(blocked.textContent).not.toContain("zhou-mu");
  expect(blocked.getAttribute("title")).toBe("等 周牧");
  fireEvent.click(screen.getByRole("button", { name: "解除受阻" }));
  const dialog = await screen.findByRole("dialog");
  expect(dialog.textContent).toContain("等 周牧");
  expect(dialog.textContent).not.toContain("zhou-mu");
  expect(dialog.querySelector(".role-badge")!.textContent).toBe("运行时工程师");
});

test("C19 Waits: human 等 您, server/pool raw words, for.words and items and comments through Names plain; reason drops its raw value; why(flag) unchanged", async () => {
  const human = flagOf([{ item: null, comment: null, user: "human", words: null }]);
  const server = flagOf([{ item: null, comment: null, user: "server", words: null }]);
  const pool = flagOf([{ item: null, comment: null, user: "pool", words: null }]);
  const words = flagOf([{ item: null, comment: null, user: null, words: "周牧" }]);
  const item = flagOf([{ item: "T0001", comment: null, user: null, words: null }]);
  const comment = flagOf([{ item: null, comment: 3, user: null, words: null }]);
  const dropped = flagOf([{ item: null, comment: null, user: "zhou-mu", words: null }], "等 zhou-mu 回答");
  expect(waitsOf(human)).toEqual([{ kind: "user", id: "human" }]);
  expect(waitsOf(words)).toEqual([{ kind: "text", text: "周牧" }]);
  expect(waitsOf(dropped)).toEqual([]);
  expect(why(human)).toBe("等 human");
  expect(why(human, (id) => (id === "human" ? "您" : id))).toBe("等 您");
  expect(why(server)).toBe("等 server");
  expect(why(words)).toBe("等 周牧");
  expect(why(item)).toBe("等 T0001");
  expect(why(comment)).toBe("等 评论 3 的回答");
  expect(why(dropped)).toBe("等 zhou-mu 回答");
  ui(
    <div>
      {Object.entries({ human, server, pool, words, item, comment }).map(([k, f]) => (
        <div key={k} data-k={k}><Blocked flag={f} /><Waits flag={f} /></div>
      ))}
    </div>,
  );
  const at = async (k: string) => waitFor(() => {
    const el = document.querySelector(`[data-k="${k}"] .blocked`);
    expect(el?.textContent).toContain("等 ");
    return el! as HTMLElement;
  });
  const h = await at("human");
  await waitFor(() => expect(h.textContent).toContain("等 您"));
  expect(h.getAttribute("title")).toBe("等 您");
  expect(h.querySelector("a, .role-badge")).toBeNull();
  const s = await at("server");
  expect(s.textContent).toContain("等 server");
  expect(s.querySelector("a, .role-badge")).toBeNull();
  const p = await at("pool");
  expect(p.textContent).toContain("等 pool");
  expect(p.querySelector("a, .role-badge")).toBeNull();
  const w = await at("words");
  await waitFor(() => expect(w.textContent).toContain("等 周牧"));
  expect(w.querySelector("a, .role-badge")).toBeNull();
  const i = await at("item");
  expect(i.textContent).toContain("等 T0001");
  const c = await at("comment");
  expect(c.textContent).toContain("等 评论 3 的回答");
  expect(document.querySelector('[data-k="dropped"]')).toBeNull();
});

test("C19 a member wait with /api/people loading or failed shows the raw id, no badge; a reason carrying the id drops the wait and asks nothing", async () => {
  const userWait = flagOf([{ item: null, comment: null, user: "zhou-mu", words: null }]);
  pending.add("/api/people");
  ui(<Blocked flag={userWait} />);
  await waitFor(() => expect(document.querySelector(".blocked")!.textContent).toContain("等 zhou-mu"));
  expect(document.querySelector(".blocked")!.querySelector(".role-badge")).toBeNull();
  expect(document.querySelector(".blocked")!.getAttribute("title")).toBe("等 zhou-mu");
  cleanup();
  pending.delete("/api/people");
  delete answers["/api/people"];
  ui(<Blocked flag={userWait} />);
  await waitFor(() => expect(document.querySelector(".blocked")!.textContent).toContain("等 zhou-mu"));
  expect(document.querySelector(".blocked")!.querySelector(".role-badge")).toBeNull();
  cleanup();
  calls.length = 0;
  const dropped = flagOf([{ item: null, comment: null, user: "zhou-mu", words: null }], "等 zhou-mu 回答");
  ui(<div><Blocked flag={dropped} /><Waits flag={dropped} /></div>);
  await waitFor(() => expect(document.querySelector(".blocked")!.textContent).toContain("等 zhou-mu 回答"));
  expect(document.querySelector(".blocked")!.querySelector(".role-badge")).toBeNull();
  expect(document.querySelector(".blocked")!.getAttribute("title")).toBe("等 zhou-mu 回答");
  await new Promise((r) => setTimeout(r, 30));
  expect(calls.some((c) => c.path === "/api/people")).toBe(false);
});

// C20 (DESIGN 9.13): /api/people missing: names plain, no badge, no legend, raw waits, plain filter, MoveDialog labels still from /api/users, mention list says why.
test("C20 /api/people fails: board names and waits plain without badges, filter options plain, /people error and no legend, mention list says 读不到成员", async () => {
  delete answers["/api/people"];
  const holder = { user: "周牧", role: "runtime-engineer", role_label: "运行时工程师", agent: null, alive: true, seen: null };
  const wait = flagOf([{ item: null, comment: null, user: "zhou-mu", words: null }]);
  answers["/api/board"] = boardWith([card("T0001", [task("T0001", 2, "design", "doing", { holder, flag: wait })])]);
  answers["/api/issues/B309"] = issueOf([fullTask(task("B309", 1, "design", "done"))]);
  open("/board");
  const lane = await screen.findByRole("region", { name: "T0001" });
  await waitFor(() => expect(lane.querySelector(".blocked")!.textContent).toContain("等 zhou-mu"));
  expect(lane.querySelector(".role-badge")).toBeNull();
  expect(lane.querySelector(".person a")).toBeNull();
  expect(within(lane).getByText("周牧")).toBeTruthy();
  fireEvent.click(screen.getByRole("combobox", { name: "成员" }));
  const option = await waitFor(() => {
    const o = [...document.querySelectorAll('[role="option"]')].find((x) => x.textContent === "周牧");
    expect(o).toBeTruthy();
    return o!;
  });
  expect(option.querySelector(".role-badge")).toBeNull();
  cleanup();
  open("/people");
  expect((await screen.findByRole("alert")).textContent).toContain("没有 /api/people。");
  expect(screen.queryByRole("group", { name: "角色图例" })).toBeNull();
  cleanup();
  open("/issue/B309");
  await screen.findByRole("heading", { name: "交付 309" });
  fireEvent.click(screen.getByRole("tab", { name: /评论/ }));
  const field = await screen.findByLabelText("写评论");
  fireEvent.change(field, { target: { value: "@" } });
  expect(await screen.findByText("读不到成员")).toBeTruthy();
  cleanup();
  pending.add("/api/people");
  open("/issue/B309");
  await screen.findByRole("heading", { name: "交付 309" });
  fireEvent.click(screen.getByRole("tab", { name: /评论/ }));
  const field2 = await screen.findByLabelText("写评论");
  fireEvent.change(field2, { target: { value: "@" } });
  expect(await screen.findByText("正在读取成员")).toBeTruthy();
  pending.delete("/api/people");
});

test("C20 /api/people fails but MoveDialog 交给谁 still has its labels from /api/users", async () => {
  delete answers["/api/people"];
  const t: Task = {
    ...fullTask(task("T0002", 3, "code", "todo")),
    transitions: [{ id: "start", label: "开始", to: "doing", roles: ["runtime-engineer"], needs: ["own"], counts: false, confirm: [], hint: null, refused: null }],
  };
  answers["/api/issues/T0002"] = issueOf([t], { id: "T0002", title: "索引" });
  open("/task/T0002-3");
  fireEvent.click(await screen.findByRole("button", { name: "状态：待办" }));
  fireEvent.click(await screen.findByRole("menuitem", { name: /开始/ }));
  const dialog = await screen.findByRole("dialog");
  fireEvent.click(within(dialog).getByRole("combobox"));
  const option = await screen.findByRole("option", { name: /运行时工程师甲 · 运行时工程师/, hidden: true });
  expect(option.querySelector(".role-badge")!.textContent).toBe("运行时工程师");
});

// C21 (DESIGN 9.13): a new role arrives in the answer and needs no web edit.
test("C21 a new role in data.roles and on a member gets a badge with its label and hash tone and stands in the legend", async () => {
  const fresh = { id: "shiny-new-role", label: "新角色" };
  answers["/api/people"] = { ...all, roles: [...all.roles, roleRow(fresh)], people: [...all.people, member("new-b", "新人乙", fresh)] };
  open("/people");
  const row = await screen.findByRole("listitem", { name: "新人乙" });
  const badge = row.querySelector(".role-badge")!;
  expect(badge.textContent).toBe("新角色");
  expect(badge.className).toBe(`role-badge tone-${toneOf("shiny-new-role")}`);
  const legend = screen.getByRole("group", { name: "角色图例" });
  const link = within(legend).getByRole("link", { name: "新角色" });
  expect(link.getAttribute("href")).toBe("/role/shiny-new-role");
  expect(link.querySelector(".role-badge")!.className).toBe(badge.className);
});

// C22 (DESIGN 9.13): accessibility and layout: the CSS text carries both schemes, wrapping and the wider team column.
test("C22 styles.css: both colour schemes' tones, badge in ink, wrapping .member-name and .person, wider .team column and the legend", () => {
  const light = ["#0072B2", "#E69F00", "#009E73", "#CC79A7", "#56B4E9", "#D55E00", "#000000", "#8B949E"];
  const dark = ["#3B93E6", "#F2AE3C", "#2FCB96", "#E08FBF", "#7CD0F7", "#F07A44", "#E6EDF3", "#9AA5B8"];
  for (const [i, hex] of light.entries()) expect(css).toContain(`--role-${i}: ${hex};`);
  for (const [i, hex] of dark.entries()) expect(css).toContain(`--role-${i}: ${hex};`);
  const root = css.match(/:root \{[^}]*\}/)![0];
  const darkRoot = css.match(/:root\[data-mantine-color-scheme="dark"\] \{[^}]*\}/)![0];
  expect(root).toContain("--role-0: #0072B2;");
  expect(darkRoot).toContain("--role-0: #3B93E6;");
  expect(css).toMatch(/\.role-badge\s*\{[^}]*display:\s*inline-flex[^}]*color:\s*inherit/);
  expect(css).toMatch(/\.role-badge i\s*\{[^}]*background:\s*var\(--role\)/);
  for (let i = 0; i < 8; i++) expect(css).toContain(`.role-badge.tone-${i} { --role: var(--role-${i}); }`);
  expect(css).toMatch(/\.member-name\s*\{[^}]*flex-wrap:\s*wrap/);
  expect(css).toMatch(/\.person\s*\{[^}]*flex-wrap:\s*wrap[^}]*white-space:\s*normal/);
  expect(css).not.toMatch(/\.person\s*\{[^}]*white-space:\s*nowrap/);
  expect(css).toMatch(/\.team li\s*\{[^}]*minmax\(110px,\s*max-content\)/);
  expect(css).toContain(".role-legend {");
  expect(css).toContain(".role-legend-list {");
  expect(css).toContain(".role-legend a { color: inherit; text-decoration: none; }");
});

// C23 (DESIGN 9.13): no new request: the badge and the legend never fetch; no user wait, nothing of useTeam; a user wait asks /api/people once; pages only GET.
test("C23 the badge and legend fetch nothing; a flag with only text waits asks no /api/people; a user wait asks it once; pages make only GETs", async () => {
  render(<RoleBadge id="runtime-engineer" label="运行时工程师" />);
  ui(<RoleLegend roles={[{ id: "runtime-engineer", label: "运行时工程师" }]} />);
  await new Promise((r) => setTimeout(r, 20));
  expect(calls).toEqual([]);
  cleanup();
  const textWait = flagOf([
    { item: "T0001", comment: null, user: null, words: null },
    { item: null, comment: 2, user: null, words: null },
    { item: null, comment: null, user: null, words: "别的" },
  ]);
  ui(<div><Blocked flag={textWait} /><Waits flag={textWait} /></div>);
  await waitFor(() => expect(document.querySelector(".blocked")!.textContent).toContain("等 T0001"));
  await new Promise((r) => setTimeout(r, 40));
  expect(calls.some((c) => c.path === "/api/people")).toBe(false);
  expect(calls.every((c) => c.method === "GET")).toBe(true);
  cleanup();
  calls.length = 0;
  const userWait = flagOf([{ item: null, comment: null, user: "zhou-mu", words: null }]);
  ui(<div><Blocked flag={userWait} /><Waits flag={userWait} /></div>);
  await waitFor(() => expect(document.querySelectorAll(".role-badge").length).toBeGreaterThan(0));
  expect(calls.filter((c) => c.path === "/api/people")).toHaveLength(1);
  expect(calls.every((c) => c.method === "GET")).toBe(true);
  cleanup();
  calls.length = 0;
  open("/people");
  await screen.findByRole("listitem", { name: "周牧" });
  await waitFor(() => expect(calls.length).toBeGreaterThan(0));
  await new Promise((r) => setTimeout(r, 20));
  expect(calls.every((c) => c.method === "GET")).toBe(true);
  expect([...new Set(calls.map((c) => c.path))].toSorted()).toEqual(["/api/chat/unread", "/api/people"]);
  cleanup();
  calls.length = 0;
  const holder = { user: "周牧", role: "runtime-engineer", role_label: "运行时工程师", agent: null, alive: true, seen: null };
  answers["/api/board"] = boardWith([card("T0001", [task("T0001", 2, "design", "doing", { holder })])]);
  open("/board");
  await screen.findByRole("region", { name: "T0001" });
  await waitFor(() => expect(calls.some((c) => c.path === "/api/people")).toBe(true));
  expect(calls.every((c) => c.method === "GET")).toBe(true);
});

