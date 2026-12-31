import { useMutation, useQueryClient } from "@tanstack/react-query";
import { ApiError } from "./client";
import type { Head } from "./types";

/** What the user can change on the screens (DESIGN.md 7.1 and 9, slice B-3). The server judges each; a screen knows no rule. */
export type Change =
  | { what: "move"; task: string; transition: string; user?: string; why?: string; text?: string }
  | { what: "comment"; item: string; text: string }
  | { what: "goal"; sprint: string; goal: string }
  | { what: "choose" | "remove"; sprint: string; issue: string; why?: string }
  | { what: "start"; sprint: string }
  | { what: "end"; sprint: string; reached: boolean; why?: string };

function request(c: Change): [method: string, path: string, body: unknown] {
  switch (c.what) {
    case "move":
      return ["POST", `/api/tasks/${c.task}/move`, { transition: c.transition, user: c.user, why: c.why, what: c.text }];
    case "comment":
      return ["POST", `/api/items/${c.item}/comments`, { text: c.text }];
    case "goal":
      return ["PATCH", `/api/sprints/${c.sprint}`, { goal: c.goal }];
    case "choose":
    case "remove":
      return ["POST", `/api/sprints/${c.sprint}/${c.what}`, { issue: c.issue, why: c.why }];
    case "start":
      return ["POST", `/api/sprints/${c.sprint}/start`, {}];
    case "end":
      return ["POST", `/api/sprints/${c.sprint}/end`, { reached: c.reached, why: c.why }];
  }
}

async function send(c: Change, key: string) {
  const [method, path, body] = request(c);
  let answer: Response;
  try {
    // The header is what tells the server that the page, and so the user, asks (2.4).
    answer = await fetch(path, { method, headers: { "Content-Type": "application/json", "X-PM-Request": "1", "Idempotency-Key": key }, body: JSON.stringify(body) });
  } catch {
    throw new ApiError(0, "服务没有回应，不知道有没有改。请再试一次，不会改两遍。");
  }
  const said = await answer.json().catch(() => null);
  if (!answer.ok) throw new ApiError(answer.status, [said?.message ?? `服务回答 ${answer.status}`, ...(said?.details ?? [])].join("\n"));
  return said;
}

/** One change. `key` stays the same for a second try of the same change, so it is not done twice. */
export function useChange(done?: () => void) {
  const client = useQueryClient();
  return useMutation({
    mutationFn: ({ change, key }: { change: Change; key: string }) => send(change, key),
    onSuccess: async () => {
      await client.invalidateQueries();
      done?.();
    },
  });
}

export const newKey = () => crypto.randomUUID();
export const canWrite = (head: Head) => head.mode === "service";
