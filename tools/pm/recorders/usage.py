#!/usr/bin/env python3
"""usage.py [<projects>] [<folder>]: keeps the token counts, tool uses and times of each agent, before Claude Code deletes
its transcripts (tools/pm/DESIGN.md, 6.4).

Reads <projects>/<this project>*/<session>/subagents/agent-*.jsonl (<projects>: ~/.claude/projects) and writes one file for
each agent, <folder>/<agent id>.jsonl (~/.cobaltite/pm/usage), which stays when the transcript goes. The sessions of the PM
(<session>.jsonl beside those folders, begun with `--agent pm`) are kept as session-<session>.jsonl with the role `pm`; one which
went on from another has a copy of its answers, and each answer is kept only in the first of them. A file has:
  first line   the agent: role, tasks named in its description, from, to, duration_s, finished, totals, and whether the
               counts are complete
  then         one line for each answer: at, id, model, input, output, cache_read, cache_write, tool_uses
A count which the transcript does not show is "unknown", never 0, and so is a total with such a count in it. When lines could
not be read, "complete" is false and the totals are of what could be read. No text of a transcript is kept.

Run it again at any time: only transcripts which changed are read. Transcripts have no documented form.
"""
import json
import os
import re
import sys
from collections import defaultdict
from datetime import datetime
from pathlib import Path

PROJECT = "-home-demo-Workspaces-koopa-rs"
COUNTS = {"input": "input_tokens", "output": "output_tokens", "cache_read": "cache_read_input_tokens", "cache_write": "cache_creation_input_tokens"}
UNKNOWN = "unknown"


def number(value):
    return value if isinstance(value, int) and not isinstance(value, bool) and value >= 0 else UNKNOWN


def total(values):
    values = list(values)
    return UNKNOWN if not values or UNKNOWN in values else sum(values)


def seconds(at):
    return datetime.fromisoformat(at.replace("Z", "+00:00")).timestamp()


def read(paths):
    """The answers by their id, first and last time, and the lines which could not be read. An agent which went on in
    another session has a copy of its transcript there: the answers of all copies are put together."""
    answers, tools, times, bad = {}, defaultdict(set), [], 0
    for path in paths:
        unreadable = 0
        with open(path, "rb") as lines:
            for line in lines:
                # Only questions and answers count: other lines carry the times of older messages.
                if not line.strip() or (line.startswith(b"{") and line.rstrip().endswith(b"}")
                                        and b'"type":"assistant"' not in line and b'"type":"user"' not in line):
                    continue
                try:
                    entry = json.loads(line)
                    if entry.get("type") not in ("assistant", "user"):
                        continue
                    at = entry["timestamp"]
                    seconds(at)
                    if entry["type"] == "assistant":
                        message = entry["message"]
                        name, usage = message["id"], message.get("usage") or {}
                        if not isinstance(name, str):
                            raise TypeError("id")
                        blocks = message.get("content")
                        blocks = blocks if isinstance(blocks, list) else []
                        uses = {b.get("id") or f"{entry.get('uuid')}/{n}" for n, b in enumerate(blocks) if b.get("type") == "tool_use"}
                        # One answer stands in several lines, one for each part of it: the last one counts.
                        answers[name] = {"at": at, "id": name, "model": message.get("model") or UNKNOWN,
                                         **{ours: number(usage.get(theirs)) for ours, theirs in COUNTS.items()}}
                        tools[name] |= uses
                    times.append(at)
                except (ValueError, KeyError, TypeError, AttributeError):
                    unreadable += 1
        bad = max(bad, unreadable)
    for name, answer in answers.items():
        answer["tool_uses"] = len(tools[name])
    return sorted(answers.values(), key=lambda a: (seconds(a["at"]), a["id"])), times, bad


def about(paths):
    for path in paths:
        try:
            meta = json.loads(path.with_suffix(".meta.json").read_text())
            return (meta.get("agentType") or UNKNOWN, sorted(set(re.findall(r"\bT\d{4}\b", str(meta.get("description") or "")))),
                    meta.get("finished") is True)
        except (OSError, ValueError, AttributeError):
            pass
    return UNKNOWN, [], UNKNOWN


