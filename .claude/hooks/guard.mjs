// PreToolUse hook for Bash and PowerShell (.claude/settings.json): the few rules of .claude/rules without exceptions.
//   1. No cargo or rustc on this workstation; the EC2 box compiles (rules/build-ec2.md).
//   2. The private folder at the root of drive C stays untouched (rules/workflow.md); for the file
//      tools the deny rules in settings.json do this.
//   3. Only the PM, never a subagent, starts, stops or destroys the EC2 box; destroying asks the user.
// Test: node --test .claude/hooks/guard.test.mjs
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";

const PRIVATE = "--BUNNY--";
const SEPARATOR = /&&|\|\||[;|&\n(){}`]|\$\(/;
// Words which may stand before the program of a simple command.
const PREFIX = /^(?:[A-Za-z_]\w*=\S*|sudo|env|time|nohup|exec|command|then|do|else|if|while|until|!|&|\.exe)$/;

// The text of heredocs is data, unless a shell reads it.
function withoutHeredocs(text) {
  return text.replace(/^(.*)<<-?\s*(['"]?)(\w+)\2(.*)\n([\s\S]*?)\n\s*\3[ \t]*$/gm, (all, before, _q, _w, after) =>
    /\b(?:ba|z)?sh\s*(?:-s\s*)?$/.test(before) ? all : before + after,
  );
}

// The programs a command line starts, each with its arguments; quoted text is an argument,
// except for `bash -c '…'` and the like, whose text is read as a command line itself.
export function commands(text) {
  const quoted = [];
  const flat = withoutHeredocs(text)
    .replace(/\\\r?\n/g, " ")
    .replace(/'([^']*)'|"((?:\\.|[^"\\])*)"/g, (_, a, b) => {
      quoted.push(a ?? b);
      return `\u0001${quoted.length - 1}\u0002`;
    });
  const open = (word) => word.replace(/\u0001(\d+)\u0002/g, (_, n) => quoted[n]);
  const found = [];
  for (const part of flat.split(SEPARATOR)) {
    const words = part.trim().split(/\s+/).filter(Boolean);
    while (words.length && PREFIX.test(words[0])) words.shift();
    if (!words.length) continue;
    const args = words.map(open);
    const program = args[0].split(/[\\/]/).pop().replace(/\.exe$/i, "").toLowerCase();
    found.push({ program, args: args.slice(1) });
    const flag = args.findIndex((a, i) => i > 0 && /^-(?:\w*c|Command)$/i.test(a));
    if (/^(?:(?:ba|z)?sh|pwsh|powershell)$/.test(program) && flag > 0) {
      found.push(...commands(args.slice(flag + 1).join(" ")));
    }
    if (program === "eval") found.push(...commands(args.slice(1).join(" ")));
  }
  return found;
}

// A path to the private folder; a pattern which leaves it out of a scan is what the rule wants.
function touchesPrivate(text) {
  const rest = text.replace(
    /(?:-not\s+-path|!\s+-path|-path|-name|--exclude(?:-dir)?|--glob|-g|--ignore|-Exclude|-notlike|-notmatch|-prune)[\s=]+(['"]?)\S*--BUNNY--\S*\1/gi,
    " ",
  );
  return new RegExp(`(?:^|[\\s'"=(]|[\\\\/])${PRIVATE}`, "i").test(rest);
}

export function decide(input) {
  const text = input.tool_input?.command;
  if (typeof text !== "string") return null;
  const found = commands(text);
  const messageOnly = found.every(({ program }) => ["git", "echo", "printf"].includes(program));
  if (!messageOnly && touchesPrivate(withoutHeredocs(text))) {
    return ["deny", "This folder is private: never list, size, read or delete it. Leave it out of scans with -not -path '*--BUNNY--*' (.claude/rules/workflow.md)."];
  }
  for (const { program, args: rest } of found) {
    if (["cargo", "rustc", "rustdoc"].includes(program)) {
      return ["deny", "No local builds: run this on the EC2 box with ec2.sh or box.sh run (skill ec2). If the box is down, stop and report it."];
    }
    const box = program === "box.sh" ? rest[0] : rest[0]?.endsWith("box.sh") && /^(?:ba)?sh$/.test(program) ? rest[1] : null;
    if (box && ["up", "down", "destroy"].includes(box)) {
      if (input.agent_id) return ["deny", `Only the PM runs box.sh ${box}. Report to the PM instead.`];
      if (box === "destroy") return ["ask", "This terminates the EC2 box with its disk, tools, Oracle containers and target dirs."];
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
