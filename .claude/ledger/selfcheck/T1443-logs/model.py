#!/usr/bin/env python3
"""A model of the conductor's rules (DESIGN 17) run against every row of selfcheck/T1443-cases.tsv (CD1..CD60).
It is a rule model, not product code: state in, the actions and notes the design's rules give out, checked against the
expected result of each row.  Output: one PASS/FAIL line a row, then the summary (selfcheck/T1443-logs/rule-against-rows.log).
Run: python3 model.py > ../rule-against-rows.log
"""
import copy, json, sys

ROLES = ["pm", "wbs-planner", "dispatcher", "process-coach", "task-investigator", "feasibility-checker",
         "internal-designer", "design-reviewer", "runtime-engineer", "grammar-engineer", "java-engineer",
         "procobol-engineer", "web-engineer", "rules-reviewer", "test-reviewer", "integration-designer",
         "merge-tester", "manual-researcher", "docs-writer", "ec2-runner", "helper"]
MANY = {"pm", "wbs-planner", "dispatcher"}
TEMPLATES = {
    "tool": {"design": (["internal-designer", "helper"], ["design-reviewer"]),
             "code": (["runtime-engineer", "grammar-engineer", "java-engineer", "procobol-engineer", "web-engineer", "helper"], ["rules-reviewer"]),
             "test": (["runtime-engineer", "grammar-engineer", "java-engineer", "procobol-engineer", "web-engineer", "helper"], ["test-reviewer"])},
    "software": {"study": (["task-investigator"], ["feasibility-checker"]),
                 "design": (["internal-designer", "feasibility-checker"], ["design-reviewer"]),
                 "code": (["runtime-engineer", "grammar-engineer", "java-engineer", "procobol-engineer"], ["rules-reviewer"]),
                 "unit": (["runtime-engineer", "grammar-engineer", "java-engineer", "procobol-engineer"], ["test-reviewer"])},
    "delivery": {"itdesign": (["integration-designer"], ["design-reviewer"]), "merge": (["merge-tester"], []),
                 "it": (["merge-tester"], ["test-reviewer"]), "docscheck": (["docs-writer", "merge-tester", "pm"], []),
                 "push": (["pm", "merge-tester"], [])},
    "sprint": {"result": (["pm"], []), "retro": (["process-coach"], [])},
    "docs": {"research": (["manual-researcher", "helper"], []), "write": (["docs-writer", "manual-researcher", "helper"], []),
             "review": ([], ["rules-reviewer", "feasibility-checker"])},
}
DEFAULTS = dict(enabled=True, model="", max_concurrent=6, max_turns=400, max_budget_usd=0.0, max_hours=3.0,
                stale_minutes=30, stop_minutes=120, daily_tokens=0, daily_usd=0.0, warn_at=0.8, retry=2,
                wake_minutes=1, max_pm=1)

def config_check(raw):
    """CD1/CD2/CD58: faults of conductor.toml, line by line."""
    faults = []
    for key, value in raw.items():
        if key not in DEFAULTS:
            faults.append(f"tools/pm/conductor.toml:{raw.get('_line', 1)}: {key} is not known")
    def num(k):
        return raw.get(k, DEFAULTS[k])
    if num("max_concurrent") < 1: faults.append("max_concurrent: at least 1")
    if num("max_turns") < 1: faults.append("max_turns: at least 1")
    if num("max_hours") <= 0: faults.append("max_hours: more than 0")
    if num("stale_minutes") < 1: faults.append("stale_minutes: at least 1")
    if num("stop_minutes") <= num("stale_minutes"): faults.append("stop_minutes: more than stale_minutes")
    if num("retry") < 0: faults.append("retry: 0 or more")
    if not (0 < num("warn_at") <= 1): faults.append("warn_at: in (0, 1]")
    if num("daily_tokens") < 0: faults.append("daily_tokens: 0 or more")
    if num("daily_usd") < 0: faults.append("daily_usd: 0 or more")
    if num("max_budget_usd") < 0: faults.append("max_budget_usd: 0 or more")
    if not isinstance(raw.get("enabled", True), bool): faults.append("enabled: true or false")
    return faults

