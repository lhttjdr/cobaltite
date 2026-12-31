// Hook of Claude Code: writes the last message of an agent into a file of ~/.cobaltite/pm/reports, where the PM service takes it up
// (DESIGN.md, 4.9). For PostToolUse of SubagentHandback, which has the report as it was delivered, and for SubagentStop, which has the
// last words of an agent. It asks nobody, prints nothing, opens no transcript, and always ends with 0: no agent waits for it.
// Without `agent_id` it is the session of the PM or of the user: nothing is written.
// Test: node --test tools/pm/hooks/pm-report.test.mjs
import { randomBytes } from "node:crypto";
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const MOST = 1 << 20;
const CUT = "\n\n[The report is longer than 1 MB: only its beginning was kept.]\n";

// At most 1 MB, never within a letter.
export function short(text) {
  const bytes = Buffer.from(text, "utf8");
  if (bytes.length <= MOST) return text;
  let end = MOST - Buffer.byteLength(CUT);
  while ((bytes[end] & 0xc0) === 0x80) end--;
  return bytes.toString("utf8", 0, end) + CUT;
}

export function told(input, time) {
  const event = input.hook_event_name;
  let text;
  if (event === "SubagentStop") text = input.last_assistant_message;
  // PreToolUse: only if a trial shows that the other does not come for a call which ends its agent.
  else if (/^P(?:ost|re)ToolUse$/.test(event) && input.tool_name === "SubagentHandback") text = input.tool_input?.message;
  if (typeof input.agent_id !== "string" || !input.agent_id || typeof text !== "string" || !text.trim()) return null;
  return { event, time, agent_id: input.agent_id, agent_type: input.agent_type ?? "", tool_use_id: input.tool_use_id ?? null, text: short(text) };
}

export function keep(input, folder, time) {
  const one = told(input, time);
  if (!one) return;
  mkdirSync(folder, { recursive: true, mode: 0o700 });
  // The names stand in the order of the times. Complete at once: another name first.
  const name = `${String(time).padStart(15, "0")}-${randomBytes(4).toString("hex")}.json`;
  const half = join(folder, `.new-${name}`);
  try {
    writeFileSync(half, JSON.stringify(one), { mode: 0o600, flag: "wx" });
    renameSync(half, join(folder, name));
  } catch (error) {
    rmSync(half, { force: true });
    throw error;
  }
}

if (import.meta.url === pathToFileURL(process.argv[1] ?? "").href) {
  try {
    keep(JSON.parse(readFileSync(0, "utf8")), join(homedir(), ".cobaltite/pm/reports"), Date.now());
  } catch {
    // `pm wake` says NO-REPORT.
  }
  process.exitCode = 0;
}
