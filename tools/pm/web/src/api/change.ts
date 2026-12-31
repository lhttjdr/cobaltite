import { useMutation, useQueryClient } from "@tanstack/react-query";
import { ApiError } from "./client";
import { type Said, showAtOnce } from "./shown";
import type { Head } from "./types";

/** What the user can change on the screens (DESIGN.md 7.1 and 9, slice B-3). The server judges each; a screen knows no rule. */
export type Change =
  /** `to` and `counts` are those of the transition, for the screen alone. */
  | { what: "move"; task: string; transition: string; to: string; counts: boolean; user?: string; why?: string; text?: string; commit?: string; confirm?: string[]; version?: number }
  /** 受阻 at an issue or a task: why, and for whom or what it waits. */
  | { what: "flag"; item: string; why: string; for?: string }
  | { what: "unflag"; item: string; why?: string }
  | { what: "comment"; item: string; text: string }
  | { what: "goal"; sprint: string; goal: string; version?: number }
  | { what: "choose" | "remove"; sprint: string; issue: string; why?: string; version?: number }
  | { what: "start"; sprint: string; version?: number }
  | { what: "end"; sprint: string; reached: boolean; why?: string; version?: number }
  /** The list of the members (2.1): each change with its reason. */
  | ({ what: "person_add"; id: string; why: string } & Entry)
  | ({ what: "person_set"; id: string; why: string; version?: number } & Entry)
  | { what: "person_retire" | "person_activate"; id: string; why: string; version?: number };
type Entry = { name: string; role: string; good_at: string[] };

/** The version which was read. An item without a row, such as a sprint which nobody planned yet, has none, and nothing is compared. */
export const versionOf = (item: { version?: number | null } | undefined) => item?.version ?? undefined;

function request(c: Change): [method: string, path: string, body: unknown] {
  switch (c.what) {
    case "move":
      return ["POST", `/api/tasks/${c.task}/move`, { transition: c.transition, user: c.user, why: c.why, what: c.text, commit: c.commit, confirm: c.confirm, version: c.version }];
    case "flag":
      return ["POST", `/api/items/${c.item}/flag`, { why: c.why, for: c.for }];
    case "unflag":
      return ["POST", `/api/items/${c.item}/unflag`, { why: c.why }];
    case "comment":
      return ["POST", `/api/items/${c.item}/comments`, { text: c.text }];
    case "goal":
      return ["PATCH", `/api/sprints/${c.sprint}`, { goal: c.goal, version: c.version }];
    case "choose":
    case "remove":
      return ["POST", `/api/sprints/${c.sprint}/${c.what}`, { issue: c.issue, why: c.why, version: c.version }];
    case "start":
      return ["POST", `/api/sprints/${c.sprint}/start`, { version: c.version }];
    case "end":
      return ["POST", `/api/sprints/${c.sprint}/end`, { reached: c.reached, why: c.why, version: c.version }];
    case "person_add":
      return ["POST", "/api/people", { id: c.id, name: c.name, role: c.role, good_at: c.good_at, why: c.why }];
    case "person_set":
      return ["PATCH", `/api/people/${c.id}`, { name: c.name, role: c.role, good_at: c.good_at, why: c.why, version: c.version }];
    case "person_retire":
    case "person_activate":
      return ["POST", `/api/people/${c.id}/${c.what.slice(7)}`, { why: c.why, version: c.version }];
  }
}

async function send(c: Change, key: string): Promise<Said> {
  const [method, path, body] = request(c);
  let answer: Response;
  try {
    // The header is what tells the server that the page, and so the user, asks (2.4).
    answer = await fetch(path, { method, headers: { "Content-Type": "application/json", "X-PM-Request": "1", "Idempotency-Key": key }, body: JSON.stringify(body) });
  } catch {
    throw new ApiError(0, "服务没有回应，不知道有没有改。请再试一次，不会改两遍。");
  }
  const said = await answer.json().catch(() => null);
  if (!answer.ok) throw new ApiError(answer.status, [said?.message ?? `服务回答 ${answer.status}`, ...(said?.details ?? [])].join("\n"), said?.error === "version_conflict" ? (said.current ?? null) : null);
  return said;
}

/** One change. `key` stays the same for a second try of the same change, so it is not done twice. */
export function useChange(done?: () => void) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ change, key }: { change: Change; key: string }) => send(change, key),
    // The server said yes: that is shown at once and the dialog closes. The lists are read again behind it, which takes seconds.
    onSuccess: async (said, { change }) => {
      await client.cancelQueries(); // an answer under way is from before the change
      showAtOnce(client, change, said);
      done?.();
      client.invalidateQueries();
    },
    // What was changed meanwhile is shown behind the dialog too.
    onError: (e) => {
      if (e instanceof ApiError && e.current) client.invalidateQueries();
    },
  });
}

export const newKey = () => crypto.randomUUID();
export const canWrite = (head: Head) => head.mode === "service";
