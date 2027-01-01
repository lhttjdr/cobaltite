import type { QueryClient } from "@tanstack/react-query";
import type { Change } from "./change";
import { BOARD, type User } from "./client";
import type { MemberPage, People } from "./people";
import type { Backlog, Board, Flag, Holder, Issue, IssueRow, TaskRow, WorkflowAnswer } from "./types";

/** What the server says when it made a change: the item, and its version now. */
export type Said = { id?: string; version?: number | null } | null;

type Items = { issue: (i: IssueRow) => IssueRow; task: (t: TaskRow) => TaskRow };
const same: Items = { issue: (i) => i, task: (t) => t };

/** Changes issues and tasks wherever they are shown: the board, the backlog and their pages. */
function everywhere(client: QueryClient, { issue, task }: Items) {
  const whole = <T extends { id: string; tasks: TaskRow[] }>(i: T): T => ({ ...(issue(i as unknown as IssueRow) as unknown as T), tasks: i.tasks.map(task) });
  client.setQueryData<Board>([BOARD], (b) => b && { ...b, cards: b.cards.map(whole) });
  client.setQueryData<Backlog>(["/api/backlog"], (b) => {
    if (!b) return b;
    const { issues, not_pushed } = b.backlog;
    return { ...b, sprints: b.sprints.map((s) => ({ ...s, issues: s.issues.map(whole) })), backlog: { ...b.backlog, issues: issues.map(whole), not_pushed: not_pushed.map(whole) } };
  });
  client.setQueriesData<Issue>({ predicate: (q) => String(q.queryKey[0]).startsWith("/api/issues/") }, (i) => i && whole(i));
}

/** What can be done from the new state only the server knows: none of the old transitions is offered until it is read. */
const unread = (t: TaskRow) => ("transitions" in t ? { transitions: [] } : {});

const waitsFor = (words: string | undefined): Flag["for"] => (words ? [{ item: null, comment: null, user: null, words }] : []);

/**
 * Shows at once what the server has just said yes to; what follows from it (the state of the issue, of later tasks) comes with the next answer.
 * The version is that of the answer. Without one none is known, and nothing is compared until it is read again.
 */
export function showAtOnce(client: QueryClient, c: Change, said: Said) {
  const now = Math.floor(Date.now() / 1000);
  const version = said?.version ?? null;
  switch (c.what) {
    case "move": {
      const state = client.getQueryData<WorkflowAnswer>(["/api/workflow"])?.states.find((s) => s.id === c.to);
      if (!state) return;
      const user = client.getQueryData<{ users: User[] }>(["/api/users"])?.users.find((u) => u.id === c.user);
      const holder: Holder | null = user ? { user: user.name, role: user.role ?? "", role_label: "", agent: null, alive: false, seen: null } : null;
      return everywhere(client, {
        ...same,
        task: (t) =>
          t.id === c.task ? { ...t, version, state: state.id, category: state.category, since: now, returned: t.returned + (c.counts ? 1 : 0), holder: holder ?? (state.category === "doing" ? t.holder : null), ...unread(t) } : t,
      });
    }
    case "flag":
    case "unflag": {
      const set: Flag | null = c.what === "flag" ? { since: now, reason: c.why, for: waitsFor(c.for), of_issue: false } : null;
      if (c.item.includes("-")) return everywhere(client, { ...same, task: (t) => (t.id === c.item ? { ...t, version, flag: set, ...unread(t) } : t) });
      const at = set && { ...set, of_issue: true };
      return everywhere(client, {
        issue: (i) => (i.id === c.item ? { ...i, version, flag: at } : i),
        // A task shows the flag of its issue unless it has one of its own.
        task: (t) => (t.id.split("-")[0] === c.item && (!t.flag || t.flag.of_issue) ? { ...t, flag: at, ...unread(t) } : t),
      });
    }
    case "choose":
    case "remove":
      client.setQueryData<Backlog>(["/api/backlog"], (b) => {
        if (!b) return b;
        const found = [...b.sprints.flatMap((s) => s.issues), ...b.backlog.issues].find((i) => i.id === c.issue);
        if (!found) return b;
        const issue = { ...found, version: null };
        const without = (l: IssueRow[]) => l.filter((i) => i.id !== c.issue);
        return {
          ...b,
          sprints: b.sprints.map((s) => ({ ...s, issues: c.what === "choose" && s.id === c.sprint ? [...without(s.issues), issue] : without(s.issues) })),
          backlog: { ...b.backlog, issues: c.what === "remove" ? [issue, ...without(b.backlog.issues)] : without(b.backlog.issues) },
        };
      });
      return;
    case "goal":
    case "start":
      client.setQueryData<Backlog>(
        ["/api/backlog"],
        (b) => b && { ...b, sprints: b.sprints.map((s) => (s.id !== c.sprint ? s : c.what === "goal" ? { ...s, version, exists: true, goal: c.goal } : { ...s, version, exists: true, state: "running" })) },
      );
      return;
    case "person_add":
    case "person_set":
    case "person_retire":
    case "person_activate": {
      const key = ["/api/people"];
      const all = client.getQueryData<People>(key);
      const role = "role" in c ? all?.roles.find((r) => r.id === c.role) : undefined;
      const entry = "role" in c ? { name: c.name, ...(role && { role: { id: role.id, label: role.label } }), good_at: all?.epics.filter((e) => c.good_at.includes(e.id)) ?? [] } : { active: c.what === "person_activate", state: c.what === "person_activate" ? ("free" as const) : ("retired" as const), since: now };
      if (c.what === "person_add") {
        if (all && role) client.setQueryData<People>(key, { ...all, people: [...all.people, { id: c.id, name: c.name, role, good_at: [], active: true, version, state: "free", task: null, kind: null, since: now, sign: null, ...entry, in_file: false }] });
        return;
      }
      client.setQueryData<People>(key, (a) => a && { ...a, people: a.people.map((m) => (m.id === c.id ? { ...m, ...entry, version, in_file: false } : m)) });
      client.setQueryData<MemberPage>([`/api/people/${c.id}`], (a) => a && { ...a, member: { ...a.member, ...entry, version, in_file: false } });
      return;
    }
    case "end":
    case "comment":
      return; // The dialog or the field closes; what is there then only the server knows.
  }
}
