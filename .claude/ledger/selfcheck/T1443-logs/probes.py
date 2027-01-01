#!/usr/bin/env python3
"""Reads the raw outputs of probes 5-6 (claude 2.1.358, 2027-01-02) and prints the measured fields used by DESIGN 17.5/17.6.
Run: python3 probes.py > probes.log   (the raw files were in /tmp/T1443/probe: p5b.out, p6.out, hook5.log, hook6.log)
"""
import json, os, glob, sys
D = "/tmp/T1443/probe"
def lines(p):
    return [json.loads(l) for l in open(p) if l.startswith("{")]
def summary(name, out, hook, uuid):
    ls = lines(out)
    init = next(x for x in ls if x.get("type") == "system" and x.get("subtype") == "init")
    res = [x for x in ls if x.get("type") == "result"][-1]
    print(f"== {name}")
    print("claude version:", init.get("claude_code_version"), "| init permissionMode:", init.get("permissionMode"))
    print("init session_id:", init.get("session_id"), "| requested:", uuid)
    print("agents:", init.get("agents"))
    print("result:", {k: res.get(k) for k in ("type", "subtype", "is_error", "session_id", "num_turns", "total_cost_usd")})
    print("modelUsage models:", list(res.get("modelUsage", {}).keys()), "| permission_denials:", res.get("permission_denials"))
    h = open(hook).read().strip().split("\n")
    inp = json.loads(h[0].split(" ", 1)[1])
    print("hook input fields:", {k: inp.get(k) for k in ("agent_type", "agent_id", "session_id", "cwd", "permission_mode", "hook_event_name", "tool_name")})
    print("hook tool_input.command:", inp.get("tool_input", {}).get("command"))
    print("hook env:", h[1] if len(h) > 1 else "")
    tr = f"/home/demo/.claude/projects/-tmp-T1443-probe/{uuid}.jsonl"
    print("transcript:", tr, "| mode:", oct(os.stat(tr).st_mode & 0o777) if os.path.exists(tr) else "missing")
    if os.path.exists(tr):
        for l in open(tr):
            x = json.loads(l)
            if x.get("type") == "user" and isinstance(x.get("message", {}).get("content"), str):
                print("first user line content:", x["message"]["content"])
                break
u5 = open(f"{D}/p5b.uuid").read().strip()
summary("probe 5: --agent probe-agent --session-id", f"{D}/p5b.out", f"{D}/hook5.log", u5)
summary("probe 6: --agent probe-agent --resume", f"{D}/p6.out", f"{D}/hook6.log", "9125dfff-8343-4545-81a6-9a9be0d69d00")