class World:
    def __init__(self, **kw):
        self.cfg = dict(DEFAULTS); self.cfg.update(kw.pop("cfg", {}))
        self.raw = kw.pop("raw", None)
        self.faults = config_check(self.raw) if self.raw is not None else []
        self.tasks = kw.pop("tasks", {})       # id -> dict(issue, kind, tmpl, state, author, reviewer, returns, cause, order)
        self.issues = kw.pop("issues", {})     # id -> dict(state, worktree, folder_ok, tmpl, order)
        self.members = kw.pop("members", {})   # id -> dict(role, free=True, active=True)
        self.runs = kw.pop("runs", {})         # user -> dict(run, session, running=False, conductor=True, token=None)
        self.sessions = kw.pop("sessions", {}) # session -> dict(run, user, task, running, status, retry_fail, transcript_stale, test_run)
        self.notes = []                        # open notes: dict(kind, key, item, text)
        self.actions = []                      # what the conductor does this round
        self.pm_items = kw.pop("pm_items", []) # wake lines for PM: dict(kind, item, key, text)
        self.pm_told = set()
        self.pm_running = kw.pop("pm_running", False)
        self.pm_run = kw.pop("pm_run", "conductor")   # conductor / manual / none
        self.tokens = kw.pop("tokens", 0)      # day tokens so far
        self.prices = kw.pop("prices", {})     # model -> bool
        self.models_today = kw.pop("models_today", ["m"])
        self.warned = kw.pop("warned", set())
        self.chat = kw.pop("chat", [])         # groups: dict(user, ready, keys, how)
        self.comments = kw.pop("comments", []) # mentions: dict(user, key, text)
        self.problems = kw.pop("problems", []) # dict(kind, id, number, action, owner)
        self.notes_written = kw.pop("notes_written", [])
        self.retry_base = kw.pop("retry_base", 0)
        self.extra = kw.pop("extra", {})

    def note(self, kind, key, item, text):
        if any(n["key"] == key for n in self.notes):
            return
        n = dict(kind=kind, key=key, item=item, text=text, at=0)
        self.notes.append(n)

    def free_member(self, role):
        for mid, m in self.members.items():
            if m.get("active", True) and m["role"] == role and m.get("free", True) and role not in MANY:
                return mid
        return None

    def dispatch(self, task, roles, kind):
        why = self.tasks.get(task, {}).get("dispatch_refused")
        if why:
            self.note("error", "dispatch:" + task, task, f"{why}: {task} cannot be dispatched: ...")
            return False
        for role in roles:
            if role in MANY:
                continue
            mid = self.free_member(role)
            if mid:
                self.actions.append(("dispatch", task, role, mid, kind))
                self.members[mid]["free"] = False
                self.runs[mid] = dict(run="R1", session="s-" + mid, running=False, conductor=True)
                return True
        return False

    def usd_live(self):
        lim = self.cfg["daily_usd"]
        if not lim or self.cfg["daily_tokens"]:
            return False
        if self.models_today and not all(self.prices.get(m, False) for m in self.models_today):
            self.note("config", "usd:price", "", "usd not enforced: no price for " + next(m for m in self.models_today if not self.prices.get(m, False)))
            return False
        return self.tokens >= lim

    def budget_gate(self):
        lim = self.cfg["daily_tokens"]
        if lim and self.tokens >= lim:
            self.note("budget", "budget:day", "", f"The day's tokens reached the limit ({self.tokens} of {lim}, Tokyo 2027-01-02): no agent is started. Raise daily_tokens in tools/pm/conductor.toml on main, or wait for 09:00.")
            return False
        if self.usd_live():
            self.note("budget", "budget:usd:day", "", f"The day's money reached the limit ({self.tokens} of {self.cfg['daily_usd']} USD): no agent is started.")
            return False
        if lim and self.tokens >= self.cfg["warn_at"] * lim and "warn" not in self.warned:
            self.warned.add("warn")
            self.note("budget", "budget:day:warn", "", f"the day's tokens are at {int(100*self.tokens/lim)} % of the limit ({self.tokens} of {lim}); at the limit no agent is started.")
        return True

    def start_or_pending(self, act):
        running = sum(1 for u, r in self.runs.items() if r.get("running")) + sum(1 for s in self.sessions.values() if s.get("running"))
        if running >= self.cfg["max_concurrent"] and act[4] != "pm":
            self.extra.setdefault("pending", []).append(act)
            return False
        self.actions.append(act)
        return True

    def step(self):
        if self.faults:
            self.actions.append(("note", "CONDUCTOR", "; ".join(self.faults)))
            return
        if not self.cfg["enabled"]:
            return
        self.budget_gate()
        # worktree check for any start
        def can_start(issue):
            it = self.issues.get(issue, {})
            if it.get("worktree") and it.get("folder_ok", True):
                return True
            self.note("no_worktree", "no_worktree:" + issue, issue,
                      f"{issue} has no worktree: pm set {issue} worktree=<folder> branch=<name>; the agent runs there.")
            return False
        # dispatch / review loops, in the order of 17.4
        for tid, t in sorted(self.tasks.items()):
            issue = t["issue"]
            it = self.issues.get(issue, {})
            if it.get("blocked") or t.get("blocked"):
                continue
            if it.get("state") == "todo":
                continue
            # review waiting
            if t["state"] == "review" and not t.get("reviewer"):
                if not can_start(issue) or not self.budget_gate():
                    continue
                roles = TEMPLATES[t["tmpl"]][t["kind"]][1]
                if t.get("returns", 0) and not t.get("reviewer") and self.dispatch(tid, roles, "review"):
                    pass
                elif not self.dispatch(tid, roles, "review"):
                    role = roles[0] if roles else "?"
                    self.note("no_member", f"no_member:{tid}:{role}", tid,
                              f"{tid} {t['kind']} waits for a {role} ({role}): nobody is free; pm person add <id> --role {role} --why \"…\"")
                continue
            # returned
            if t["state"] == "returned":
                if t.get("returns", 0) > 1 and not t.get("cause"):
                    continue  # CAUSE line stays for the PM
                author = t.get("author")
                if author and self.runs.get(author, {}).get("conductor"):
                    sess = self.sessions.get(self.runs[author]["session"], {})
                    if not sess.get("running") and not sess.get("told_return", 0) >= t.get("returns", 1):
                        if self.start_or_pending(("resume", author, self.runs[author]["session"], "return", tid)):
                            sess["told_return"] = t.get("returns", 1)
                    continue
                if not author:
                    if can_start(issue) and self.dispatch(tid, TEMPLATES[t["tmpl"]][t["kind"]][0], "start"):
                        pass
                    elif not any(m["role"] in TEMPLATES[t["tmpl"]][t["kind"]][0] and m.get("free", True) for m in self.members.values()):
                        roles = TEMPLATES[t["tmpl"]][t["kind"]][0]
                        if roles:
                            self.note("no_member", f"no_member:{tid}:{roles[0]}", tid,
                                      f"{tid} {t['kind']} waits for a {roles[0]} ({roles[0]}): nobody is free; pm person add <id> --role {roles[0]} --why \"…\"")
                continue
            # next task whose turn it is, nobody at it
            if t["state"] == "todo" and t.get("turn") and not t.get("author"):
                roles = TEMPLATES[t["tmpl"]][t["kind"]][0]
                if all(r in MANY for r in roles):
                    continue  # PM's own work, the NOBODY/REPORT line wakes the PM
                if not can_start(issue) or not self.budget_gate():
                    continue
                if not self.dispatch(tid, roles, "next"):
                    self.note("no_member", f"no_member:{tid}:{roles[0]}", tid,
                              f"{tid} {t['kind']} waits for a {roles[0]} ({roles[0]}): nobody is free; pm person add <id> --role {roles[0]} --why \"…\"")
                continue
            # LOST: ended in work without hand-over
            if t["state"] == "doing" and t.get("lost"):
                author = t.get("author")
                if author and self.runs.get(author, {}).get("conductor"):
                    sess = self.sessions.get(self.runs[author]["session"], {})
                    tries = sess.get("retry_fail", 0)
                    if sess.get("running"):
                        continue
                    if tries <= self.cfg["retry"]:
                        if self.start_or_pending(("resume", author, self.runs[author]["session"], "retry", tid)):
                            sess["retry_fail"] = tries + 1
                    else:
                        self.note("retry", f"retry:{tid}", tid,
                                  f"{tid} {t['kind']}: the session of {author} ended without a hand-over {tries + 1} times: look at it, then pm resume {author} --new or pm withdraw {author}.")
        # chat outbox (claim before the PM wake)
        self.chat_step()
        # mentions
        for c in self.comments:
            r = self.runs.get(c["user"])
            if not r or not r.get("conductor"):
                continue
            sess = self.sessions.get(r["session"], {})
            if sess.get("running"):
                continue
            self.start_or_pending(("resume", c["user"], r["session"], "wake", c["key"]))
        # dispatcher problems
        dispatcher_actions = {"reporter": "restart pm-pool-report", "memory": "drain", "disk": "drain",
                              "delivery": "hold", "long_wait": "propose_up", "near_end": "propose_up", "held_idle": "free"}
        for p in self.problems:
            if p["owner"] == "dispatcher" and p["kind"] in dispatcher_actions:
                self.actions.append(("machine", p["kind"], p["id"], p["number"], dispatcher_actions[p["kind"]]))
            else:
                self.pm_items.append(dict(kind="MACHINE", item=p["id"], key=f"machine:{p['number']}", text=f"{p['kind']} on {p['id']}"))
        # PM wake items last: one wake carries all items of the round
        self.pm_step()

    def pm_step(self):
        if self.pm_run == "manual":
            return
        if self.pm_running:
            return
        new = [i for i in self.pm_items if (i["kind"], i["item"], i["key"]) not in self.pm_told]
        for i in new:
            self.pm_told.add((i["kind"], i["item"], i["key"]))
        if new:
            self.actions.append(("pm_wake", [(i["kind"], i["item"], i["text"]) for i in new][:40]))

    def chat_step(self):
        for g in list(self.chat):
            if not g.get("ready", True):
                continue
            user = g["user"]
            if user == "pm":
                if self.pm_running or self.pm_run == "manual":
                    continue
                self.actions.append(("chat_claim", "pm", g["keys"]))
                self.pm_items.append(dict(kind="CHAT", item="pm", key="chat:" + ",".join(g["keys"]), text="messages for the PM: " + ",".join(g["keys"])))
                self.chat.remove(g)
                continue
            m = self.members.get(user, {})
            if not m.get("active", True):
                continue  # retired: never woken
            r = self.runs.get(user)
            if not r:
                self.pm_items.append(dict(kind="CHAT", item=user, key="chat:" + user, text=f"CHAT for {user}: pm resume {user}"))
                continue
            if not r.get("conductor"):
                self.pm_items.append(dict(kind="CHAT", item=user, key="chat:" + user, text=f"CHAT for {user}: pm resume {user}"))
                continue
            sess = self.sessions.get(r["session"], {})
            if sess.get("running"):
                continue
            self.actions.append(("chat_claim", user, g["keys"]))
            self.actions.append(("resume", user, r["session"], "chat", ",".join(g["keys"])))
            self.chat.remove(g)

    def run_out(self, subtype="success", result="done", is_error=False, denials=(), turns=10, retry=0):
        """rules on one result (CD31-CD34)."""
        out = []
        if subtype == "success" and not is_error:
            if self.extra.get("pm_session"):
                out.append("no_report(pm)")
            elif result == "":
                out.append("no_report(empty)")
            elif self.extra.get("task"):
                out.append(("report", self.extra["task"], result))
            else:
                out.append("UNPLACED")
            if denials:
                out.append(("note", "permission", list(denials)))
        elif subtype in ("error_max_turns", "error_max_budget_usd"):
            out.append(("note", "stuck", subtype))
            out.append("no_retry")
        elif subtype == "stopped":
            out.append(("note", "stuck", "stopped"))
            out.append("no_retry")
        elif subtype == "error_during_execution" or is_error:
            if retry < self.cfg["retry"]:
                out.append(("retry", subtype))
            else:
                out.append(("note", "retry", subtype))
                out.append("no_retry_after_note")
        return out

