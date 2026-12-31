import { expect, test } from "vitest";
import { wholeBacklog } from "../api/client";
import { head, row } from "./fixture";

test("the backlog comes in one answer, and in more only when the server cuts it", async () => {
  const asked: string[] = [];
  let cut = false;
  globalThis.fetch = (async (path: string) => {
    asked.push(path);
    const last = path.includes("after=");
    const a = { head, sprints: [], backlog: { count: 2, after: last || !cut ? null : "T0001", issues: [row(last ? "T0002" : "T0001", "x", [])], not_pushed: [] } };
    return { ok: true, status: 200, json: async () => a } as Response;
  }) as typeof fetch;
  await wholeBacklog();
  expect(asked).toEqual(["/api/backlog?most=1000"]);
  cut = true;
  expect((await wholeBacklog()).backlog.issues.map((i) => i.id)).toEqual(["T0001", "T0002"]);
  expect(asked.at(-1)).toBe("/api/backlog?most=1000&after=T0001");
});
