import { useQuery } from "@tanstack/react-query";
import { get, live } from "./client";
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

/** `GET /api/people`: also those who left. */
export interface People {
  head: Head;
  people: Member[];
  /** In their order; also those without a member. `at_work`: tasks at which somebody of the role works whose name nobody knows. */
  roles: (Named & { at_work: string[] })[];
  /** 大目标, for 擅长. */
  epics: Named[];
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

export const usePeople = () => useQuery(live("/api/people", () => get<People>("/api/people")));
export const useMember = (id: string) => {
  const path = `/api/people/${encodeURIComponent(id)}`;
  return useQuery(live(path, () => get<MemberPage>(path)));
};
