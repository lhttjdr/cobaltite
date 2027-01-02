import type { Backlog, Board, Card, Head, Issue, IssueRow, Task, TaskRow, WorkflowAnswer } from "../api/types";

export const head: Head = { change: 7, mode: "mirror", read_at: 1798736000, workflow: 1, workflow_fault: null, roles_fault: null, not_pushed: 1, notices: [] };
const LABEL: Record<string, string> = { study: "调查", design: "设计", code: "实装", unit: "测试" };

export const task = (issue: string, n: number, kind: string, state: "todo" | "doing" | "review" | "done", more: Partial<TaskRow> = {}): TaskRow => ({
  id: `${issue}-${n}`, version: 1, kind: { id: kind, label: LABEL[kind]! }, state, category: state, since: state === "todo" ? null : 1798728800, returned: 0,
  flag: null, holder: null, why_no_holder: null, handed_over_by: null, source: "gates", estimate_h: null, ...more,
});

const blocked = { since: null, reason: null, for: [{ item: "T0001", comment: null, user: null, words: null }], of_issue: true };
export const tasks = [
  task("T0001", 1, "study", "done", { handed_over_by: { id: "task-investigator", label: "调查员" } }),
  task("T0001", 2, "design", "doing", { returned: 2, holder: { user: null, role: "internal-designer", role_label: "设计师", agent: "a1", alive: true, seen: null } }),
  task("T0001", 3, "code", "todo"),
];
const stuck = [task("T0002", 1, "study", "done"), task("T0002", 2, "design", "todo", { flag: blocked })];
const finished = [task("T0003", 1, "study", "done"), task("T0003", 2, "design", "done")];

export const row = (id: string, title: string, list: TaskRow[], more: Partial<IssueRow> = {}): IssueRow => ({
  id, version: 1, type: "software", epic: { id: "mf", label: "Micro Focus" }, title, state: "doing", category: "doing", file_state: "doing", not_pushed: false, priority: "high", points: 60, estimate_h: 2, flag: null,
  delivery: null, came_from: null, tasks: list, notices: [], ...more,
});
const lane = (r: IssueRow): Card => ({ ...r, issue: r.id, kind: null, column: 2, since: null, returned: 0, holder: null, why_no_holder: null, source: "gates" });

const rows = [
  row("T0001", "文件名", tasks),
  row("T0002", "索引文件", stuck, { flag: blocked, epic: { id: "java", label: "Java" }, priority: "medium" }),
  row("T0003", "已做完", finished, { state: "done", category: "done", not_pushed: true, delivery: "B309" }),
];

const STATES = [["todo", "待办"], ["doing", "进行中"], ["review", "评审中"], ["done", "完成"]] as const;
const columns = STATES.map(([id, label], n) => ({ column: n + 1, label, states: [id as string], count: 0, more: 0, waiting_behind: 0 }));

export const board: Board = { head, columns, cards: rows.map(lane), scope: { version: null, sprint: null, why: null, goal: null, from: null, to: null, waiting: 5 } };

export const backlog: Backlog = {
  head,
  sprints: [{ id: "2027-01-01", version: null, state: "running", exists: false, from: 1798761600, to: 1798848000, goal: null, issues: [], hours: 0, done: 0 }],
  backlog: { count: 2, after: null, issues: rows.slice(0, 2), not_pushed: rows.slice(2) },
};

const full = (t: TaskRow): Task => ({
  ...t, worked_h: null, left_out: null,
  events: t.returned ? [{ at: 1798728800, verb: "return", by: null, role: { id: "design-reviewer", label: "设计审查员" }, round: 1, text: "<b>one point</b>", cause: null, fault: null }] : [],
  transitions: [{ id: "submit", label: "提交评审", to: "review", roles: ["internal-designer"], needs: ["own"], counts: false, confirm: [], hint: null, refused: "mirror" }],
});

export const delivery: Issue = {
  ...row("B309", "交付 309", [], { type: "delivery", epic: null, points: null, estimate_h: null }),
  head, labels: [], due: null, pushed: null, long_title: null, worked_h: null, sprint: null, branch: null, worktree: null, references: [], claims: [], comments: [], log: [], without_record: false, surface_notices: [], relevant_notices: [],
  sections: [{ name: "Brief", version: 1, text: "Text <script>alert(1)</script> [a](javascript:alert(1)) ![p](http://x/y.png)" }],
  tasks: tasks.map(full),
  links: [{ kind: "contains", direction: "out", label: "包含", planned: false, issue: "T0003", title: "已做完", state: "done", category: "done" }],
};

export const workflow: WorkflowAnswer = {
  head, text: "", columns: columns.map(({ column, label, states }) => ({ column, label, states })), flags: [], kinds: [], workflows: [],
  states: STATES.map(([id, label], n) => ({ id, label, category: id, column: n + 1 })),
  types: [{ id: "delivery", label: "交付" }], roles: [{ id: "internal-designer", label: "设计师" }],
};

export const chatUnread = { head, total: 0, mentions: 0, channels: [] };
