import { useQuery } from "@tanstack/react-query";
import { get, live, type User } from "./client";
import type { Category, Head, Named } from "./types";

/** A member: an entry of people.toml and what he does now (DESIGN.md 2.1, 2.2 and 9.8). */
export interface Member {
  id: string;
  name: string;
  role: Named;
  /** 擅长: 大目标. */
  good_at: Named[];
  active: boolean;
  version: number | null;
  /** Null where only the ledger is read, which names no member. */
  state: "free" | "working" | "waiting" | "retired" | null;
  task: string | null;
  kind: Named | null;
  /** Since when he is in this state. */
  since: number | null;
  /** LOST, RETURNED, STALE, quiet: what the server sees at his agent. */
  sign: string | null;
  /** False: changed here and not yet written into people.toml. */
  in_file: boolean;
}

/** What the agent of a role is, from `.claude/agents/<type>.md` on `main` (DESIGN.md 2.7, 7.10). */
export interface AgentInfo {
  type: string;
  builtin: boolean;
  path: string | null;
  description: string | null;
  /** Null: all tools; empty: no tools. */
  tools: string[] | null;
  /** Null: the model of the session. */
  model: string | null;
  skills: string[];
}

/** A role with its agent and the tasks at which somebody of it works whose name nobody knows. */
export interface RoleRow extends Named {
  agent: AgentInfo;
  at_work: string[];
}

/** `GET /api/people`: also those who left. */
export interface People {
  head: Head;
  people: Member[];
  /** In their order; also those without a member. */
  roles: RoleRow[];
  /** 大目标, for 擅长. */
  epics: Named[];
}

/** `GET /api/roles/<role>`: one role, its agent metadata and its members, free first (7.10). */
export interface RolePage {
  head: Head;
  role: Named;
  agent: AgentInfo;
  at_work: string[];
  members: Member[];
}

/** `GET /api/people/<id>`: the page of a member. A list which the server does not have is null, and says so. */
export interface MemberPage {
  head: Head;
  member: Member;
  /** His tasks and reviews, the newest first. */
  tasks: { task: string; title: string; kind: Named; duty: "author" | "reviewer"; state: string; category: Category; at: number }[] | null;
  record: { tasks: number; returned: number; reviews: number; worked_h: number | null; estimate_h: number | null; tokens: number | null } | null;
  /** Changes of the entry. */
  changes: { at: number; by: string | null; text: string; why: string | null; commit: string | null }[];
  runs: { id: string; began: number; ended: number | null; task: string | null; tokens: number | null; usd: number | null }[] | null;
}

const people = live("/api/people", () => get<People>("/api/people"));
export const usePeople = () => useQuery(people);

/** All who can be named, for the names on the screens and the list at an @: the members, also those who left, and the user himself. */
export function teamOf({ people }: Pick<People, "people">): User[] {
  const members = people.map((m): User => ({ id: m.id, name: m.name, role: m.role.id, roleLabel: m.role.label, kind: "agent", free: m.state === "free", active: Number(m.active), state: m.state ?? undefined, task: m.task }));
  return [...members, { id: "human", name: "用户", role: null, kind: "human", free: false, active: 1 }];
}
/** Names seldom change, so a page with names does not ask for them again and again. */
export const useTeam = () => useQuery({ ...people, select: teamOf, refetchInterval: false, staleTime: 60_000 });
export const useMember = (id: string) => {
  const path = `/api/people/${encodeURIComponent(id)}`;
  return useQuery(live(path, () => get<MemberPage>(path)));
};
export const useRole = (id: string) => {
  const path = `/api/roles/${encodeURIComponent(id)}`;
  return useQuery(live(path, () => get<RolePage>(path)));
};
