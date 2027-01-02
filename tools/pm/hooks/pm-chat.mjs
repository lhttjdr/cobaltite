#!/usr/bin/env node
// PostToolUse hook of SendMessage (DESIGN.md, 16.4): writes one JSON file into ~/.cobaltite/pm/chat.
// Never reads a transcript, prints nothing, catches every error and ends with 0.
import { mkdirSync, writeFileSync, renameSync, chmodSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { randomBytes } from "node:crypto";

const LIMIT = 64 * 1024;
const MARK = "\n…（已截断，64 KB）";

function cut(text) {
  const buf = Buffer.from(text, "utf8");
  if (buf.length <= LIMIT) return text;
  let end = LIMIT;
  while (end > 0 && (buf[end] & 0xc0) === 0x80) end -= 1;
  return buf.subarray(0, end).toString("utf8") + MARK;
}

async function main() {
  let raw = "";
  process.stdin.setEncoding("utf8");
  for await (const chunk of process.stdin) raw += chunk;
  let data;
  try { data = JSON.parse(raw); } catch { return; }
  if (!data || typeof data !== "object") return;
  const input = data.tool_input && typeof data.tool_input === "object" ? data.tool_input : {};
  if (typeof input.message !== "string") return;
  const folder = join(homedir(), ".cobaltite", "pm", "chat");
  mkdirSync(folder, { recursive: true, mode: 0o700 });
  try { chmodSync(folder, 0o700); } catch {}
  const at = Math.floor(Date.now() / 1000);
  const rec = {
    at,
    tool_use_id: typeof data.tool_use_id === "string" ? data.tool_use_id : null,
    agent_id: typeof data.agent_id === "string" ? data.agent_id : null,
    session_id: typeof data.session_id === "string" ? data.session_id : null,
    to: typeof input.to === "string" ? input.to : null,
    message: cut(input.message),
  };
  const name = `${String(Date.now()).padStart(15, "0")}-${process.pid}-${randomBytes(4).toString("hex")}`;
  const tmp = join(folder, `${name}.tmp`);
  const final = join(folder, `${name}.json`);
  writeFileSync(tmp, JSON.stringify(rec), { mode: 0o600 });
  try { chmodSync(tmp, 0o600); } catch {}
  renameSync(tmp, final);
}

main().catch(() => {}).finally(() => process.exit(0));