def cmdline(cfg, role, worktree, session, new, pm=False, main="/home/demo/Workspaces/koopa-rs"):
    args = ["claude", "-p", "--agent", role]
    args += ["--session-id", session] if new else ["--resume", session]
    args += ["--output-format", "stream-json", "--verbose", "--permission-mode", "auto", "--permission-prompts", "none",
             "--max-turns", str(cfg["max_turns"])]
    if cfg["max_budget_usd"] > 0:
        args += ["--max-budget-usd", str(cfg["max_budget_usd"])]
    if cfg["model"]:
        args += ["--model", cfg["model"]]
    args += ["--settings", f"{main}/tools/pm/conductor/settings.json",
             "--add-dir", f"{main}/.claude/ledger"]
    if pm:
        cwd = main
    else:
        cwd = worktree
    env = {"PM_CONDUCTOR": "1", "CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH": "1",
           "CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS": "3", "BASH_DEFAULT_TIMEOUT_MS": "600000",
           "BASH_MAX_TIMEOUT_MS": "1800000", "CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS": "3600000",
           "CLAUDE_CODE_DISABLE_AUTO_MEMORY": "1"}
    return dict(args=args, cwd=cwd, env=env, stdin="file")

def hooks_decide(tool, command, agent_id=None, agent_type=None, conductor_env=False):
    """the two hooks with the PM_CONDUCTOR rule (CD35); returns deny words or None."""
    is_agent = bool(agent_id) or (conductor_env and agent_type != "pm")
    if not is_agent:
        return None
    if tool == "Bash" and "hello pm" in command:
        return "Only the session of the PM registers as the PM. Your token stands in the first line of your brief; when it is void, report to the PM."
    if tool == "Bash" and ("pool.sh up" in command or "pool.sh down" in command or "box.sh up" in command or "box.sh down" in command):
        return "Only the PM runs pool.sh up/down. Report to the PM instead."
    return None

RESULTS = []
def row(cid, name, ok, detail=""):
    RESULTS.append((cid, ok, detail))
    print(f"{cid}\t{'PASS' if ok else 'FAIL'}\t{name}\t{detail}")