def is_pm(path):
    """Only a line of the session itself says so; its texts can hold the same words."""
    with open(path, "rb") as lines:
        for line in lines:
            if line.startswith(b'{"type":"agent-setting"'):
                try:
                    return json.loads(line).get("agentSetting") == "pm"
                except ValueError:
                    return False
    return False


def of_the_pm(projects, folder):
    """The oldest first. Which sessions are not his is kept: they are large, and are looked through again only when they changed."""
    note, found, others = folder / "other-sessions.json", [], {}
    try:
        before = json.loads(note.read_text())
    except (OSError, ValueError):
        before = {}
    for path in sorted(projects.glob(f"{PROJECT}*/*.jsonl"), key=lambda p: p.stat().st_mtime_ns):
        now = [path.stat().st_size, path.stat().st_mtime_ns]
        if before.get(str(path)) != now and ((folder / f"session-{path.stem}.jsonl").exists() or is_pm(path)):
            found.append(path)
        else:
            others[str(path)] = now
    part = note.with_suffix(f".{os.getpid()}.part")
    part.write_text(json.dumps(others))
    os.replace(part, note)
    return found


def ids(file):
    try:
        with open(file) as lines:
            next(lines)
            return {json.loads(line)["id"] for line in lines}
    except (OSError, ValueError, KeyError, StopIteration):
        return set()


def state(paths):
    # The meta file too: it tells later that the agent has finished.
    found = []
    for path in paths:
        for file in (path, path.with_suffix(".meta.json")):
            if file.exists():
                stat = file.stat()
                found.append([str(file), stat.st_size, stat.st_mtime_ns])
    return found


def kept(target):
    try:
        with open(target) as lines:
            return json.loads(next(lines))
    except (OSError, ValueError, StopIteration):
        return None


def save(agent, paths, folder, session=False):
    """True when it was written, False when nothing changed; a kept file never loses answers."""
    target, now = folder / f"{agent}.jsonl", state(paths)
    before = kept(target)
    if before and before.get("sources") == now:
        return False
    answers, times, bad = read(paths)
    if session:
        others = set().union(*(ids(f) for f in folder.glob("session-*.jsonl") if f != target))
        answers = [a for a in answers if a["id"] not in others]
        times = [a["at"] for a in answers] or times
    if before and before["answers"] > len(answers):
        return False  # a copy with more in it was deleted
    role, tasks, finished = ("pm", [], UNKNOWN) if session else about(paths)
    start, end = (min(times, key=seconds), max(times, key=seconds)) if times else (UNKNOWN, UNKNOWN)
    head = {"agent": agent, "role": role, "tasks": tasks, "from": start, "to": end,
            "duration_s": round(seconds(end) - seconds(start)) if times else UNKNOWN, "finished": finished, "answers": len(answers),
            **{name: total(a[name] for a in answers) for name in (*COUNTS, "tool_uses")},
            "unreadable_lines": bad, "complete": bool(answers) and not bad and all(a[name] != UNKNOWN for a in answers for name in COUNTS),
            "sources": now}
    part = target.with_suffix(f".{os.getpid()}.part")  # the service and somebody else may run at once
    with open(part, "w") as out:
        for line in (head, *answers):
            out.write(json.dumps(line, ensure_ascii=False) + "\n")
    os.replace(part, target)
    return True


def main(projects=None, folder=None):
    projects = Path(projects or Path.home() / ".claude/projects")
    folder = Path(folder or Path.home() / ".cobaltite/pm/usage")
    os.umask(0o077)
    folder.mkdir(parents=True, exist_ok=True)
    agents = defaultdict(list)
    for path in sorted(projects.glob(f"{PROJECT}*/*/subagents/**/agent-*.jsonl")):
        agents[path.stem.removeprefix("agent-")].append(path)
    sessions = {f"session-{path.stem}": [path] for path in of_the_pm(projects, folder)}
    written, failed = 0, 0
    for agent, paths in [*agents.items(), *sessions.items()]:
        try:
            written += save(agent, paths, folder, agent in sessions)
        except OSError as error:  # deleted meanwhile, or a full disk: the others go on
            failed += 1
            print(f"usage: {agent}: {error}", file=sys.stderr)
    print(f"usage: {len(agents)} agents, {len(sessions)} sessions, {written} written, {failed} failed, in {folder}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
