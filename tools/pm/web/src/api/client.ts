import { keepPreviousData, useQuery } from "@tanstack/react-query";
import type { Ages, Burn, Estimates, Load, Path, Returns, Wbs } from "./charts";
import type { Cost, Pool, Times } from "./more";
import type { Backlog, Board, Issue, WorkflowAnswer } from "./types";

/** The version of an item, and the field which somebody changed meanwhile. */
export type Current = { version: number; state?: string; goal?: string | null; name?: string };

export class ApiError extends Error {
  constructor(
    public status: number,
    message: string,
    /** Of a refusal because of an old version: what is there now. */
    public current: Current | null = null,
  ) {
    super(message);
  }
}

export async function get<T>(path: string): Promise<T> {
  let answer: Response;
  try {
    answer = await fetch(path);
  } catch {
    throw new ApiError(0, "服务没有回应");
  }
  const body = await answer.json().catch(() => null);
  if (!answer.ok || !body) throw new ApiError(answer.status, body?.message ?? `服务回答 ${answer.status}`);
  return body as T;
}

/** The filters of the screen need the whole backlog: one answer has it, and more come only beyond a thousand issues. */
export async function wholeBacklog(): Promise<Backlog> {
  const whole = "/api/backlog?most=1000";
  const first = await get<Backlog>(whole);
  let { after } = first.backlog;
  const issues = [...first.backlog.issues];
  while (after) {
    const next: Backlog = await get<Backlog>(`${whole}&after=${encodeURIComponent(after)}`);
    issues.push(...next.backlog.issues);
    after = next.backlog.after === after ? null : next.backlog.after;
  }
  return { ...first, backlog: { ...first.backlog, after: null, issues } };
}

/** Asked again every 5 seconds until the events of DESIGN.md 7.5 are there; an equal answer draws nothing anew. */
export const live = <T,>(key: string, queryFn: () => Promise<T>) => ({
  queryKey: [key],
  queryFn,
  refetchInterval: 5000,
  retry: (n: number, e: Error) => n < 2 && !(e instanceof ApiError && e.status === 404),
});

export const BOARD = "/api/board?sprint=running&show=issues";
export const useBoard = () => useQuery(live(BOARD, () => get<Board>(BOARD)));
/** All issues in work, also those outside of the running Sprint: the first page says who works, not who works for the Sprint. */
const ALL = "/api/board?sprint=all&show=issues";
export const useWholeBoard = () => useQuery(live(ALL, () => get<Board>(ALL)));
export const useBacklog = () => useQuery(live("/api/backlog", wholeBacklog));
export const useWorkflow = () => useQuery(live("/api/workflow", () => get<WorkflowAnswer>("/api/workflow")));
export const useIssue = (id: string, enabled = true) => {
  const path = `/api/issues/${encodeURIComponent(id)}`;
  return useQuery({ ...live(path, () => get<Issue>(path)), enabled });
};

/** GET /api/users. The types of the server do not have it yet. */
export type User = {
  id: string; name: string; role: string | null; role_agent?: string | null; role_builtin?: boolean;
  /** The role label beside the role id in the answer: `role_label` from /api/users, `roleLabel` set by teamOf from /api/people. */
  role_label?: string | null; roleLabel?: string | null;
  free: boolean; active?: number; kind?: "human" | "agent" | "system";
  /** `waiting`: the own task is under review. Left out where only the ledger is read. */
  state?: "free" | "working" | "waiting" | "retired"; task?: string | null;
};
export const useUsers = () => useQuery({ ...live("/api/users", () => get<{ users: User[] }>("/api/users")), refetchInterval: false });

export const usePool = () => useQuery(live("/api/pool", () => get<Pool>("/api/pool")));
export const useCost = (day?: string) => {
  const path = day ? `/api/cost?day=${encodeURIComponent(day)}` : "/api/cost";
  return useQuery({ ...live(path, () => get<Cost>(path)), refetchInterval: 30_000, placeholderData: keepPreviousData });
};
export const useTimes = () => useQuery(live("/api/time", () => get<Times>("/api/time")));
/** The past of the ledger: it changes by the hour. */
export const useBurn = () => useQuery({ ...live("/api/burn", () => get<Burn>("/api/burn")), refetchInterval: 60_000 });
export const useAges = () => useQuery({ ...live("/api/ages", () => get<Ages>("/api/ages")), refetchInterval: 60_000 });
export const useReturns = () => useQuery({ ...live("/api/returns", () => get<Returns>("/api/returns")), refetchInterval: 60_000 });
export const useEstimates = () => useQuery({ ...live("/api/estimates", () => get<Estimates>("/api/estimates")), refetchInterval: 60_000 });
export const useLoad = () => useQuery({ ...live("/api/load", () => get<Load>("/api/load")), refetchInterval: 30_000 });
export const usePath = () => useQuery({ ...live("/api/path", () => get<Path>("/api/path")), refetchInterval: 60_000 });
export const useWbs = () => useQuery({ ...live("/api/wbs", () => get<Wbs>("/api/wbs")), refetchInterval: 60_000 });