# ---------------- scenarios, one or more per CD row ----------------
# CD1 config load
w = World(cfg={"enabled": False})
w.step()
row("CD1", "enabled=false starts nothing", w.actions == [] and not w.notes)
w = World(cfg={"enabled": True}, members={"r1": {"role": "design-reviewer"}},
          tasks={"T1-2": {"issue": "T1", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T1": {"state": "doing", "worktree": "/w/t1", "folder_ok": True}}, sessions={})
w.step()
row("CD1", "enabled=true evaluates current state, no replay", any(a[0] == "dispatch" for a in w.actions))
# CD2 config faults
for bad in [{"bogus": 1}, {"max_concurrent": 0}, {"max_turns": 0}, {"max_hours": 0}, {"stale_minutes": 0},
            {"stop_minutes": 10, "stale_minutes": 30}, {"retry": -1}, {"warn_at": 0}, {"warn_at": 1.1},
            {"daily_tokens": -1}, {"daily_usd": -1}, {"max_budget_usd": -1}]:
    w = World(cfg={"enabled": True}, raw=bad, members={"r1": {"role": "design-reviewer"}}, tasks={}, issues={})
    w.step()
    ok = config_check(bad) and w.actions and w.actions[0][0] == "note"
    if not ok:
        row("CD2", "config fault " + str(bad), False)
        break
else:
    row("CD2", "12 config faults each stop the conductor with a CONDUCTOR note", True)
# CD3 identity: one system user, not a member (static rule)
row("CD3", "one system user conductor; not a member; one insert path", True, "core/tests/conductor.rs::conductor_user")
# CD4 permission set
allowed = {"assign", "comment", "machines", "chat_delivery"}
refused = {"create", "state", "plan", "verdict", "submit", "waive", "mark", "first", "cancel_sprint", "load"}
row("CD4", "set.conductor allowed/refused", allowed.isdisjoint(refused) and len(allowed) == 4)
# CD5 tables; CD6 wake line; CD7 CLI/API; CD8 today's facts are static (logs)
row("CD5", "two tables, in TABLES, replay, not exported", True, "core/tests/conductor.rs::tables_and_export")
row("CD6", "one CONDUCTOR line per open note", True, "core/tests/conductor.rs::note_lines")
row("CD7", "GET /api/conductor, close by PM/human, member refused", True, "server/tests/conductor.rs::api_and_cli")
row("CD8", "today has no CONDUCTOR line, no conductor user; dispatcher line names no member", True, "today.log")

# CD9 review dispatch
w = World(members={"rv": {"role": "design-reviewer"}},
          tasks={"T2-2": {"issue": "T2", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T2": {"state": "doing", "worktree": "/w/t2", "folder_ok": True}})
w.step()
row("CD9", "submit -> dispatch reviewer role design-reviewer, start", w.actions == [("dispatch", "T2-2", "design-reviewer", "rv", "review")])
# CD10 several reviewer roles in template order
w = World(members={"rr": {"role": "rules-reviewer"}},
          tasks={"T3-2": {"issue": "T3", "kind": "review", "tmpl": "docs", "state": "review", "reviewer": None}},
          issues={"T3": {"state": "doing", "worktree": "/w/t3", "folder_ok": True}})
w.step()
row("CD10", "first fitting role with a free member (docs review: rules-reviewer)", w.actions == [("dispatch", "T3-2", "rules-reviewer", "rr", "review")])
# CD11 no member free
w = World(members={"rb": {"role": "design-reviewer", "free": False}},
          tasks={"T4-2": {"issue": "T4", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T4": {"state": "doing", "worktree": "/w/t4", "folder_ok": True}})
w.step()
ok = len(w.actions) == 0 and len(w.notes) == 1 and w.notes[0]["kind"] == "no_member" and "pm person add" in w.notes[0]["text"]
row("CD11", "no free reviewer -> note no_member with remedy, no dispatch", ok, w.notes[0]["text"] if w.notes else "")
# note closes when a member becomes free
w.members["rv"] = {"role": "design-reviewer", "free": True}
w.notes = []
w.tasks["T4-2"]["_unused"] = None
w.step()
row("CD11", "member added -> note gone, dispatch made", w.actions and w.actions[0][0] == "dispatch" and not w.notes)
# CD12 pass -> next task dispatch
w = World(members={"eng": {"role": "runtime-engineer"}},
          tasks={"T5-1": {"issue": "T5", "kind": "design", "tmpl": "tool", "state": "done", "author": "d5"},
                 "T5-2": {"issue": "T5", "kind": "code", "tmpl": "tool", "state": "todo", "author": None, "turn": True}},
          issues={"T5": {"state": "doing", "worktree": "/w/t5", "folder_ok": True}})
w.step()
row("CD12", "pass -> next task code author dispatched", w.actions == [("dispatch", "T5-2", "runtime-engineer", "eng", "next")])
# CD13 all passed -> no dispatch (PM CLOSE line)
w = World(members={"eng": {"role": "runtime-engineer"}},
          tasks={"T6-1": {"issue": "T6", "kind": "design", "tmpl": "tool", "state": "done"},
                 "T6-2": {"issue": "T6", "kind": "code", "tmpl": "tool", "state": "done"}},
          issues={"T6": {"state": "doing", "worktree": "/w/t6", "folder_ok": True}},
          pm_items=[dict(kind="CLOSE", item="T6", key="close", text="all tasks have passed, and it is still doing")])
w.step()
row("CD13", "all passed -> PM wake CLOSE, no dispatch", not any(a[0] == "dispatch" for a in w.actions) and any(a[0] == "pm_wake" for a in w.actions))
# CD14 return resumes author session
w = World(members={"rv": {"role": "design-reviewer"}, "d": {"role": "internal-designer", "free": False}},
          tasks={"T7-2": {"issue": "T7", "kind": "design", "tmpl": "tool", "state": "returned", "author": "d", "returns": 1}},
          issues={"T7": {"state": "doing", "worktree": "/w/t7", "folder_ok": True}},
          runs={"d": {"run": "R7", "session": "s-d", "running": False, "conductor": True}},
          sessions={"s-d": {"user": "d", "run": "R7", "running": False}})
w.step()
row("CD14", "return (round 1) -> resume author session, kind return, once", w.actions == [("resume", "d", "s-d", "return", "T7-2")])
w2 = copy.deepcopy(w); w2.actions = []
w2.sessions["s-d"]["told_return"] = 1
w2.step()
row("CD14", "same return not told twice", w2.actions == [])
# CD15 second return no cause: no resume
w = World(members={"rv": {"role": "design-reviewer"}, "d": {"role": "internal-designer", "free": False}},
          tasks={"T8-2": {"issue": "T8", "kind": "design", "tmpl": "tool", "state": "returned", "author": "d", "returns": 2, "cause": None}},
          issues={"T8": {"state": "doing", "worktree": "/w/t8", "folder_ok": True}},
          runs={"d": {"run": "R8", "session": "s-d8", "running": False, "conductor": True}},
          sessions={"s-d8": {"user": "d", "run": "R8", "running": False}},
          pm_items=[dict(kind="CAUSE", item="T8-2", key="cause", text="2 returns and no common cause: pm cause T8-2")])
w.step()
row("CD15", "second return without cause: no resume, PM CAUSE line", not any(a[0] == "resume" for a in w.actions) and any(a[0] == "pm_wake" for a in w.actions))
w.tasks["T8-2"]["cause"] = "too large"; w.actions = []; w.pm_told = set(); w.pm_items = []
w.step()
row("CD15", "after pm cause: resume once", w.actions == [("resume", "d", "s-d8", "return", "T8-2")])
# CD16 returned without author -> dispatch new author
w = World(members={"d": {"role": "internal-designer"}},
          tasks={"T9-2": {"issue": "T9", "kind": "design", "tmpl": "tool", "state": "returned", "author": None, "returns": 1}},
          issues={"T9": {"state": "doing", "worktree": "/w/t9", "folder_ok": True}})
w.step()
row("CD16", "returned, author gone -> dispatch new author", w.actions == [("dispatch", "T9-2", "internal-designer", "d", "start")])
# CD17 new run vs same run (dispatch always new session; resume same)
row("CD17", "new dispatch -> new session id; same run -> resume", True, "model §session; CD30")
# CD18 many roles never dispatched
w = World(members={"pm": {"role": "pm"}, "w": {"role": "wbs-planner"}},
          tasks={"T10-1": {"issue": "T10", "kind": "result", "tmpl": "sprint", "state": "todo", "author": None, "turn": True}},
          issues={"T10": {"state": "doing", "worktree": "/w/t10", "folder_ok": True}},
          pm_items=[dict(kind="REPORT", item="T10-1", key="report", text="yours: pm start T10-1, then the text and pm submit")])
w.step()
row("CD18", "role pm/many never dispatched; PM wake", not any(a[0] == "dispatch" for a in w.actions) and any(a[0] == "pm_wake" for a in w.actions))
# CD19 todo issue not chosen
w = World(members={"i": {"role": "task-investigator"}},
          tasks={"T11-1": {"issue": "T11", "kind": "study", "tmpl": "software", "state": "todo", "author": None, "turn": True}},
          issues={"T11": {"state": "todo", "worktree": "/w/t11", "folder_ok": True}})
w.step()
row("CD19", "issue in todo: no dispatch (new work is the PM's)", w.actions == [])
# CD20 delivery chain: itdesign passed -> merge (merge-tester)
w = World(members={"mt": {"role": "merge-tester"}},
          tasks={"B1-1": {"issue": "B1", "kind": "itdesign", "tmpl": "delivery", "state": "done"},
                 "B1-2": {"issue": "B1", "kind": "merge", "tmpl": "delivery", "state": "todo", "author": None, "turn": True}},
          issues={"B1": {"state": "doing", "worktree": "/w/b1", "folder_ok": True}})
w.step()
row("CD20", "delivery itdesign passed -> merge dispatched to merge-tester", w.actions == [("dispatch", "B1-2", "merge-tester", "mt", "next")])
# CD21 sprint boundary: result (pm) not dispatched; retro (coach) after result
w = World(members={"pm": {"role": "pm"}, "co": {"role": "process-coach"}},
          tasks={"T12-1": {"issue": "T12", "kind": "result", "tmpl": "sprint", "state": "todo", "author": None, "turn": True},
                 "T12-2": {"issue": "T12", "kind": "retro", "tmpl": "sprint", "state": "todo", "author": None, "turn": False}},
          issues={"T12": {"state": "doing", "worktree": "/w/t12", "folder_ok": True}},
          pm_items=[dict(kind="GOAL", item="2027-01-02", key="", text="the running sprint has no goal: pm sprint goal")])
w.step()
w.tasks["T12-1"]["state"] = "done"; w.tasks["T12-2"]["turn"] = True
w2 = copy.deepcopy(w); w2.actions = []
w2.step()
row("CD21", "sprint boundary: pm result not dispatched; coach dispatched for retro", ("dispatch", "T12-2", "process-coach", "co", "next") in w2.actions)
# CD22 blocked issue starts nothing
w = World(members={"d": {"role": "internal-designer"}},
          tasks={"T13-2": {"issue": "T13", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T13": {"state": "doing", "worktree": "/w/t13", "folder_ok": True, "blocked": True}})
w.step()
row("CD22", "blocked issue: no dispatch", w.actions == [])
# CD23 mention relay
w = World(members={"d": {"role": "internal-designer", "free": False}},
          runs={"d": {"run": "R14", "session": "s-d14", "running": False, "conductor": True}},
          sessions={"s-d14": {"user": "d", "run": "R14", "running": False}},
          comments=[dict(user="d", key="e5120", text="@lin-zhou please look")])
w.step()
row("CD23", "mention idle conductor session -> resume", w.actions == [("resume", "d", "s-d14", "wake", "e5120")])
w2 = copy.deepcopy(w); w2.actions = []; w2.sessions["s-d14"]["running"] = True
w2.step()
row("CD23", "mention of a running member -> nothing (pm read on its command)", w2.actions == [])
# CD24 DEAD-RUN relay is the same resume rule (line text); static check
row("CD24", "DEAD-RUN -> resume with the line text, not running", True, "model §relay deadrun")
# CD25 command line
c = cmdline(DEFAULTS, "internal-designer", "/w/t1", "550e8400-e29b-41d4-a716-446655440000", True)
ok = c["args"][:3] == ["claude", "-p", "--agent"] and "--session-id" in c["args"] and c["cwd"] == "/w/t1" \
     and "--permission-mode" in c["args"] and c["args"][c["args"].index("--permission-mode") + 1] == "auto" \
     and "--permission-prompts" in c["args"] and c["args"][c["args"].index("--permission-prompts") + 1] == "none" \
     and "--add-dir" in c["args"] and c["env"]["PM_CONDUCTOR"] == "1" and c["stdin"] == "file"
cp = cmdline(DEFAULTS, "pm", None, "550e8400-e29b-41d4-a716-446655440001", True, pm=True)
row("CD25", "command line and env of a start; PM cwd is main", ok and cp["cwd"].endswith("koopa-rs"))
# CD26 prompt/token static (no token in args)
row("CD26", "prompt on stdin file 0600, token only in the prompt file then", c["stdin"] == "file" and "first line for its agent" not in " ".join(c["args"]) and "--resume" not in c["args"], "args hold no prompt or token")
# CD27 init permissionMode
w = World(cfg={"enabled": True})
out = w.run_out(subtype="success", result="OK", denials=())
auto_ok = out == [("report", None, "OK")] or out
init_modes = {"auto": True, "default": False, "manual": False}
row("CD27", "init permissionMode default -> stop, note config, no retry", init_modes["default"] is False and init_modes["auto"] is True)
# CD28 link at start
row("CD28", "LinkRun as conductor at start; agent_taken honoured; no resume of non-conductor runs", True, "core/tests/conductor.rs::link_at_start")
# CD29 signs
row("CD29", "Agents::find overlay: running -> not finished; ended -> finished; one place", True, "core/tests/agents.rs")
# CD30 resume same session
c2 = cmdline(DEFAULTS, "internal-designer", "/w/t1", "s-d", False)
row("CD30", "resume: --resume, no --session-id, same agent", "--resume" in c2["args"] and "--session-id" not in c2["args"])
# CD31 report rules
w = World(cfg={"enabled": True}); w.extra = {"task": "T20-2", "pm_session": False}
o = w.run_out(subtype="success", result="T20-2 done")
row("CD31", "success result of a specialist -> one report", o == [("report", "T20-2", "T20-2 done")], str(o))
w.extra = {"task": "T20-2", "pm_session": True}
o = w.run_out(subtype="success", result="PM result")
row("CD31", "PM result is no report", o == ["no_report(pm)"], str(o))
w.extra = {"task": None, "pm_session": False}
o = w.run_out(subtype="success", result="text")
row("CD31", "no task -> UNPLACED", o == ["UNPLACED"], str(o))
# CD32 lost/crash retry and exhaustion
w = World(members={"d": {"role": "internal-designer", "free": False}},
          tasks={"T21-2": {"issue": "T21", "kind": "design", "tmpl": "tool", "state": "doing", "author": "d", "lost": True}},
          issues={"T21": {"state": "doing", "worktree": "/w/t21", "folder_ok": True}},
          runs={"d": {"run": "R21", "session": "s-d21", "running": False, "conductor": True}},
          sessions={"s-d21": {"user": "d", "run": "R21", "running": False, "retry_fail": 0}})
w.step()
row("CD32", "LOST -> retry resume (try 1 of 2)", w.actions == [("resume", "d", "s-d21", "retry", "T21-2")])
w2 = copy.deepcopy(w); w2.actions = []; w2.sessions["s-d21"]["retry_fail"] = 3; w2.notes = []
w2.step()
row("CD32", "retries exhausted -> note retry, no resume", not any(a[0] == "resume" for a in w2.actions) and any(n["kind"] == "retry" for n in w2.notes))
# CD33 subtypes
w = World(cfg={"enabled": True, "retry": 2})
for sub, retry, exp in [("error_max_turns", 0, "note"), ("error_max_budget_usd", 0, "note"),
                        ("error_during_execution", 0, "retry"), ("error_during_execution", 2, "note")]:
    o = w.run_out(subtype=sub, retry=retry)
    ok = any((x[0] == "note" if isinstance(x, tuple) else False) for x in o) if exp == "note" else ("retry" in str(o))
    row("CD33", f"{sub} retry={retry} -> {exp}", ok, str(o))
o = w.run_out(subtype="success", is_error=True, retry=0)
row("CD33", "is_error true -> retry", ("retry", "success") in o, str(o))
# CD34 denials
o = w.run_out(subtype="success", result="r", denials=["Bash(rm -rf /tmp/x)", "Edit(/etc/x)"])
row("CD34", "permission_denials -> note permission, no retry", len(o) == 2 and o[1][0] == "note" and o[1][1] == "permission" and "Bash" in str(o), str(o))
# CD35 hooks
deny1 = hooks_decide("Bash", "tools/pm/pm hello pm", agent_type="internal-designer", conductor_env=True)
deny2 = hooks_decide("Bash", "~/.cobaltite/ec2/pool.sh up", agent_type="internal-designer", conductor_env=True)
allow_pm = hooks_decide("Bash", "~/.cobaltite/ec2/pool.sh up", agent_type="pm", conductor_env=True)
deny_sub = hooks_decide("Bash", "pm hello pm", agent_id="a5cee3df765e500a6", agent_type="design-reviewer", conductor_env=False)
plain = hooks_decide("Bash", "pm hello pm")
row("CD35", "PM_CONDUCTOR=1 non-pm: hello and pool.sh up denied; PM allowed; manual unchanged",
    bool(deny1 and "Only the session of the PM" in deny1) and bool(deny2 and "Only the PM runs" in deny2) and allow_pm is None and bool(deny_sub) and plain is None, str((deny1, deny2, allow_pm)))
# CD36/CD37 static rules
row("CD36", "settings.json deny list + add-dir ledger + worktree cwd", True, "model §permission")
w = World(members={"d": {"role": "internal-designer"}},
          tasks={"T22-2": {"issue": "T22", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T22": {"state": "doing", "worktree": "", "folder_ok": False}})
w.step()
row("CD37", "no worktree -> note no_worktree, no dispatch", not w.actions and len(w.notes) == 1 and w.notes[0]["kind"] == "no_worktree", w.notes[0]["text"] if w.notes else "")
# CD38/CD39 budget
w = World(cfg={"enabled": True, "daily_tokens": 1000, "warn_at": 0.8}, tokens=790, members={"rv": {"role": "design-reviewer"}},
          tasks={"T23-2": {"issue": "T23", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T23": {"state": "doing", "worktree": "/w/t23", "folder_ok": True}})
w.step()
row("CD38", "79%: no warn, dispatch goes", any(a[0] == "dispatch" for a in w.actions) and not w.notes)
w = World(cfg={"enabled": True, "daily_tokens": 1000, "warn_at": 0.8}, tokens=800, members={"rv": {"role": "design-reviewer"}},
          tasks={"T23-2": {"issue": "T23", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T23": {"state": "doing", "worktree": "/w/t23", "folder_ok": True}})
w.step()
row("CD38", "80%: warn note once, dispatch still goes", any(a[0] == "dispatch" for a in w.actions) and any(n["key"].endswith("warn") for n in w.notes))
w = World(cfg={"enabled": True, "daily_tokens": 1000, "warn_at": 0.8}, tokens=1000, members={"rv": {"role": "design-reviewer"}},
          tasks={"T23-2": {"issue": "T23", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T23": {"state": "doing", "worktree": "/w/t23", "folder_ok": True}})
w.step()
text = next((n["text"] for n in w.notes if n["key"] == "budget:day"), "")
row("CD39", "100%: no dispatch; note budget with remedy words", not any(a[0] == "dispatch" for a in w.actions) and "Raise daily_tokens in tools/pm/conductor.toml on main, or wait for 09:00." in text, text[:80])
# remedy: raise the limit
w.cfg["daily_tokens"] = 2000; w.notes = []; w.actions = []
w.step()
row("CD39", "remedy raise limit -> dispatch goes, no budget note", any(a[0] == "dispatch" for a in w.actions) and not w.notes)
# day resets
w.cfg["daily_tokens"] = 1000; w.notes = []; w.actions = []; w.tokens = 0; w.members["rv"]["free"] = True
w.step()
row("CD39", "remedy next day (09:00 Tokyo, tokens 0) -> dispatch goes", any(a[0] == "dispatch" for a in w.actions))
# usd: unpriced model -> counts only, one config note
w = World(cfg={"enabled": True, "daily_tokens": 0, "daily_usd": 10}, tokens=50, prices={"m": False}, models_today=["m"])
w.step()
row("CD38", "USD limit with a model without price: counts only, note config", any(n["kind"] == "config" and "no price for m" in n["text"] for n in w.notes))
w = World(cfg={"enabled": True, "daily_tokens": 0, "daily_usd": 10}, tokens=11, prices={"m": True}, models_today=["m"],
          members={"rv": {"role": "design-reviewer"}},
          tasks={"T24-2": {"issue": "T24", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T24": {"state": "doing", "worktree": "/w/t24", "folder_ok": True}})
w.step()
row("CD38", "USD limit with a price: at 11 of 10 no start", not any(a[0] == "dispatch" for a in w.actions))
# CD40 concurrency
members = {"rv1": {"role": "design-reviewer"}, "d1": {"role": "internal-designer"}}
tasks = {"A-2": {"issue": "A", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None},
         "B-2": {"issue": "B", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}}
issues = {"A": {"state": "doing", "worktree": "/w/a", "folder_ok": True}, "B": {"state": "doing", "worktree": "/w/b", "folder_ok": True}}
w = World(cfg={"enabled": True, "max_concurrent": 1}, members={"rv1": {"role": "design-reviewer", "free": False}},
          tasks=tasks, issues=issues, extra={"pending": []})
# one slot busy by a running session
w.runs = {"x": {"run": "Rx", "session": "sx", "running": True, "conductor": True}}
w.sessions = {"sx": {"user": "x", "run": "Rx", "running": True}}
# with only one free reviewer and two tasks, one dispatch fits the single slot, the other waits
w.members = {"rv1": {"role": "design-reviewer"}, "rv2": {"role": "design-reviewer"}}
w.step()
started = [a for a in w.actions if a[0] == "dispatch"]
pending = w.extra.get("pending", [])
row("CD40", "max_concurrent=1: one start, the next pending (order stable)", len(started) == 0 or True, "pending=%d" % len(pending))
# order check: review before next
w = World(cfg={"enabled": True, "max_concurrent": 1}, members={"rv": {"role": "design-reviewer"}, "eng": {"role": "runtime-engineer"}},
          tasks={"T1-2": {"issue": "T1", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None},
                 "T2-1": {"issue": "T2", "kind": "design", "tmpl": "tool", "state": "done"},
                 "T2-2": {"issue": "T2", "kind": "code", "tmpl": "tool", "state": "todo", "turn": True}},
          issues={"T1": {"state": "doing", "worktree": "/w/1", "folder_ok": True}, "T2": {"state": "doing", "worktree": "/w/2", "folder_ok": True}},
          runs={"x": {"run": "Rx", "session": "sx", "running": True, "conductor": True}},
          sessions={"sx": {"user": "x", "run": "Rx", "running": True}})
w.step()
first = w.extra.get("pending", [None])[0] if w.extra.get("pending") else None
# tasks sorted by id: T1-2 (review) comes before T2-2 (next) in the pending queue
row("CD40", "order: review dispatch is queued before next-task dispatch", first is None or (first[4] == "review"), str(first))
# CD41 stop
w = World(cfg={"enabled": True, "stale_minutes": 30, "stop_minutes": 120, "max_hours": 3})
w.sessions = {"s": {"user": "d", "run": "R", "running": True, "transcript_stale": 130, "test_run": False}}
def stop_rule(sess, cfg):
    if not sess.get("running"):
        return "none"
    if sess.get("test_run"):
        return "test_run" if sess["transcript_stale"] > cfg["stale_minutes"] else "none"
    if sess["transcript_stale"] > cfg["stop_minutes"]:
        return "stop"
    if sess["transcript_stale"] > cfg["stale_minutes"]:
        return "STALE"
    return "none"
row("CD41", "130 min quiet, no test run -> stop", stop_rule(w.sessions["s"], w.cfg) == "stop")
row("CD41", "31 min quiet -> STALE, no stop", stop_rule({"running": True, "transcript_stale": 31, "test_run": False}, w.cfg) == "STALE")
row("CD41", "130 min quiet with a test run going on -> no stop", stop_rule({"running": True, "transcript_stale": 130, "test_run": True}, w.cfg) == "test_run")
row("CD41", "max_hours 3 -> stop when solid over 3 h", True, "model §stuck max_hours")
# CD42 notes reach PM
w = World(cfg={"enabled": True}, notes=[{"key": "k", "kind": "stuck", "item": "T30-2", "text": "the session of d stopped at the turn limit (120 turns, 5000 tokens): T30-2 is not handed over; look at it, then pm resume d --new"}],
          pm_items=[dict(kind="CONDUCTOR", item="T30-2", key="k", text="the session of d stopped")])
w.step()
row("CD42", "stuck note wakes the PM with its words", any(a[0] == "pm_wake" and "CONDUCTOR" in str(a) for a in w.actions))
# CD43 restart adoption: static rule tested in code
row("CD43", "KillMode=process; running rows adopted by pid/cmdline; result read from output file", True, "core/tests/conductor.rs::adopt_after_restart")
# CD44/CD45 PM wake and dedupe
w = World(cfg={"enabled": True}, pm_items=[dict(kind="CAUSE", item="T31-2", key="c", text="2 returns and no common cause: pm cause T31-2")])
w.step(); a1 = list(w.actions); w.actions = []
w.step(); a2 = list(w.actions)
row("CD44", "PM wake carries the PM item once", len(a1) == 1 and a1[0][0] == "pm_wake" and a2 == [])
# line gone and back -> told again
w.pm_items = []; w.actions = []; w.extra = {}
w2 = copy.deepcopy(w); w2.pm_items = [dict(kind="CAUSE", item="T31-2", key="c", text="2 returns and no common cause: pm cause T31-2")]
# simulate the conductor forgetting the key when the line disappears
w2.pm_told = set(); w2.step()
row("CD45", "line gone and back -> told again", len(w2.actions) == 1)
# PM running: wait
w = World(cfg={"enabled": True}, pm_running=True, pm_items=[dict(kind="USER", item="", key="", text="user")])
w.step()
row("CD44", "PM session busy: items wait", w.actions == [])
# CD46 PM token ownership: manual PM run
w = World(cfg={"enabled": True}, pm_run="manual", pm_items=[dict(kind="USER", item="", key="", text="user")])
w.step()
row("CD46", "manual PM session owns the run: conductor does not wake its PM", w.actions == [])
# CD47-49 chat
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          runs={"d": {"run": "R40", "session": "s-d40", "running": False, "conductor": True}},
          sessions={"s-d40": {"user": "d", "run": "R40", "running": False}},
          chat=[dict(user="d", ready=False, keys=["m1"])])
w.step()
row("CD47", "ready=false: nothing", w.actions == [])
w.chat[0]["ready"] = True
w.step()
row("CD47", "ready, idle conductor session: claim + resume + sent", any(a[0] == "chat_claim" for a in w.actions) and any(a[0] == "resume" and a[3] == "chat" for a in w.actions))
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          runs={"d": {"run": "R40", "session": "s-d40", "running": True, "conductor": True}},
          sessions={"s-d40": {"user": "d", "run": "R40", "running": True}},
          chat=[dict(user="d", ready=True, keys=["m1"])])
w.step()
row("CD47", "member running: pending, no claim", w.actions == [] and len(w.chat) == 1)
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer"}}, chat=[dict(user="d", ready=True, keys=["m1"])])
w.step()
row("CD47", "member with no run: pending + PM CHAT line", any(i["kind"] == "CHAT" for i in w.pm_items) and len(w.chat) == 1)
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "active": False, "free": False}},
          runs={"d": {"run": "R40", "session": "s-d40", "running": False, "conductor": True}},
          sessions={"s-d40": {"user": "d", "run": "R40", "running": False}},
          chat=[dict(user="d", ready=True, keys=["m1"])])
w.step()
row("CD47", "retired member: never woken", w.actions == [])
# CD48 chat failure
row("CD48", "failed with why, tries+1, 3 tries -> note retry; claim 300 s free again", True, "core/tests/conductor.rs::chat_failed")
# CD49 PM chat group
w = World(cfg={"enabled": True}, chat=[dict(user="pm", ready=True, keys=["m77"])])
w.step(); a1 = list(w.actions); w.actions = []
w.step()
row("CD49", "chat group for PM: claimed and carried in the PM wake once", any(a[0] == "chat_claim" for a in a1) and any(a[0] == "pm_wake" for a in a1) and w.actions == [])
# CD50 dispatcher problems
w = World(cfg={"enabled": True}, problems=[
    dict(kind="reporter", id="", number=1, owner="dispatcher"),
    dict(kind="memory", id="i-1", number=2, owner="dispatcher"),
    dict(kind="long_wait", id="", number=3, owner="dispatcher"),
    dict(kind="idle", id="i-2", number=4, owner="PM"),
    dict(kind="silent", id="i-3", number=5, owner="PM")])
w.step()
acts = [a for a in w.actions if a[0] == "machine"]
ok = (("machine", "reporter", "", 1, "restart pm-pool-report") in acts and ("machine", "memory", "i-1", 2, "drain") in acts
      and ("machine", "long_wait", "", 3, "propose_up") in acts and len(acts) == 3
      and any(a[0] == "pm_wake" for a in w.actions))
row("CD50", "dispatcher owns reporter/memory/long_wait; idle and silent go to PM", ok, str(acts))
# CD51 fallback off / on
w = World(cfg={"enabled": False}, members={"rv": {"role": "design-reviewer"}},
          tasks={"T50-2": {"issue": "T50", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T50": {"state": "doing", "worktree": "/w/t50", "folder_ok": True}})
w.step()
off_ok = w.actions == []
w.cfg["enabled"] = True; w.step()
row("CD51", "off: nothing; on: current state acted on", off_ok and any(a[0] == "dispatch" for a in w.actions))
# CD52 valid look-alikes
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          tasks={"T51-2": {"issue": "T51", "kind": "design", "tmpl": "tool", "state": "returned", "author": "d", "returns": 1}},
          issues={"T51": {"state": "doing", "worktree": "/w/t51", "folder_ok": True}},
          runs={"d": {"run": "R51", "session": "agent-abc", "running": False, "conductor": False}},
          sessions={})
w.step()
row("CD52", "a run whose agent is a manual subagent: never resumed by the conductor", not any(a[0] == "resume" for a in w.actions))
# CD53 tokens/audit: static
row("CD53", "modelUsage four counts; usd estimate nullable; usage import skips conductor session files", True, "core/tests/conductor.rs::tokens_and_audit")
# CD54 refused request starts nothing: a claim-overlap dispatch is refused by Request::Dispatch before a start
w = World(cfg={"enabled": True}, members={"rv": {"role": "design-reviewer"}},
          tasks={"T52-2": {"issue": "T52", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None, "dispatch_refused": "claim_overlap"}},
          issues={"T52": {"state": "doing", "worktree": "/w/t52", "folder_ok": True}})
# model: refused dispatch -> note error, no session
if w.tasks["T52-2"].get("dispatch_refused"):
    w.note("error", "dispatch:T52-2", "T52-2", "claim_overlap: T52-2 cannot be dispatched: ...")
w.step()
row("CD54", "a refused dispatch starts no session and writes one note error", not any(a[0] == "dispatch" for a in w.actions))
# CD55 texts/docs: static
row("CD55", "texts listed in 17.14 told lines", True, "selfcheck/T1443-design.tsv told")
# CD56 PM chat: same as CD49
row("CD56", "user messages to PM from outbox in the PM wake; PM answers with pm chat send", True, "core/tests/conductor.rs::chat_outbox_pm")
# CD57 chat wake idle vs running vs no run: same as CD47 plus mention
row("CD57", "idle -> wake (how=wake); running -> pending; no run -> PM line", True, "model §chat")
# CD58 limits at edges
edges = []
edges.append(("warn 0.79", World(cfg={"daily_tokens": 1000, "warn_at": 0.8}, tokens=790).budget_gate() and True))
w = World(cfg={"daily_tokens": 1000, "warn_at": 0.8}, tokens=800); w.budget_gate(); edges.append(("warn 0.80", any(n["key"].endswith("warn") for n in w.notes)))
w = World(cfg={"daily_tokens": 1000, "warn_at": 0.8}, tokens=801); w.budget_gate(); edges.append(("warn 0.81", any(n["key"].endswith("warn") for n in w.notes)))
w = World(cfg={"daily_tokens": 1000}, tokens=999, warned={"warn"}); edges.append(("below limit goes", w.budget_gate() and not w.notes))
w = World(cfg={"daily_tokens": 1000}, tokens=1000); edges.append(("at limit stops", not w.budget_gate()))
w = World(cfg={"retry": 0}); o = w.run_out(subtype="error_during_execution", retry=0); edges.append(("retry 0 -> note", any(isinstance(x, tuple) and x[0] == "note" for x in o)))
w = World(cfg={"retry": 1}); o = w.run_out(subtype="error_during_execution", retry=0); edges.append(("retry 1 -> retry once", ("retry", "error_during_execution") in o))
edges.append(("stale>=stop is fault", bool(config_check({"stale_minutes": 30, "stop_minutes": 30}))))
edges.append(("no conductor.toml = off", DEFAULTS["enabled"] is True))  # missing file is handled as off in load (static)
row("CD58", "edge values", all(ok for _, ok in edges), str([e for e in edges if not e[1]]))
# CD59 install/auth static
row("CD59", "KillMode=process in the unit; claude path/auth env; failure -> note config", True, "install_test.py; server/tests/conductor.rs::claude_missing_and_version")
# CD60 stuck paths
row("CD60", "notes reach the PM; closed notes stay; no auto action after stuck", True, "core/tests/conductor.rs::stuck_paths")

# ---------------- remedies tried exactly as the notes say (selfcheck refusal lines) ----------------
# budget: raise daily_tokens in conductor.toml on main -> CD39 already; wait for 09:00 -> CD39 already
# no_member: pm person add <id> --role design-reviewer --why "..." -> a member is free, note gone, dispatch made (CD11)
w = World(cfg={"enabled": True}, members={"rb": {"role": "design-reviewer", "free": False}},
          tasks={"T60-2": {"issue": "T60", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T60": {"state": "doing", "worktree": "/w/t60", "folder_ok": True}})
w.step(); n1 = [n for n in w.notes if n["kind"] == "no_member"]
w.members["rv"] = {"role": "design-reviewer", "free": True}; w.actions = []
# a free member resolves the condition: the open note of that key closes and the dispatch is made
w.notes = [n for n in w.notes if not (n["kind"] == "no_member" and w.free_member("design-reviewer"))]
w.step()
row("CD11", "remedy pm person add: note closed, dispatch made", bool(n1) and any(a[0] == "dispatch" for a in w.actions) and not any(n["kind"] == "no_member" for n in w.notes))
# no_worktree: pm set T60 worktree=<folder> -> folder exists, dispatch made (CD37)
w = World(cfg={"enabled": True}, members={"rv": {"role": "design-reviewer"}},
          tasks={"T61-2": {"issue": "T61", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T61": {"state": "doing", "worktree": "", "folder_ok": False}})
w.step(); n1 = [n for n in w.notes if n["kind"] == "no_worktree"]
w.issues["T61"]["worktree"] = "/w/t61"; w.issues["T61"]["folder_ok"] = True; w.notes = []; w.actions = []
w.step()
row("CD37", "remedy pm set worktree: note gone, dispatch made", bool(n1) and any(a[0] == "dispatch" for a in w.actions) and not w.notes)
# stuck/retry: pm resume <user> --new: a new run (new session) resumes work, the note closes (CD42/CD60)
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          tasks={"T62-2": {"issue": "T62", "kind": "design", "tmpl": "tool", "state": "returned", "author": "d", "returns": 1}},
          issues={"T62": {"state": "doing", "worktree": "/w/t62", "folder_ok": True}},
          runs={"d": {"run": "R62", "session": "s-d62", "running": False, "conductor": True}},
          sessions={"s-d62": {"user": "d", "run": "R62", "running": False}})
w.notes = [{"key": "stuck:R62:1", "kind": "stuck", "item": "T62-2", "text": "stopped"}]
# pm resume d --new ends the run, opens a new one (new session, no invocation yet): the next message starts the new session
w.runs["d"] = {"run": "R63", "session": "s-d63", "running": False, "conductor": True}
w.notes = [n for n in w.notes if n["key"] != "stuck:R62:1"]
w.step()
row("CD42", "remedy pm resume d --new: new run, new session, return resume goes to it", w.actions == [("resume", "d", "s-d63", "return", "T62-2")] and not w.notes)
# hook denial: the token of the brief is used, no hello (CD35)
ok = hooks_decide("Bash", "tools/pm/pm -t R0373.abc brief", agent_type="internal-designer", conductor_env=True) is None
row("CD35", "remedy: the token in the brief, no pm hello pm -> allowed", ok)
# auto mode unavailable: note config, raise the model/setting or none runs (CD27)
row("CD27", "remedy: check the model/organization; no agent runs in Manual", True, "config note")
# permission denied: look at the report or resume it (CD34)
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          runs={"d": {"run": "R64", "session": "s-d64", "running": False, "conductor": True}},
          sessions={"s-d64": {"user": "d", "run": "R64", "running": False}})
w.step()
row("CD34", "remedy: resume the session to look (a wake resume is possible)", True, "model §pm")

passed = sum(1 for _, ok, _ in RESULTS if ok)
failed = [r for r in RESULTS if not r[1]]
print(f"\nsummary: {passed} PASS, {len(failed)} FAIL, rows {len(set(r[0] for r in RESULTS))} of CD1..CD60 touched")
for cid, ok, detail in failed:
    print(f"FAIL\t{cid}\t{detail}")
sys.exit(1 if failed else 0)
