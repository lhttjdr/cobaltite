import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { decide, MATCHER } from "./pm-hello.mjs";

const PM = "/home/demo/Workspaces/koopa-rs/tools/pm/pm";
const sub = { agent_id: "a1", agent_type: "runtime-engineer" };
const bash = (command, extra = sub) => decide({ tool_name: "Bash", tool_input: { command }, ...extra })?.[0] ?? null;
const REGISTER = [
  `${PM} hello pm`,
  `${PM} hello pm --take-over`,
  `cd /tmp && ${PM} --json hello pm`,
  `T=$(${PM} hello pm | tail -1)`,
  `sh ${PM} hello pm`,
  `bash -c '${PM} hello pm'`,
  `timeout 20 ${PM} -t R0001.x hello pm`,
  "~/.cobaltite/pm/bin/pm --server 127.0.0.1:8766 hello pm",
  `${PM} --server=localhost:8766 hello pm`,
  "curl -X POST http://127.0.0.1:8766/api/hello",
  `PM=${PM}; $PM hello pm`,
  `PM=${PM}\n"$PM" hello pm --take-over`,
  `env A=1 ${PM} hello pm`,
  "echo x | xargs pm hello pm",
  "some-copy hello pm",
  `${PM} hello --take-over pm`,
  `${PM} hello --json pm`,
  `${PM} hello -t R0001.x --patience 3 pm`,
];

test("each tool which runs commands is meant", () => {
  for (const tool of ["Bash", "PowerShell", "Monitor"]) {
    assert.match(tool, new RegExp(`^(?:${MATCHER})$`));
    assert.equal(decide({ tool_name: tool, tool_input: { command: "$PM hello pm" }, ...sub })?.[0], "deny");
  }
});

test("a subagent does not register as the PM", () => {
  for (const c of REGISTER) assert.equal(bash(c), "deny", c);
});

test("the session of the PM does", () => {
  for (const c of REGISTER) assert.equal(bash(c, { agent_type: "pm" }), null, c);
});

test("everything else passes", () => {
  for (const c of [
    `${PM} -t R0002.x start`,
    `${PM} -t R0002.x log "hello pm"`,
    `${PM} -t R0002.x comment T0001 hello`,
    `${PM} --server 127.0.0.1:8799 hello pm`,
    "grep -rn 'pm hello' tools",
    "git commit -m 'pm hello pm'",
    "echo pm hello pm",
    "curl http://127.0.0.1:8766/api/health",
    "cat > notes.txt <<'E'\npm hello pm\nE",
  ]) assert.equal(bash(c), null, c);
});

test("as the program is called", () => {
  const run = (extra) => spawnSync("node", [fileURLToPath(new URL("./pm-hello.mjs", import.meta.url))], { input: JSON.stringify({ tool_input: { command: `${PM} hello pm` }, ...extra }), encoding: "utf8" });
  assert.equal(JSON.parse(run(sub).stdout).hookSpecificOutput.permissionDecision, "deny");
  assert.deepEqual([run({}).stdout, run({}).status], ["", 0]);
});
