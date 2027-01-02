import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { chmodSync, existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, statSync, symlinkSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const HOOK = fileURLToPath(new URL("./pm-report.mjs", import.meta.url));
// As the documentation gives the two events (hooks reference, read 2027-01-01).
const common = { session_id: "s1", transcript_path: "/x/s1.jsonl", cwd: "/x", permission_mode: "default", agent_id: "a5cee3df765e500a6", agent_type: "runtime-engineer" };
const HANDBACK = { ...common, hook_event_name: "PostToolUse", tool_name: "SubagentHandback", tool_input: { message: "T1213 review\nTests: 表 41/41" }, tool_response: { success: true }, tool_use_id: "toolu_01" };
const STOP = { ...common, hook_event_name: "SubagentStop", stop_hook_active: false, agent_transcript_path: "/x/subagents/agent-a5.jsonl", last_assistant_message: "It is delivered." };

const home = (t) => {
  const folder = mkdtempSync(join(tmpdir(), "pm-report-"));
  t.after(() => rmSync(folder, { recursive: true, force: true }));
  return folder;
};
const reports = (at) => join(at, ".cobaltite/pm/reports");
const files = (at) => (existsSync(reports(at)) ? readdirSync(reports(at)) : []);
// Whatever it gets: ends with 0, says nothing, and soon.
const run = (at, input) => {
  const begun = Date.now();
  const done = spawnSync("node", [HOOK], { input: typeof input === "string" ? input : JSON.stringify(input), encoding: "utf8", env: { ...process.env, HOME: at } });
  assert.deepEqual([done.status, done.stdout, done.stderr], [0, "", ""]);
  assert.ok(Date.now() - begun < 1000, `${Date.now() - begun} ms`);
};
const kept = (at) => files(at).map((f) => JSON.parse(readFileSync(join(reports(at), f), "utf8")));

test("the two events", (t) => {
  for (const [input, text, id] of [[HANDBACK, HANDBACK.tool_input.message, "toolu_01"], [STOP, "It is delivered.", null], [{ ...HANDBACK, hook_event_name: "PreToolUse" }, HANDBACK.tool_input.message, "toolu_01"]]) {
    const at = home(t);
    const before = Date.now();
    run(at, input);
    const [one, ...more] = kept(at);
    assert.equal(more.length, 0);
    assert.ok(one.time >= before && one.time <= Date.now());
    // These six and no others: no path of a transcript.
    assert.deepEqual(one, { event: input.hook_event_name, time: one.time, agent_id: common.agent_id, agent_type: "runtime-engineer", tool_use_id: id, text });
  }
});

test("only this account reads it", (t) => {
  const at = home(t);
  run(at, HANDBACK);
  assert.equal(statSync(reports(at)).mode & 0o777, 0o700);
  assert.equal(statSync(join(reports(at), files(at)[0])).mode & 0o777, 0o600);
});

test("nothing is written of others", (t) => {
  const at = home(t);
  const { agent_id: _, ...session } = STOP;
  for (const input of [session, { ...STOP, agent_id: "" }, { ...STOP, last_assistant_message: undefined }, { ...STOP, last_assistant_message: " \n" }, { ...HANDBACK, tool_name: "Bash" }, { ...HANDBACK, tool_input: {} }, { ...HANDBACK, tool_input: { message: 7 } }, { ...STOP, hook_event_name: "Stop" }, {}, "", "{ half", "null", "[]"]) run(at, input);
  assert.deepEqual(files(at), []);
});

test("a text above 1 MB is cut, and says so", (t) => {
  const most = 1 << 20;
  for (const [text, whole] of [["a".repeat(most), true], ["a".repeat(most + 1), false], ["表".repeat(most / 2), false], [`a${"表".repeat(most / 2)}`, false], [`ab${"表".repeat(most / 2)}`, false]]) {
    const at = home(t);
    run(at, { ...STOP, last_assistant_message: text });
    const [{ text: got }] = kept(at);
    if (whole) assert.ok(got === text);
    else {
      const [begin, end] = got.split("\n\n[");
      assert.equal(end, "The report is longer than 1 MB: only its beginning was kept.]\n");
      assert.ok(text.startsWith(begin), "not within a letter");
      const size = Buffer.byteLength(got);
      assert.ok(size <= most && size > most - 4, `${size}`);
    }
  }
});

test("a folder which cannot be written, and a full disk", (t) => {
  const file = home(t);
  mkdirSync(join(file, ".cobaltite"));
  writeFileSync(join(file, ".cobaltite/pm"), "");
  run(file, HANDBACK);
  const closed = home(t);
  mkdirSync(reports(closed), { recursive: true });
  chmodSync(reports(closed), 0o500);
  run(closed, HANDBACK);
  chmodSync(reports(closed), 0o700);
  assert.deepEqual(files(closed), []);
  // As when the disk is full: nothing can be made there.
  const full = home(t);
  mkdirSync(join(full, ".cobaltite/pm"), { recursive: true });
  symlinkSync("/dev/full", reports(full));
  run(full, HANDBACK);
});

test("several at once", async (t) => {
  const at = home(t);
  const { spawn } = await import("node:child_process");
  await Promise.all(Array.from({ length: 12 }, (_, n) => new Promise((done) => {
    const one = spawn("node", [HOOK], { env: { ...process.env, HOME: at } });
    one.on("close", done);
    one.stdin.end(JSON.stringify({ ...HANDBACK, tool_input: { message: `report ${n}` } }));
  })));
  assert.deepEqual(kept(at).map((k) => k.text).sort(), Array.from({ length: 12 }, (_, n) => `report ${n}`).sort());
});
