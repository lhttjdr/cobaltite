// PreToolUse hook for Bash: only the PM's own session registers as the PM, never a subagent (DESIGN.md, 2.4).
// A subagent has `agent_id` in the input of the hook. A trial with a service of its own (--server) is no matter of the PM.
// It stops a mistake, not intent: what a script in a file does is not seen.
// Test: node --test tools/pm/hooks/pm-hello.test.mjs
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { commands } from "../../../.claude/hooks/guard.mjs";

const REAL = /^(?:127\.0\.0\.1|localhost):8766$/;
// Programs whose arguments are only words.
const WORDS = new Set(["git", "echo", "printf", "grep", "rg", "cat", "sed", "awk", "ls"]);
const name = (word) => word.split("/").pop();

// Does it register at the service which is in use? `words`: a program with its arguments, also behind timeout, env, mise.
function registers(words) {
  const pm = words.findIndex((w) => ["pm", "pm-cli"].includes(name(w)));
  if (pm < 0) return false;
  let server = "127.0.0.1:8766";
  const rest = [];
  for (let i = pm + 1; i < words.length; i++) {
    const [, option, value] = words[i].match(/^(--server)(?:=(.*))?$/) ?? [];
    if (option) server = value ?? words[++i] ?? "";
    else if (["-t", "--patience", "--key"].includes(words[i])) i++;
    else if (!words[i].startsWith("-")) rest.push(words[i]);
  }
  return rest[0] === "hello" && REAL.test(server);
}

export function decide(input) {
  const text = input.tool_input?.command;
  if (typeof text !== "string" || !input.agent_id) return null;
  for (const { program, args } of commands(text)) {
    if (WORDS.has(program)) continue;
    if (registers([program, ...args]) || args.some((a) => /:8766\/api\/hello\b/.test(a))) {
      return ["deny", "Only the session of the PM registers as the PM. Your token stands in the first line of your brief; when it is void, report to the PM."];
    }
  }
  return null;
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  const answer = decide(JSON.parse(readFileSync(0, "utf8")));
  if (answer) {
    const [permissionDecision, permissionDecisionReason] = answer;
    console.log(JSON.stringify({ hookSpecificOutput: { hookEventName: "PreToolUse", permissionDecision, permissionDecisionReason } }));
  }
}
