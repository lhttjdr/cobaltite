import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readdirSync, readFileSync, statSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";

const script = new URL("./pm-chat.mjs", import.meta.url).pathname;

function run(home, input) {
  return spawnSync(process.execPath, [script], {
    input,
    env: { ...process.env, HOME: home },
    encoding: "utf8",
  });
}

test("a SendMessage writes one atomic 0600 file in a 0700 folder", () => {
  const home = mkdtempSync(join(tmpdir(), "pm-chat-"));
  const input = JSON.stringify({
    tool_use_id: "toolu_1", agent_id: "a1", session_id: "s1",
    tool_input: { to: "lin-zhou", message: "hello @pm", summary: "not kept" },
    transcript_path: "/tmp/should-not-be-read",
  });
  const out = run(home, input);
  assert.equal(out.status, 0);
  assert.equal(out.stdout, "");
  assert.equal(out.stderr, "");
  const folder = join(home, ".cobaltite", "pm", "chat");
  assert.equal(statSync(folder).mode & 0o777, 0o700);
  const files = readdirSync(folder).filter((f) => f.endsWith(".json"));
  assert.equal(files.length, 1);
  const path = join(folder, files[0]);
  assert.equal(statSync(path).mode & 0o777, 0o600);
  const rec = JSON.parse(readFileSync(path, "utf8"));
  assert.equal(rec.tool_use_id, "toolu_1");
  assert.equal(rec.agent_id, "a1");
  assert.equal(rec.session_id, "s1");
  assert.equal(rec.to, "lin-zhou");
  assert.equal(rec.message, "hello @pm");
  assert.equal("summary" in rec, false);
  assert.equal("transcript" in rec, false);
});

test("text above 64 KB is cut with a line that says so", () => {
  const home = mkdtempSync(join(tmpdir(), "pm-chat-"));
  const input = JSON.stringify({ tool_input: { to: "x", message: "a".repeat(70000) } });
  assert.equal(run(home, input).status, 0);
  const folder = join(home, ".cobaltite", "pm", "chat");
  const files = readdirSync(folder).filter((f) => f.endsWith(".json"));
  const rec = JSON.parse(readFileSync(join(folder, files[0]), "utf8"));
  assert.ok(Buffer.byteLength(rec.message, "utf8") <= 64 * 1024 + 64);
  assert.match(rec.message, /已截断/);
});

test("broken input writes nothing, prints nothing, exits 0", () => {
  const home = mkdtempSync(join(tmpdir(), "pm-chat-"));
  const out = run(home, "{not json");
  assert.equal(out.status, 0);
  assert.equal(out.stdout, "");
  assert.equal(out.stderr, "");
  let files = [];
  try { files = readdirSync(join(home, ".cobaltite", "pm", "chat")); } catch {}
  assert.deepEqual(files, []);
});
