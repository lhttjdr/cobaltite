import { expect, test } from "vitest";
import { wholeBacklog } from "../api/client";
import { head, row } from "./fixture";

test("the parts of the backlog behind the first are read again only after a change", async () => {
  const asked: string[] = [];
  let change = 1;
  globalThis.fetch = (async (path: string) => {
    asked.push(path);
    const last = path.includes("after=");
    const a = { head: { ...head, change }, sprints: [], backlog: { count: 2, after: last ? null : "T0001", issues: [row(last ? "T0002" : "T0001", "x", [])], not_pushed: [] } };
    return { ok: true, status: 200, json: async () => a } as Response;
  }) as typeof fetch;
  const ids = async () => (await wholeBacklog()).backlog.issues.map((i) => i.id);
  expect(await ids()).toEqual(["T0001", "T0002"]);
  expect(await ids()).toEqual(["T0001", "T0002"]);
  expect(asked).toEqual(["/api/backlog", "/api/backlog?after=T0001", "/api/backlog"]);
  change = 2;
  expect(await ids()).toEqual(["T0001", "T0002"]);
  expect(asked).toHaveLength(5);
});
