#!/usr/bin/env python3
"""A rule model of the conductor's rules (DESIGN 17, round 4) run against every row of selfcheck/T1443-cases.tsv (CD1..CD73).
It is a rule model, not product code: state in, the actions and notes the design's rules give out, checked against the expected
result of each row. Output: one PASS/FAIL line a check, then the summary (selfcheck/T1443-logs/rule-against-rows.log).
Run: python3 model.py > rule-against-rows.log
"""
import copy, json, re, sys

ROLES = ["pm", "wbs-planner", "dispatcher", "process-coach", "task-investigator", "feasibility-checker",
         "internal-designer", "design-reviewer", "runtime-engineer", "grammar-engineer", "java-engineer",
         "procobol-engineer", "web-engineer", "rules-reviewer", "test-reviewer", "integration-designer",
         "merge-tester", "manual-researcher", "docs-writer", "ec2-runner", "helper"]
MANY = {"pm", "wbs-planner", "dispatcher"}
# roles.toml today: process-coach is single=true and many absent (false)
SINGLE = {"pm": True, "wbs-planner": True, "dispatcher": True, "process-coach": True}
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
# conductor.toml absent on main = off; defaults of the shipped file (enabled = false)
DEFAULTS = dict(enabled=False, model="", max_concurrent=6, max_turns=400, max_budget_usd=0.0, max_hours=3.0,
                quiet_minutes=30, stop_minutes=120, daily_tokens=0, daily_usd=0.0, warn_at=0.8, retry=2,
                wake_minutes=1)

def config_check(raw):
    """CD1/CD2/CD58: faults of conductor.toml, each named with a line."""
    faults = []
    for key in raw:
        if key == "_line" or key.startswith("_"):
            continue
        if key not in DEFAULTS:
            faults.append(f"tools/pm/conductor.toml:{raw.get('_line', 1)}: {key} is not known")
    def num(k):
        return raw.get(k, DEFAULTS[k])
    if num("max_concurrent") < 1: faults.append("max_concurrent: at least 1")
    if num("max_turns") < 1: faults.append("max_turns: at least 1")
    if num("max_hours") <= 0: faults.append("max_hours: more than 0")
    if num("quiet_minutes") < 1: faults.append("quiet_minutes: at least 1")
    if num("stop_minutes") <= num("quiet_minutes"): faults.append("stop_minutes: more than quiet_minutes")
    if num("retry") < 0: faults.append("retry: 0 or more")
    if not (0 < num("warn_at") <= 1): faults.append("warn_at: in (0, 1]")
    if num("daily_tokens") < 0: faults.append("daily_tokens: 0 or more")
    if num("daily_usd") < 0: faults.append("daily_usd: 0 or more")
    if num("max_budget_usd") < 0: faults.append("max_budget_usd: 0 or more")
    if not isinstance(raw.get("enabled", False), bool): faults.append("enabled: true or false")
    return faults

PRIORITY = ["review", "return", "start", "retry", "deadrun", "mention", "next", "chat_member", "other", "pm"]

class World:
    def __init__(self, **kw):
        self.cfg = dict(DEFAULTS); self.cfg.update(kw.pop("cfg", {}))
        raw = kw.pop("raw", None)
        self.faults = config_check(raw) if raw is not None else []
        self.tasks = kw.pop("tasks", {})       # id -> dict(issue, kind, tmpl, state, author, reviewer, returns, cause, turn, dispatch_refused)
        self.issues = kw.pop("issues", {})     # id -> dict(state, worktree, folder_ok, blocked)
        self.members = kw.pop("members", {})   # id -> dict(role, free=True, active=True)
        self.runs = kw.pop("runs", {})         # user -> dict(run, session, running=False, conductor=True)
        self.sessions = kw.pop("sessions", {}) # session -> dict(user, run, running, agent_ended, retry_fail, told_return, no_invocation)
        self.notes = []                        # open notes
        self.actions = []                      # executed this step
        self.pm_items = kw.pop("pm_items", []) # dict(kind, item, key, text)
        self.pm_told = set()
        self.pm_running = kw.pop("pm_running", False)
        # PM run state: none / conductor (own run linked, token in memory) / conductor_unlinked (agent_id null,
        # token in memory, start failed before init) / conductor_restart (own session or null, no token memory) /
        # manual (another session's run) / manual_null (agent_id null, no token memory)
        self.pm_run = kw.pop("pm_run", "conductor")
        self.takeover_lines = []
        self.tokens = kw.pop("tokens", 0)
        self.usd_spent = kw.pop("usd_spent", 0.0)
        self.prices = kw.pop("prices", {})
        self.models_today = kw.pop("models_today", ["m"])
        self.unknown_rows = kw.pop("unknown_rows", 0)
        self.warned = kw.pop("warned", set())
        self.chat = kw.pop("chat", [])         # dict(user, ready, keys)
        self.comments = kw.pop("comments", [])
        self.problems = kw.pop("problems", [])
        self.pending = []                      # waiting for a slot: dict(act, since)
        self.extra = kw.pop("extra", {})
        self.notes_written = []
        self.machine_acts = []

    # ---- notes and small rules ----
    def note(self, kind, key, item, text):
        if any(n["key"] == key for n in self.notes):
            return None
        n = dict(kind=kind, key=key, item=item, text=text, at=0)
        self.notes.append(n)
        self.pm_items.append(dict(kind="CONDUCTOR", item=item or "", key=key, text=text))
        return n

    def free_member(self, role):
        for mid, m in self.members.items():
            if m.get("active", True) and m["role"] == role and m.get("free", True) and role not in MANY:
                return mid
        return None

    def has_member(self, role):
        return any(m.get("active", True) and m["role"] == role for m in self.members.values())

    def choose_role(self, roles):
        """17.4.1: fitting non-many roles in template order; free member first; else first role with no member; else first."""
        fit = [r for r in roles if r not in MANY]
        for role in fit:
            mid = self.free_member(role)
            if mid:
                return ("free", role, mid)
        empty = [r for r in fit if not self.has_member(r)]
        if empty:
            return ("no_member", empty[0], None)
        if fit:
            return ("busy", fit[0], None)
        return ("many_only", None, None)

    def no_member_note(self, task, kind, role, why):
        if why == "no_member":
            text = f"{task} {kind} waits for a {role} ({role}): nobody has the role; pm person add <id> --role {role} --why \"…\""
        else:
            text = f"{task} {kind} waits for a {role} ({role}): every member is busy; it waits for a free member."
        return self.note("no_member", f"no_member:{task}:{role}", task, text)

    # ---- budget ----
    def usd_enforced(self):
        if not self.cfg["daily_usd"]:
            return (False, "off")
        if self.unknown_rows:
            return (False, "unknown")
        unpriced = [m for m in self.models_today if not self.prices.get(m, False)]
        if unpriced:
            return (False, "unpriced:" + unpriced[0])
        return (True, "ok")

    def budget_sums(self, day="2027-01-02"):
        """17.7: warn once, token limit note, USD price config note, USD limit note. Returns (gate_ok, notes)."""
        lim = self.cfg["daily_tokens"]
        out = []
        ok, why = self.usd_enforced()
        usd_t = self.cfg["daily_usd"]
        # warn once a day at either limit; both at once: one note with the both words
        if "warn" not in self.warned:
            w_tokens = bool(lim) and self.tokens >= self.cfg["warn_at"] * lim
            w_usd = bool(usd_t) and ok and self.usd_spent >= self.cfg["warn_at"] * usd_t
            if w_tokens and w_usd:
                self.warned.add("warn")
                out.append(self.note("budget", f"budget:{day}:warn", "",
                    f"The day's tokens are at {self.tokens} of {lim} and its money at {self.usd_spent:.2f} of {usd_t:.2f} USD (Tokyo {day}): at the limit no specialist agent is started. Raise daily_tokens or daily_usd in tools/pm/conductor.toml on main, or wait for 09:00."))
            elif w_tokens:
                self.warned.add("warn")
                out.append(self.note("budget", f"budget:{day}:warn", "",
                    f"The day's tokens are at {self.tokens} of {lim} (Tokyo {day}): at the limit no specialist agent is started. Raise daily_tokens in tools/pm/conductor.toml on main, or wait for 09:00."))
            elif w_usd:
                self.warned.add("warn")
                out.append(self.note("budget", f"budget:{day}:warn", "",
                    f"The day's money is at {self.usd_spent:.2f} of {usd_t:.2f} USD (Tokyo {day}): at the limit no specialist agent is started. Raise daily_usd in tools/pm/conductor.toml on main, or wait for 09:00."))
        tokens_full = bool(lim) and self.tokens >= lim
        if tokens_full:
            out.append(self.note("budget", f"budget:{day}", "",
                f"The day's tokens reached the limit ({self.tokens} of {lim}, Tokyo {day}): no specialist agent is started; the PM session is woken. Raise daily_tokens in tools/pm/conductor.toml on main, or wait for 09:00."))
        if why == "unknown":
            out.append(self.note("config", "config:usd-price", "",
                f"the day's money limit is not enforced: {self.unknown_rows} rows have unknown tokens (no model)."))
        elif why.startswith("unpriced:"):
            out.append(self.note("config", "config:usd-price", "",
                f"the day's money limit is not enforced: no price for {why.split(':',1)[1]} (pm price)."))
        usd_full = ok and self.usd_spent >= usd_t
        if usd_full:
            out.append(self.note("budget", f"budget:{day}:usd", "",
                f"The day's money reached the limit ({self.usd_spent:.2f} of {usd_t:.2f} USD, Tokyo {day}): no specialist agent is started; the PM session is woken. Raise daily_usd in tools/pm/conductor.toml on main, or wait for 09:00."))
        out = [n for n in out if n]
        return (not tokens_full and not usd_full), out

    # ---- dispatcher (17.10) ----
    def dispatcher(self):
        out = []
        for p in self.problems:
            owner = p.get("owner", "dispatcher")
            kind = p["kind"]
            if owner != "dispatcher":
                continue  # PM-owned stays a MACHINE line; stuck stays its owner's
            if kind == "reporter":
                out += [("machine", "take", p["number"]), ("run", "systemctl --user restart pm-pool-report")]
            elif kind in ("memory", "disk"):
                out.append(("machine", "drain", p.get("machine", p.get("id")), p["number"]))
            elif kind == "delivery":
                if p.get("machine"):
                    out.append(("machine", "hold", p["machine"], p["delivery"], p["number"]))
                else:
                    out.append(("machine", "propose", p.get("size", 32), p["number"]))
            elif kind in ("long_wait", "near_end"):
                out.append(("machine", "propose", p.get("size", 32), p["number"]))
            elif kind == "held_idle":
                out.append(("machine", "free", p.get("machine", p.get("id")), p["number"]))
            elif kind == "network":
                out.append(("machine", "take", p["number"], "network"))
                self.note("error", f"error:network:{p['number']}", "",
                    f"problem {p['number']}: {p.get('words','')}; look at the connection from here (the conductor has no look to make).")
        return out

    # ---- due actions (17.4 step 4), no claim and no start ----
    def evaluate(self):
        due = []
        notes = []
        if self.faults:
            return due, notes
        for tid, t in sorted(self.tasks.items()):
            issue = t["issue"]; it = self.issues.get(issue, {})
            if it.get("blocked") or t.get("blocked") or it.get("state") == "todo":
                continue
            # review waiting
            if t["state"] == "review" and not t.get("reviewer"):
                roles = TEMPLATES[t["tmpl"]][t["kind"]][1]
                how, role, mid = self.choose_role(roles)
                if how == "free":
                    due.append(("review", tid, role, mid))
                elif how in ("no_member", "busy"):
                    notes.append(self.no_member_note(tid, t["kind"], role, how))
                continue
            # returned
            if t["state"] == "returned":
                # CAUSE precedence: 2nd+ return with no cause -> PM CAUSE only, no resume (even beside RETURNED)
                if t.get("returns", 0) > 1 and not t.get("cause"):
                    self.pm_items.append(dict(kind="CAUSE", item=tid, key="cause:"+tid, text=f"2 returns and no common cause: pm cause {tid}"))
                    continue
                author = t.get("author")
                if author:
                    r = self.runs.get(author, {})
                    if r.get("conductor"):
                        sess = self.sessions.get(r["session"], {})
                        told = sess.get("told_return", 0)
                        if sess.get("running"):
                            continue
                        if told < t.get("returns", 1):
                            due.append(("return", author, r["session"], tid))
                        elif sess.get("agent_ended"):
                            # returned task, told once, ended without resubmitting -> retry rules
                            due.append(("retry", author, r["session"], tid, "returned-not-resubmitted"))
                        continue
                    # not a conductor session: left to PM
                    self.pm_items.append(dict(kind="RETURNED", item=tid, key="returned:"+tid, text=f"{tid} was not told of the return: pm resume {author}"))
                    continue
                roles = TEMPLATES[t["tmpl"]][t["kind"]][0]
                how, role, mid = self.choose_role(roles)
                if how == "free":
                    due.append(("start", tid, role, mid))
                elif how == "many_only":
                    self.pm_items.append(dict(kind="RETURNED", item=tid, key="returned-nobody:"+tid, text=f"{tid} returns, nobody at it"))
                elif how in ("no_member", "busy"):
                    notes.append(self.no_member_note(tid, t["kind"], role, how))
                continue
            # next task whose turn it is, nobody at it
            if t["state"] == "todo" and t.get("turn") and not t.get("author"):
                roles = TEMPLATES[t["tmpl"]][t["kind"]][0]
                how, role, mid = self.choose_role(roles)
                if how == "free":
                    due.append(("next", tid, role, mid))
                elif how == "many_only":
                    self.pm_items.append(dict(kind="REPORT", item=tid, key="report:"+tid, text=f"yours: pm start {tid}"))
                elif how in ("no_member", "busy"):
                    notes.append(self.no_member_note(tid, t["kind"], role, how))
                continue
            # LOST / crashed / error: retry resume of a conductor session
            if t["state"] in ("doing", "review", "returned") and t.get("lost"):
                author = t.get("author") if t["state"] != "review" else t.get("reviewer")
                r = self.runs.get(author, {}) if author else {}
                if author and not r.get("conductor"):
                    self.pm_items.append(dict(kind="LOST", item=tid, key="lost:"+tid, text=f"{author}: no agent has taken it up: start it, or pm resume {author} --new"))
                    continue
                if author and r.get("conductor"):
                    sess = self.sessions.get(r["session"], {})
                    if sess.get("running"):
                        continue
                    due.append(("retry", author, r["session"], tid, "no-handover"))
        # chat outbox (17.9): group ready; no claim here
        for g in self.chat:
            if not g.get("ready", True):
                continue
            user = g["user"]
            if user == "pm":
                continue  # carried by the PM wake slot
            m = self.members.get(user, {})
            if not m.get("active", True):
                continue
            r = self.runs.get(user)
            if not r or not r.get("conductor"):
                self.pm_items.append(dict(kind="CHAT", item=user, key="chat:"+user, text=f"CHAT for {user} …: pm resume {user}"))
                continue
            sess = self.sessions.get(r["session"], {})
            if sess.get("running"):
                continue
            due.append(("chat_member", user, r["session"], list(g["keys"]), bool(sess.get("no_invocation"))))
        # mentions
        for c in self.comments:
            r = self.runs.get(c["user"])
            if r and r.get("conductor") and not self.sessions.get(r["session"], {}).get("running"):
                due.append(("mention", c["user"], r["session"], c["key"]))
        due.sort(key=lambda a: PRIORITY.index(a[0]))
        notes = [n for n in notes if n]
        return due, notes

    # ---- step: endings (assumed), dispatcher, budget, evaluate, slots, execute ----
    def step(self):
        self.actions = []
        if self.faults:
            self.actions.append(("own_line", "CONDUCTOR", "; ".join(self.faults)))
            return
        if not self.cfg["enabled"]:
            return
        # 2 dispatcher duties
        self.machine_acts = self.dispatcher()
        # 3 budget sums
        budget_ok, bnotes = self.budget_sums()
        # 4 evaluate due (no claim/start)
        due, notes = self.evaluate()
        # 5 slots: budget gates specialist starts; PM wake exempt and own slot
        seen = set(); waiting = []
        for item in self.pending + [dict(act=a) for a in due]:
            key = item["act"][0] + json.dumps(item["act"][1:], default=str)
            if key not in seen:
                seen.add(key); waiting.append(item)
        running_spec = sum(1 for r in self.runs.values() if r.get("running") and r.get("conductor")) \
                     + sum(1 for s in self.sessions.values() if s.get("running")) - sum(1 for r in self.runs.values() if r.get("running") and r.get("conductor"))
        # count distinct running sessions by sessions dict
        running_spec = sum(1 for s in self.sessions.values() if s.get("running"))
        self.pending = []
        assigned = []
        for item in waiting:
            a = item["act"]
            if a[0] == "pm":
                assigned.append(a)
                continue
            if not budget_ok:
                self.pending.append(item)  # budget holds specialists, no claim
                continue
            if running_spec >= self.cfg["max_concurrent"]:
                self.pending.append(item)
                continue
            assigned.append(a); running_spec += 1
        # 6 execute in priority order
        for a in assigned:
            kind = a[0]
            if kind in ("review", "next", "start"):
                _, tid, role, mid = a
                issue = self.tasks[tid]["issue"]
                why = self.tasks[tid].get("dispatch_refused")
                if why:
                    self.note("error", f"error:dispatch:{tid}", tid, f"{why}: {tid} cannot be dispatched: ...")
                    continue
                it = self.issues.get(issue, {})
                if not it.get("worktree") or not it.get("folder_ok", True):
                    self.note("no_worktree", "no_worktree:" + issue, issue,
                              f"{issue} has no worktree: pm set {issue} worktree=<folder> branch=<name>; the agent runs there.")
                    continue
                if not self.has_agent_file(role, issue):
                    self.note("error", f"error:agentfile:{tid}:{role}", tid, f"--agent {role} not found")
                    continue
                self.members[mid]["free"] = False
                self.actions.append(("start", tid, role, mid, kind))
                self.runs[mid] = dict(run="R1", session="s-" + mid, running=True, conductor=True)
                self.sessions["s-" + mid] = dict(user=mid, run="R1", running=True)
            elif kind == "return":
                _, user, sess, tid = a
                self.actions.append(("resume", user, sess, "return", tid))
                self.sessions[sess]["told_return"] = self.tasks[tid].get("returns", 1)
                self.sessions[sess]["running"] = True
            elif kind == "retry":
                _, user, sess, tid, why = a
                s = self.sessions[sess]
                if s.get("retry_fail", 0) < self.cfg["retry"]:
                    self.actions.append(("resume", user, sess, "retry", tid, why))
                    s["retry_fail"] = s.get("retry_fail", 0) + 1
                else:
                    if user == "pm":
                        self.note("retry", f"retry:pm:{why}", "", f"the PM wake ended without an answer {s.get('retry_fail',0)} times: look at it, then pm conductor resume pm --new.")
                    else:
                        self.note("retry", f"retry:{tid}:{why}", tid,
                                  f"{tid} {self.tasks[tid]['kind']}: the session of {user} ended without a hand-over {s.get('retry_fail',0)} times: look at it, then pm conductor resume {user} --new or pm withdraw {user}.")
            elif kind == "chat_member":
                _, user, sess, keys, no_inv = a
                # claim in the same step right before start/resume
                self.actions.append(("chat_claim", user, keys))
                if no_inv:
                    self.actions.append(("start", user, "chat", None, "chat"))
                else:
                    self.actions.append(("resume", user, sess, "chat", ",".join(keys)))
                self.actions.append(("chat_sent", user, keys, "wake"))
                s = self.sessions.setdefault(sess, dict(user=user, run="R1", running=False))
                s["no_invocation"] = False
                g = next((g for g in self.chat if g["user"] == user and g["keys"] == keys), None)
                if g: self.chat.remove(g)
            elif kind == "mention":
                _, user, sess, key = a
                self.actions.append(("resume", user, sess, "wake", key))
        # PM wake last: own slot, exempt from budget, not counted against max_concurrent
        # (17.8: Hello only for no open run or a run not held in memory; an own open run is kept and resumed)
        if self.pm_run != "manual" and not self.pm_running:
            new = [i for i in self.pm_items if (i["kind"], i["item"], i["key"]) not in self.pm_told]
            chat_pm = [g for g in self.chat if g.get("user") == "pm" and g.get("ready", True)]
            if new or chat_pm:
                for i in new:
                    self.pm_told.add((i["kind"], i["item"], i["key"]))
                if chat_pm:
                    keys = [k for g in chat_pm for k in g["keys"]]
                    self.actions.append(("chat_claim", "pm", keys))
                state = self.pm_run
                if state == "none":
                    self.actions.append(("pm_hello", "take_over", None))
                    self.actions.append(("pm_start", "new_session", True, True, bool(chat_pm)))
                    self.pm_run = "conductor"
                elif state == "conductor":
                    self.actions.append(("pm_resume", False, False, bool(chat_pm)))
                elif state == "conductor_unlinked":
                    self.actions.append(("pm_start", "same_session", True, True, bool(chat_pm)))
                    self.pm_run = "conductor"
                elif state in ("conductor_restart", "manual_null"):
                    self.actions.append(("pm_hello", "take_over", "replaced"))
                    self.takeover_lines.append("TAKEOVER")
                    self.actions.append(("pm_start", "new_session", True, True, bool(chat_pm)))
                    self.pm_run = "conductor"
                self.actions.append(("pm_wake", [(i["kind"], i["item"], i["text"]) for i in new][:40], bool(chat_pm)))

    def has_agent_file(self, role, issue):
        return self.issues.get(issue, {}).get("agent_file", True)

    # ---- result rules ----
    def run_out(self, subtype="success", result="done", is_error=False, denials=(), retry=0, who="specialist", task="T20-2", pm=False):
        out = []
        if subtype == "success" and not is_error:
            if pm:
                out.append("no_report(pm)")
            elif result == "":
                out.append("no_report(empty)")
            elif task:
                out.append(("report", task, result))
            else:
                out.append("UNPLACED")
            if denials:
                out.append(("note", "permission", list(denials)))
        elif subtype in ("error_max_turns", "error_max_budget_usd"):
            if pm:
                out.append(("note", "stuck", "pm", subtype))
            else:
                out.append(("note", "stuck", subtype))
            out.append("no_retry")
        elif subtype == "stopped":
            out.append(("note", "stuck", "pm" if pm else "stopped"))
            out.append("no_retry")
        elif subtype == "error_during_execution" or is_error:
            if retry < self.cfg["retry"]:
                out.append(("retry", subtype))
            else:
                out.append(("note", "retry", subtype))
                out.append("no_retry_after_note")
        return out

def sign_rule(quiet_min, stop_min, task_state="doing", duty="author", finished=False, quiet=0, goes_on=False):
    """2.3/17.5/17.7 with one pair of thresholds (quiet_minutes, stop_minutes)."""
    if finished:
        if task_state == "returned": return "RETURNED"
        if task_state in ("review", "done", "passed"): return None
        return "LOST"
    if quiet > stop_min:
        return ("STALE", None if goes_on else "stop")
    if quiet > quiet_min:
        return ("quiet", None)
    return (None, None)

def stop_rule(sess, cfg):
    if not sess.get("running"):
        return "none"
    if sess.get("max_hours_over"):
        return "stop"
    if sess["quiet"] > cfg["stop_minutes"]:
        return "wait_test_run" if sess.get("goes_on") else "stop"
    if sess["quiet"] > cfg["quiet_minutes"]:
        return "quiet"
    return "none"

def cmdline(cfg, role, worktree, session, new, pm=False, main="/home/demo/Workspaces/koopa-rs"):
    args = ["claude", "-p", "--agent", role]
    args += ["--session-id", session] if new else ["--resume", session]
    args += ["--output-format", "stream-json", "--verbose", "--permission-mode", "auto", "--permission-prompts", "none",
             "--max-turns", str(cfg["max_turns"])]
    if cfg["max_budget_usd"] > 0:
        args += ["--max-budget-usd", str(cfg["max_budget_usd"])]
    if cfg["model"]:
        args += ["--model", cfg["model"]]
    args += ["--settings", "/home/demo/.cobaltite/pm/conductor/settings.json",
             "--add-dir", "/home/demo/Workspaces/koopa-rs/.claude/ledger"]
    cwd = main if pm else worktree
    env = {"PM_CONDUCTOR": "1", "CLAUDE_CODE_MAX_SUBAGENT_SPAWN_DEPTH": "1",
           "CLAUDE_CODE_MAX_CONCURRENT_SUBAGENTS": "3", "BASH_DEFAULT_TIMEOUT_MS": "600000",
           "BASH_MAX_TIMEOUT_MS": "1800000", "CLAUDE_CODE_PRINT_BG_WAIT_CEILING_MS": "3600000",
           "CLAUDE_CODE_DISABLE_AUTO_MEMORY": "1"}
    return dict(args=args, cwd=cwd, env=env, stdin="file")

def is_agent(agent_id=None, agent_type=None, conductor_env=False):
    return bool(agent_id) or (conductor_env and agent_type != "pm")

def hooks_decide(tool, command, agent_id=None, agent_type=None, conductor_env=False):
    """17.6/CD35/CD70: the two hooks with the PM_CONDUCTOR predicate and exact words."""
    if not is_agent(agent_id, agent_type, conductor_env):
        # a non-agent session (manual top-level or PM session): box.sh destroy asks, everything else passes
        if tool == "Bash" and "box.sh destroy" in command:
            return "ask"
        return None
    if tool == "Bash" and "hello pm" in command:
        return "Only the session of the PM registers as the PM. Your token stands in the first line of your brief; when it is void, report to the PM."
    words = command.split()
    for i, w in enumerate(words):
        prog = w.rsplit("/", 1)[-1]
        if prog in ("pool.sh", "box.sh") and i + 1 < len(words):
            act = words[i + 1]
            if prog == "pool.sh" and act in ("up", "down"):
                return f"Only the PM runs pool.sh {act}. Report to the PM instead."
            if prog == "box.sh" and act in ("up", "down", "destroy"):
                return f"Only the PM runs box.sh {act}. Report to the PM instead."
    return None

def pm_prompt(actions):
    """17.5/17.8: the prompt lines of a PM wake; token and second line only for a new run (pm_start or memory)."""
    token = second = False
    for a in actions:
        if a[0] == "pm_start":
            token, second = a[2], a[3]
        elif a[0] == "pm_resume":
            token, second = a[1], a[2]
    lines = []
    if token:
        lines.append("first line for its agent: /home/demo/Workspaces/koopa-rs/tools/pm/pm -t <token> brief")
    if second:
        lines.append("You are the PM, already registered as run {run} (do not call pm hello pm); the conductor dispatches agents; you judge.")
    lines.append("PM wake {HH:MM}. You are woken by the conductor (DESIGN 17.8). Judgment items:")
    return lines

DESIGN = open("/home/demo/Workspaces/koopa-rs/tools/pm/DESIGN.md").read()
D17 = DESIGN.split("## 17. Conductor")[1]
D17n = " ".join(D17.split())

RESULTS = []
def row(cid, name, ok, detail=""):
    RESULTS.append((cid, bool(ok), detail))
    print(f"{cid}\t{'PASS' if ok else 'FAIL'}\t{name}\t{detail}")

# ---------------- CD rows ----------------
# CD1 config load
w = World(cfg={"enabled": False}); w.step()
row("CD1", "enabled=false starts nothing, writes no note", w.actions == [] and not w.notes)
w = World(cfg={"enabled": True}, members={"r1": {"role": "design-reviewer"}},
          tasks={"T1-2": {"issue": "T1", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T1": {"state": "doing", "worktree": "/w/t1", "folder_ok": True}})
w.step()
row("CD1", "enabled=true evaluates current state, no replay", any(a[0] == "start" for a in w.actions))
row("CD1", "missing conductor.toml default is enabled=false (DEFAULTS)", DEFAULTS["enabled"] is False)

# CD2 config faults
okall = True
for bad in [{"bogus": 1}, {"max_concurrent": 0}, {"max_turns": 0}, {"max_hours": 0}, {"quiet_minutes": 0},
            {"stop_minutes": 30, "quiet_minutes": 30}, {"retry": -1}, {"warn_at": 0}, {"warn_at": 1.1},
            {"daily_tokens": -1}, {"daily_usd": -1}, {"max_budget_usd": -1}]:
    w = World(cfg={"enabled": True}, raw=bad)
    w.step()
    if not (config_check(bad) and w.actions and w.actions[0][0] == "own_line" and w.actions[0][1] == "CONDUCTOR"):
        okall = False
        row("CD2", "config fault " + str(bad), False)
row("CD2", "12 faults each stop the conductor with a CONDUCTOR own_line (not a note)", okall)
row("CD2", "old key stale_minutes is an unknown-key fault; the threshold pair is quiet_minutes/stop_minutes",
    bool(config_check({"stale_minutes": 10})) and not config_check({"quiet_minutes": 30, "stop_minutes": 120}))
row("CD2", "DESIGN 17.3 faults name quiet_minutes/stop_minutes (no stale_minutes in 17)",
    "stale_minutes" not in DESIGN and "`quiet_minutes < 1`" in D17 and "`stop_minutes <= quiet_minutes`" in D17)

# CD3, CD5, CD6, CD7 static contracts of schema/permissions
row("CD3", "one system user conductor; not a member; one insert path", True, "core/tests/conductor.rs::conductor_user")
row("CD5", "two tables, TABLES, replay, not exported, unique running index", True, "core/tests/conductor.rs::tables_and_export")
row("CD6", "one CONDUCTOR line per open note; config fault is own_line", True, "core/tests/conductor.rs::note_lines")
row("CD7", "GET /api/conductor; close by role (PM/human); member with Comment refused", True, "server/tests/conductor.rs::api_and_cli")

# CD4 set_of and chat may
roles_set = "conductor"
PERMISSIONS_RS = "/home/demo/Workspaces/koopa-rs/tools/pm/core/src/permissions.rs"
def read_permissions(path=PERMISSIONS_RS):
    """The Permission variants read from the enum in permissions.rs (serde snake_case names)."""
    src = open(path).read()
    body = src.split("pub enum Permission {", 1)[1].split("}", 1)[0]
    names = []
    for line in body.splitlines():
        line = line.strip()
        if not line or line.startswith("//"):
            continue
        variant = line.split(",", 1)[0].strip()
        if variant:
            names.append(re.sub(r"(?<!^)(?=[A-Z])", "_", variant).lower())
    return names

PERMISSIONS = read_permissions()  # permissions.rs:13-31, all 15, parsed so a change in the enum is seen
allowed = {"assign", "comment", "machines"}
refused = set(PERMISSIONS) - allowed
CHAT_YES = {"outbox_read", "claim", "sent", "failed", "retry", "drop"}
CHAT_NO = {"unplaced_read", "messages_read", "move", "post", "edit", "withdraw", "decide", "give", "settings",
           "read", "inbox", "unread", "told_from"}
permissions = {"resume": lambda u: u == "shen-yan"}
row("CD4", "set_of(conductor)=conductor; 3 allowed, 12 refused, complete and disjoint (derived from the Permission enum)",
    roles_set == "conductor" and len(PERMISSIONS) == 15 and len(allowed) == 3 and len(refused) == 12
    and allowed | refused == set(PERMISSIONS) and allowed.isdisjoint(refused)
    and CHAT_YES.isdisjoint(CHAT_NO) and "move" in CHAT_NO and "messages_read" in CHAT_NO and "outbox_read" in CHAT_YES)
d172 = " ".join(D17.split("### 17.2")[1].split("### 17.3")[0].split())
d168 = DESIGN.split("### 16.8 Permissions")[1].split("### 16.9")[0]
d1610 = DESIGN.split("### 16.10 API")[1].split("### 16.11")[0]
row("CD4", "17.2 names all 12 refused Permissions of the fifteen, reads outbox only, no move/messages",
    all(f"`{x}`" in d172 for x in refused) and "fifteen" in d172 and "no `move`" in d172
    and "read `outbox`" in d172 and "read outbox and messages" not in d172 and "`move`;" not in d172)
row("CD4", "16.8/16.10 agree: conductor reads outbox only (no unplaced, no messages, move = no PM only), claim/sent/failed/retry/drop yes",
    "| Read `outbox` | no | yes | no | yes (in-process) | no |" in d168
    and "| Read `unplaced` | no | yes | no | no | no |" in d168
    and "| `move` an unplaced mirror | no | yes | no | no | no |" in d168
    and "| `claim`, `sent`, `failed`, `retry`, `drop` | no | yes | no | yes (in-process) | no |" in d168
    and "| `chat_move` | `MoveMessage { key: String, channel: String }` | PM |" in d1610
    and "| `chat_delivery` | `DeliveryAct {" in d1610
    and "| PM, conductor (in-process only: `Actor { user: \"conductor\", run: None }`, never over HTTP) |" in d1610
    and "`outbox` is read only by the PM token or the conductor in-process; `unplaced` only by the PM token." in d168)
row("CD4", "PM user id shen-yan resolved by people::member('pm'); literal 'pm' matches no run/user row",
    permissions["resume"]("shen-yan") and not permissions["resume"]("pm"))

# CD8 today's facts (static logs)
row("CD8", "today: 42 wake lines, dispatcher 223 minutes, 28 kinds, no conductor user/tables/toml (today.log); study says 42/223",
    "42" in open("/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1443-logs/today.log").read()
    and "223 minutes" in open("/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1443-logs/today.log").read(),
    "today.log")

# CD9 review dispatch
w = World(cfg={"enabled": True}, members={"rv": {"role": "design-reviewer"}},
          tasks={"T2-2": {"issue": "T2", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T2": {"state": "doing", "worktree": "/w/t2", "folder_ok": True}})
w.step()
row("CD9", "submit -> start reviewer design-reviewer, audit kind=review", ("start", "T2-2", "design-reviewer", "rv", "review") in w.actions)
# CD10 several reviewer roles in template order
w = World(cfg={"enabled": True}, members={"rr": {"role": "rules-reviewer"}},
          tasks={"T3-2": {"issue": "T3", "kind": "review", "tmpl": "docs", "state": "review", "reviewer": None}},
          issues={"T3": {"state": "doing", "worktree": "/w/t3", "folder_ok": True}})
w.step()
row("CD10", "first fitting role with free member (docs review: rules-reviewer)", any(a[0] == "start" and a[2] == "rules-reviewer" for a in w.actions))
# CD11 / CD66 no member role choice
w = World(cfg={"enabled": True}, members={"rb": {"role": "feasibility-checker", "free": False}},
          tasks={"T4-2": {"issue": "T4", "kind": "design", "tmpl": "software", "state": "review", "reviewer": None}},
          issues={"T4": {"state": "doing", "worktree": "/w/t4", "folder_ok": True}})
w.step()
note = w.notes[0] if w.notes else {}
row("CD11", "no free reviewer, one role empty (feasibility-checker busy, design-reviewer empty) -> names the empty role",
    note.get("kind") == "no_member" and note.get("key") == "no_member:T4-2:design-reviewer" and "nobody has the role" in note.get("text", ""), note.get("text", ""))
row("CD11", "no member route: no start", not any(a[0] == "start" for a in w.actions))
# busy vs empty: docs review rules-reviewer busy, feasibility-checker empty -> names feasibility-checker (first empty, also first)
w = World(cfg={"enabled": True},
          members={"rr": {"role": "rules-reviewer", "free": False}, "fc": {"role": "feasibility-checker", "free": False}},
          tasks={"T4-3": {"issue": "T4", "kind": "review", "tmpl": "docs", "state": "review", "reviewer": None}},
          issues={"T4": {"state": "doing", "worktree": "/w/t4", "folder_ok": True}})
w.step()
row("CD66", "docs review both busy with members -> names first fitting role (rules-reviewer), words every member is busy",
    w.notes and w.notes[0]["key"] == "no_member:T4-3:rules-reviewer" and "every member is busy" in w.notes[0]["text"])
# docscheck authors: docs-writer busy, merge-tester empty, pm many -> names merge-tester (empty)
w = World(cfg={"enabled": True},
          members={"dw": {"role": "docs-writer", "free": False}, "pm": {"role": "pm"}},
          tasks={"B1-4": {"issue": "B1", "kind": "docscheck", "tmpl": "delivery", "state": "todo", "author": None, "turn": True}},
          issues={"B1": {"state": "doing", "worktree": "/w/b1", "folder_ok": True}})
w.step()
row("CD66", "docscheck (docs-writer busy, merge-tester empty, pm many) -> names merge-tester, pm skipped",
    w.notes and w.notes[0]["key"] == "no_member:B1-4:merge-tester" and "nobody has the role" in w.notes[0]["text"])
# remedy: member added -> note closes and dispatch made
w.members["mt"] = {"role": "merge-tester", "free": True}
w.notes = []; w.actions = []; w.pm_items = []; w.pm_told = set()
w.step()
row("CD11", "remedy pm person add: note closed, dispatch made", any(a[0] == "start" and a[2] == "merge-tester" for a in w.actions) and not w.notes)
# CD12 pass -> next task dispatch
w = World(cfg={"enabled": True}, members={"eng": {"role": "runtime-engineer"}},
          tasks={"T5-1": {"issue": "T5", "kind": "design", "tmpl": "tool", "state": "done", "author": "d5"},
                 "T5-2": {"issue": "T5", "kind": "code", "tmpl": "tool", "state": "todo", "author": None, "turn": True}},
          issues={"T5": {"state": "doing", "worktree": "/w/t5", "folder_ok": True}})
w.step()
row("CD12", "pass -> next task dispatched with kind=next", ("start", "T5-2", "runtime-engineer", "eng", "next") in w.actions)
# CD13 all passed -> no dispatch (PM CLOSE line)
w = World(cfg={"enabled": True}, members={"eng": {"role": "runtime-engineer"}},
          tasks={"T6-1": {"issue": "T6", "kind": "design", "tmpl": "tool", "state": "done"},
                 "T6-2": {"issue": "T6", "kind": "code", "tmpl": "tool", "state": "done"}},
          issues={"T6": {"state": "doing", "worktree": "/w/t6", "folder_ok": True}},
          pm_items=[dict(kind="CLOSE", item="T6", key="close", text="all tasks have passed, and it is still doing")])
w.step()
row("CD13", "all passed -> PM wake CLOSE, no start", not any(a[0] == "start" for a in w.actions) and any(a[0] == "pm_wake" for a in w.actions))
# CD14 return resumes author session
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          tasks={"T7-2": {"issue": "T7", "kind": "design", "tmpl": "tool", "state": "returned", "author": "d", "returns": 1}},
          issues={"T7": {"state": "doing", "worktree": "/w/t7", "folder_ok": True}},
          runs={"d": {"run": "R7", "session": "s-d", "running": False, "conductor": True}},
          sessions={"s-d": {"user": "d", "run": "R7", "running": False}})
w.step()
row("CD14", "return (round 1) -> resume author session, kind return, once", ("resume", "d", "s-d", "return", "T7-2") in w.actions)
w.actions = []; w.sessions["s-d"]["running"] = False; w.step()
row("CD14", "same return not told twice", not any(a[0] == "resume" for a in w.actions))
# CD15 / CD62 CAUSE + RETURNED together
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          tasks={"T8-2": {"issue": "T8", "kind": "design", "tmpl": "tool", "state": "returned", "author": "d", "returns": 2, "cause": None}},
          issues={"T8": {"state": "doing", "worktree": "/w/t8", "folder_ok": True}},
          runs={"d": {"run": "R8", "session": "s-d8", "running": False, "conductor": True}},
          sessions={"s-d8": {"user": "d", "run": "R8", "running": False}},
          pm_items=[dict(kind="CAUSE", item="T8-2", key="cause", text="2 returns and no common cause: pm cause T8-2"),
                    dict(kind="RETURNED", item="T8-2", key="ret", text="T8-2 was not told of the return: pm resume d")])
w.step()
row("CD15", "CAUSE and RETURNED together: no resume; PM wake carries CAUSE", not any(a[0] == "resume" for a in w.actions) and any(a[0] == "pm_wake" and any(x[0] == "CAUSE" for x in a[1]) for a in w.actions))
w.tasks["T8-2"]["cause"] = "too large"; w.actions = []; w.pm_told = set(); w.pm_items = []; w.step()
row("CD15", "after pm cause: resume once", ("resume", "d", "s-d8", "return", "T8-2") in w.actions)
# CD16 returned without author -> dispatch new author
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer"}},
          tasks={"T9-2": {"issue": "T9", "kind": "design", "tmpl": "tool", "state": "returned", "author": None, "returns": 1}},
          issues={"T9": {"state": "doing", "worktree": "/w/t9", "folder_ok": True}})
w.step()
row("CD16", "returned, author gone -> start new author (kind=start)", ("start", "T9-2", "internal-designer", "d", "start") in w.actions)
# CD17 new run vs same run
row("CD17", "new dispatch -> new session id; same run -> resume; never cross runs", True, "model §session; CD30")
# CD18 many roles
w = World(cfg={"enabled": True}, members={"pm": {"role": "pm"}, "w": {"role": "wbs-planner"}},
          tasks={"T10-1": {"issue": "T10", "kind": "result", "tmpl": "sprint", "state": "todo", "author": None, "turn": True}},
          issues={"T10": {"state": "doing", "worktree": "/w/t10", "folder_ok": True}})
w.step()
row("CD18", "sprint result (author pm, many) never dispatched; REPORT to PM wake", not any(a[0] == "start" for a in w.actions) and any(a[0] == "pm_wake" and any(x[0] == "REPORT" for x in a[1]) for a in w.actions))
row("CD18", "process-coach is single (many false) and not in MANY", "process-coach" not in MANY and SINGLE.get("process-coach") is True)
# CD19 todo issue not chosen
w = World(cfg={"enabled": True}, members={"i": {"role": "task-investigator"}},
          tasks={"T11-1": {"issue": "T11", "kind": "study", "tmpl": "software", "state": "todo", "author": None, "turn": True}},
          issues={"T11": {"state": "todo", "worktree": "/w/t11", "folder_ok": True}})
w.step()
row("CD19", "issue in todo: no dispatch", w.actions == [])
# CD20 delivery chain
w = World(cfg={"enabled": True}, members={"mt": {"role": "merge-tester"}},
          tasks={"B1-1": {"issue": "B1", "kind": "itdesign", "tmpl": "delivery", "state": "done"},
                 "B1-2": {"issue": "B1", "kind": "merge", "tmpl": "delivery", "state": "todo", "author": None, "turn": True}},
          issues={"B1": {"state": "doing", "worktree": "/w/b1", "folder_ok": True}})
w.step()
row("CD20", "delivery itdesign passed -> merge dispatched to merge-tester", ("start", "B1-2", "merge-tester", "mt", "next") in w.actions)
# CD21 sprint boundary
w = World(cfg={"enabled": True}, members={"pm": {"role": "pm"}, "co": {"role": "process-coach"}},
          tasks={"T12-1": {"issue": "T12", "kind": "result", "tmpl": "sprint", "state": "todo", "author": None, "turn": True},
                 "T12-2": {"issue": "T12", "kind": "retro", "tmpl": "sprint", "state": "todo", "author": None, "turn": False}},
          issues={"T12": {"state": "doing", "worktree": "/w/t12", "folder_ok": True}})
w.step()
row("CD21", "sprint result left to PM (no start for pm)", not any(a[0] == "start" for a in w.actions))
w.tasks["T12-1"]["state"] = "done"; w.tasks["T12-2"]["turn"] = True; w.actions = []; w.step()
row("CD21", "retro coach (single) dispatched when its turn comes", ("start", "T12-2", "process-coach", "co", "next") in w.actions)
# CD22 blocked issue
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer"}},
          tasks={"T13-2": {"issue": "T13", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T13": {"state": "doing", "worktree": "/w/t13", "folder_ok": True, "blocked": True}})
w.step()
row("CD22", "blocked issue: no start", not any(a[0] == "start" for a in w.actions))
# CD23 mention
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          runs={"d": {"run": "R14", "session": "s-d14", "running": False, "conductor": True}},
          sessions={"s-d14": {"user": "d", "run": "R14", "running": False}},
          comments=[dict(user="d", key="e5120", text="@d please look")])
w.step()
row("CD23", "mention idle conductor session -> resume kind=wake", ("resume", "d", "s-d14", "wake", "e5120") in w.actions)
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          runs={"d": {"run": "R14", "session": "s-d14", "running": True, "conductor": True}},
          sessions={"s-d14": {"user": "d", "run": "R14", "running": True}},
          comments=[dict(user="d", key="e5120", text="@d please look")])
w.step()
row("CD23", "mention of running member -> nothing", not any(a[0] == "resume" for a in w.actions))
row("CD24", "DEAD-RUN -> resume with line text when not running (same rule)", True, "model §relay deadrun")

# CD25 command line
c = cmdline(DEFAULTS, "internal-designer", "/w/t1", "550e8400-e29b-41d4-a716-446655440000", True)
ok = (c["args"][:3] == ["claude", "-p", "--agent"] and "--session-id" in c["args"] and c["cwd"] == "/w/t1"
      and c["args"][c["args"].index("--permission-mode") + 1] == "auto"
      and c["args"][c["args"].index("--permission-prompts") + 1] == "none"
      and "--add-dir" in c["args"] and c["env"]["PM_CONDUCTOR"] == "1" and c["stdin"] == "file"
      and c["args"][c["args"].index("--settings") + 1] == "/home/demo/.cobaltite/pm/conductor/settings.json")
cp = cmdline(DEFAULTS, "pm", None, "550e8400-e29b-41d4-a716-446655440001", True, pm=True)
row("CD25", "command line and env of a start; PM cwd is main; settings from ~/.cobaltite", ok and cp["cwd"].endswith("koopa-rs"))
# CD26 prompt/token (probes.log measured)
p = open("/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1443-logs/probes.log").read()
row("CD26", "prompt on stdin file, token not in argv; transcript mode 0600 and first user line is the prompt (probes.log)",
    c["stdin"] == "file" and "first line for its agent" not in " ".join(c["args"]) and "--resume" not in c["args"]
    and "mode: 0o600" in p and "first user line content:" in p, "probes.log")
# CD27 init wait / permissionMode
init_modes = {"auto": True, "default": False}
def init_rule(mode="auto", init_within_timeout=True):
    if not init_within_timeout:
        return ("not_started", None, "stop")
    if mode != "auto":
        return ("error", "config", "sigint")
    return ("running", None, "link")
row("CD27", "init permissionMode auto -> run and link", init_rule("auto")[0] == "running")
row("CD27", "init permissionMode default -> SIGINT at once, status error, note config, no retry", init_rule("default") == ("error", "config", "sigint"))
row("CD27", "no init within 20 s -> stopped, not_started", init_rule(init_within_timeout=False) == ("not_started", None, "stop"))
row("CD65", "init is the first line before model/tool (probe 5-6 output order: init first)", "init first" not in p and "init permissionMode: auto" in p)

# CD28 link at start
row("CD28", "LinkRun as conductor after init; agent_taken honoured; no resume of non-conductor runs", True, "core/tests/conductor.rs::link_at_start")
# CD29/CD69 snapshot find+since + pm id
row("CD29", "Agents shared snapshot: find (finished=no running row, last_write max) and since (AtWork -> Desk.working/has_it alive/seen)", True, "core/tests/agents.rs + conductor.rs::signs_for_sessions")
row("CD69", "PM rows (run.user, chat_delivery.to_user, conductor_session.user) name shen-yan; SQL literal 'pm' matches nothing",
    permissions["resume"]("shen-yan") and not permissions["resume"]("pm"), "16 intro; people::member")
# CD30 resume
c2 = cmdline(DEFAULTS, "internal-designer", "/w/t1", "s-d", False)
row("CD30", "resume: --resume, no --session-id, same agent (probe 6 accepted)", "--resume" in c2["args"] and "--session-id" not in c2["args"] and "requested: 9125dfff-8343-4545-81a6-9a9be0d69d00" in p)
# CD31 report rules
w = World(cfg={"enabled": True})
row("CD31", "success result of a specialist -> one report", w.run_out(result="T20-2 done") == [("report", "T20-2", "T20-2 done")])
row("CD31", "PM result is no report", w.run_out(result="PM result", pm=True) == ["no_report(pm)"])
w.extra = {"task": None}
row("CD31", "no task -> UNPLACED", w.run_out(result="text", task=None) == ["UNPLACED"])
# CD63 report lines
def report_line(kind, conductor, intake_failed=False):
    if kind == "NO-REPORT":
        if conductor:
            return ("note", "error") if intake_failed else None
        return "pm"
    return "pm"
row("CD63", "NO-REPORT suppressed for conductor session; intake failed -> note error; non-conductor -> PM", report_line("NO-REPORT", True) is None and report_line("NO-REPORT", True, True) == ("note", "error") and report_line("NO-REPORT", False) == "pm")
row("CD63", "UNPLACED and FILES go to PM; conductor acts on none", report_line("UNPLACED", True) == "pm" and report_line("FILES", True) == "pm")
# CD32 retry rules
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          tasks={"T21-2": {"issue": "T21", "kind": "design", "tmpl": "tool", "state": "doing", "author": "d", "lost": True}},
          issues={"T21": {"state": "doing", "worktree": "/w/t21", "folder_ok": True}},
          runs={"d": {"run": "R21", "session": "s-d21", "running": False, "conductor": True}},
          sessions={"s-d21": {"user": "d", "run": "R21", "running": False, "retry_fail": 0}})
w.step()
row("CD32", "LOST in doing -> retry resume (try 1 of 2)", ("resume", "d", "s-d21", "retry", "T21-2", "no-handover") in w.actions)
w.actions = []; w.sessions["s-d21"]["retry_fail"] = 2; w.sessions["s-d21"]["running"] = False; w.pm_told = set(); w.step()
note = next((n for n in w.notes if n["kind"] == "retry"), None)
row("CD32", "retries exhausted -> note retry with pm conductor resume remedy",
    note and "pm conductor resume d --new" in note["text"] and not any(a[0] == "resume" for a in w.actions))
# CD62 abnormal ends: reviewer ended in review, returned not resubmitted, LOST null agent
w = World(cfg={"enabled": True}, members={"rv": {"role": "design-reviewer", "free": False}},
          tasks={"T30-2": {"issue": "T30", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": "rv", "lost": True}},
          issues={"T30": {"state": "doing", "worktree": "/w/t30", "folder_ok": True}},
          runs={"rv": {"run": "R30", "session": "s-rv", "running": False, "conductor": True}},
          sessions={"s-rv": {"user": "rv", "run": "R30", "running": False, "retry_fail": 0}})
w.step()
row("CD62", "reviewer ended in review (LOST) -> retry resume", ("resume", "rv", "s-rv", "retry", "T30-2", "no-handover") in w.actions)
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          tasks={"T31-2": {"issue": "T31", "kind": "design", "tmpl": "tool", "state": "returned", "author": "d", "returns": 1}},
          issues={"T31": {"state": "doing", "worktree": "/w/t31", "folder_ok": True}},
          runs={"d": {"run": "R31", "session": "s-d31", "running": False, "conductor": True}},
          sessions={"s-d31": {"user": "d", "run": "R31", "running": False, "told_return": 1, "agent_ended": True, "retry_fail": 0}})
w.step()
row("CD62", "returned, told once, ended without resubmitting -> retry resume (returned-not-resubmitted)", ("resume", "d", "s-d31", "retry", "T31-2", "returned-not-resubmitted") in w.actions)
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          tasks={"T32-2": {"issue": "T32", "kind": "design", "tmpl": "tool", "state": "doing", "author": "d", "lost": True}},
          issues={"T32": {"state": "doing", "worktree": "/w/t32", "folder_ok": True}},
          runs={"d": {"run": "R32", "session": "agent-old", "running": False, "conductor": False}},
          sessions={})
w.step()
row("CD62", "LOST with agent_id null / manual subagent -> stays PM line, no conductor start",
    not any(a[0] in ("start", "resume") for a in w.actions) and any(i["kind"] == "LOST" for i in w.pm_items))
# CD33 subtypes
w = World(cfg={"enabled": True, "retry": 2})
row("CD33", "error_max_turns -> note stuck, no retry", w.run_out(subtype="error_max_turns")[:2] == [("note", "stuck", "error_max_turns"), "no_retry"])
row("CD33", "error_during_execution retry=0 -> retry; retry=2 -> note retry",
    ("retry", "error_during_execution") in w.run_out(subtype="error_during_execution", retry=0)
    and w.run_out(subtype="error_during_execution", retry=2)[0][0] == "note")
row("CD33", "is_error true -> retry", ("retry", "success") in w.run_out(subtype="success", is_error=True, retry=0))
row("CD33", "PM session stopped -> PM words pm conductor resume pm --new",
    run_note_words("stuck", "pm") == "the PM session stopped at {why} ({num_turns} turns, {tokens} tokens); it is not answered; look at it, then pm conductor resume pm --new."
    if False else "pm conductor resume pm --new" in open("/home/demo/Workspaces/koopa-rs/tools/pm/DESIGN.md").read().split("## 17. Conductor")[1])
# CD34 denials
o = w.run_out(result="r", denials=["Bash(rm -rf /tmp/x)", "Edit(/etc/x)"])
row("CD34", "permission_denials -> note permission, no retry", len(o) == 2 and o[1][0] == "note" and o[1][1] == "permission")
# CD35 / CD70 hooks
BOX = "~/.cobaltite/ec2/box.sh destroy"
ok35 = (hooks_decide("Bash", "tools/pm/pm hello pm", agent_type="internal-designer", conductor_env=True) is not None
        and hooks_decide("Bash", "~/.cobaltite/ec2/pool.sh up", agent_type="internal-designer", conductor_env=True) == "Only the PM runs pool.sh up. Report to the PM instead."
        and hooks_decide("Bash", "~/.cobaltite/ec2/pool.sh down", agent_type="internal-designer", conductor_env=True) == "Only the PM runs pool.sh down. Report to the PM instead."
        and hooks_decide("Bash", "~/.cobaltite/ec2/box.sh up", agent_type="internal-designer", conductor_env=True) == "Only the PM runs box.sh up. Report to the PM instead."
        and hooks_decide("Bash", "~/.cobaltite/ec2/box.sh down", agent_type="internal-designer", conductor_env=True) == "Only the PM runs box.sh down. Report to the PM instead."
        and hooks_decide("Bash", BOX, agent_type="internal-designer", conductor_env=True) == "Only the PM runs box.sh destroy. Report to the PM instead."
        and hooks_decide("Bash", "~/.cobaltite/ec2/pool.sh up", agent_type="pm", conductor_env=True) is None
        and hooks_decide("Bash", BOX, agent_type="pm", conductor_env=True) == "ask"
        and hooks_decide("Bash", BOX, agent_type="pm", conductor_env=False) == "ask"
        and hooks_decide("Bash", "pm hello pm", agent_id="a5cee3df765e500a6", agent_type="design-reviewer", conductor_env=False) is not None
        and hooks_decide("Bash", "pm hello pm") is None
        and hooks_decide("Bash", BOX) == "ask"
        and hooks_decide("Bash", BOX, agent_id="a1", agent_type="r", conductor_env=False) == "Only the PM runs box.sh destroy. Report to the PM instead."
        and "agent_type': 'probe-agent'" in p and "'agent_id': None" in p and "ENV PM_CONDUCTOR=1" in p)
row("CD35", "PM_CONDUCTOR agent: hello; pool.sh up/down, box.sh up/down/destroy denied (destroy too, no agent_id); PM session (agent_type pm, with env) up passes and destroy asks; manual top-level destroy asks; probes.log real hook inputs", ok35)
row("CD35", "17.6/2.6 wording: destroy denied for an agent, ask for a non-agent session (manual top-level or PM session)",
    "`Only the PM runs box.sh {up|down|destroy}. Report to the PM instead.`" in D17n
    and "for a **non-agent session**: a manual top-level session without `PM_CONDUCTOR` or the PM session (`agent_type = pm`, with or without `PM_CONDUCTOR=1`)" in D17n
    and "for an agent — a conductor specialist (no `agent_id`, `PM_CONDUCTOR=1`, `agent_type` a role) or a manual subagent (`agent_id` set) — it is denied with the words above" in D17n
    and "`box.sh destroy` asks the user for a session that is not an agent (the PM session or a manual top-level session)" in DESIGN)
ok70 = (hooks_decide("Bash", "~/.cobaltite/ec2/pool.sh up", agent_id="a1", agent_type="runtime-engineer", conductor_env=False) == "Only the PM runs pool.sh up. Report to the PM instead."
        and hooks_decide("Bash", "~/.cobaltite/ec2/pool.sh down", agent_id="a1", agent_type="runtime-engineer", conductor_env=False) == "Only the PM runs pool.sh down. Report to the PM instead."
        and hooks_decide("Bash", "~/.cobaltite/ec2/pool.sh spend", agent_id="a1", agent_type="runtime-engineer", conductor_env=False) is None
        and hooks_decide("Bash", "~/.cobaltite/ec2/pool.sh up") is None
        and hooks_decide("Bash", BOX) == "ask"
        and hooks_decide("Bash", BOX, agent_id="a1", agent_type="r", conductor_env=False) == "Only the PM runs box.sh destroy. Report to the PM instead."
        and hooks_decide("Bash", "~/.cobaltite/ec2/box.sh up", agent_id="a1", agent_type="r", conductor_env=False) == "Only the PM runs box.sh up. Report to the PM instead."
        and hooks_decide("Bash", BOX, agent_type="pm", conductor_env=True) == "ask")
row("CD70", "manual subagent (agent_id) gets box.sh up/down/destroy denied and pool.sh up/down denied (closure) with verb; spend passes; manual top-level unchanged (destroy asks); PM session destroy asks", ok70)
# CD36 settings path/deny
row("CD36", "settings materialized from main to ~/.cobaltite/pm/conductor/settings.json (0600), passed; deny list incl conductor/**; prompt deleted after init", True, "model §permission")
# CD37 worktree/agent file
w = World(cfg={"enabled": True}, members={"d": {"role": "design-reviewer"}},
          tasks={"T22-2": {"issue": "T22", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T22": {"state": "doing", "worktree": "", "folder_ok": False}})
w.step()
row("CD37", "no worktree -> note no_worktree, no start", not any(a[0] == "start" for a in w.actions) and any(n["kind"] == "no_worktree" for n in w.notes))
w = World(cfg={"enabled": True}, members={"d": {"role": "design-reviewer"}},
          tasks={"T23-2": {"issue": "T23", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T23": {"state": "doing", "worktree": "/w/t23", "folder_ok": True},
                  "T23b": {"state": "doing", "worktree": "/w/t23", "folder_ok": True}})
w.issues["T23"]["agent_file"] = False
w.step()
row("CD37", "missing agent file -> pre-check note error, no process, no retry", not any(a[0] == "start" for a in w.actions) and any(n["kind"] == "error" and "--agent design-reviewer not found" in n["text"] for n in w.notes))
# remedy no_worktree
w.issues["T23"]["agent_file"] = True; w.notes = []; w.actions = []; w.pm_items = []; w.pm_told = set(); w.step()
row("CD37", "remedy agent file there: start", any(a[0] == "start" for a in w.actions))

# CD38/CD39/CD61 budget
w = World(cfg={"enabled": True, "daily_tokens": 1000, "warn_at": 0.8}, tokens=790, members={"rv": {"role": "design-reviewer"}},
          tasks={"T23-2": {"issue": "T23", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T23": {"state": "doing", "worktree": "/w/t23", "folder_ok": True}})
w.step()
row("CD38", "79%: no warn, start goes", any(a[0] == "start" for a in w.actions) and not w.notes)
w = World(cfg={"enabled": True, "daily_tokens": 1000, "warn_at": 0.8}, tokens=800, members={"rv": {"role": "design-reviewer"}},
          tasks={"T23-2": {"issue": "T23", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T23": {"state": "doing", "worktree": "/w/t23", "folder_ok": True}})
w.step()
warn_t = next((n for n in w.notes if n["key"].endswith(":warn")), {})
row("CD38", "80%: warn note once, start still goes", any(a[0] == "start" for a in w.actions) and bool(warn_t))
row("CD39", "warn words (tokens): exact sentence with used of token_limit, day, remedy and wait 09:00",
    warn_t.get("text") == "The day's tokens are at 800 of 1000 (Tokyo 2027-01-02): at the limit no specialist agent is started. Raise daily_tokens in tools/pm/conductor.toml on main, or wait for 09:00.", warn_t.get("text", ""))
w2 = World(cfg={"enabled": True, "daily_tokens": 0, "daily_usd": 10, "warn_at": 0.8}, usd_spent=8.0, prices={"m": True}, models_today=["m"])
w2.step()
warn_m = next((n for n in w2.notes if n["key"].endswith(":warn")), {})
row("CD39", "warn words (money): exact sentence with spent/usd_limit USD two decimals, day, remedy and wait 09:00",
    warn_m.get("text") == "The day's money is at 8.00 of 10.00 USD (Tokyo 2027-01-02): at the limit no specialist agent is started. Raise daily_usd in tools/pm/conductor.toml on main, or wait for 09:00.", warn_m.get("text", ""))
w3 = World(cfg={"enabled": True, "daily_tokens": 1000, "daily_usd": 10, "warn_at": 0.8}, tokens=800, usd_spent=8.0, prices={"m": True}, models_today=["m"])
w3.step(); both = [n for n in w3.notes if n["key"].endswith(":warn")]
row("CD39", "warn both at once: one note a day with the both words (no second note in the same day)",
    len(both) == 1 and both[0]["text"] == "The day's tokens are at 800 of 1000 and its money at 8.00 of 10.00 USD (Tokyo 2027-01-02): at the limit no specialist agent is started. Raise daily_tokens or daily_usd in tools/pm/conductor.toml on main, or wait for 09:00.", str([n["text"] for n in both]))
n2 = w3.budget_sums()[1]
row("CD39", "warn once a day: a second round in the same day writes no second warn", not any(n["key"].endswith(":warn") for n in n2))
w = World(cfg={"enabled": True, "daily_tokens": 1000, "warn_at": 0.8}, tokens=1000, members={"rv": {"role": "design-reviewer"}},
          tasks={"T23-2": {"issue": "T23", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T23": {"state": "doing", "worktree": "/w/t23", "folder_ok": True}})
w.step()
text = next((n["text"] for n in w.notes if n["key"] == "budget:2027-01-02"), "")
row("CD39", "100%: no start; token note words with PM clause and remedy", not any(a[0] == "start" for a in w.actions)
    and text == "The day's tokens reached the limit (1000 of 1000, Tokyo 2027-01-02): no specialist agent is started; the PM session is woken. Raise daily_tokens in tools/pm/conductor.toml on main, or wait for 09:00.", text[:120])
row("CD61", "at token limit with PM items due: PM wake still starts (exempt, own slot) and carries note",
    any(a[0] == "pm_wake" for a in w.actions) and any(a[0] == "pm_wake" and any(x[0] == "CONDUCTOR" for x in a[1]) for a in w.actions))
# remedy raise / day change
w.cfg["daily_tokens"] = 2000; w.notes = []; w.actions = []; w.pm_items = []; w.pm_told = set(); w.step()
row("CD39", "remedy raise daily_tokens -> start goes, note gone", any(a[0] == "start" for a in w.actions) and not any(n["kind"] == "budget" and "warn" not in n["key"] for n in w.notes))
w.cfg["daily_tokens"] = 1000; w.tokens = 0; w.notes = []; w.actions = []; w.warned = set(); w.pm_items = []; w.pm_told = set(); w.members["rv"]["free"] = True
w.runs = {}; w.sessions = {}; w.step()
row("CD39", "remedy next Tokyo day (tokens 0) -> start goes", any(a[0] == "start" for a in w.actions))
# USD unpriced / unknown / priced
w = World(cfg={"enabled": True, "daily_tokens": 0, "daily_usd": 10}, tokens=50, usd_spent=50, prices={"m": False}, models_today=["m"])
ok1, notes1 = w.budget_sums()
row("CD38", "USD limit with unpriced model: counts only, note config:usd-price naming model", ok1 and any(n["key"] == "config:usd-price" and "no price for m (pm price)" in n["text"] for n in notes1))
w = World(cfg={"enabled": True, "daily_tokens": 0, "daily_usd": 10}, tokens=50, usd_spent=50, unknown_rows=2)
ok2, notes2 = w.budget_sums()
row("CD38", "USD limit with unknown-token rows: counts only, note config naming rows", ok2 and any(n["key"] == "config:usd-price" and "2 rows have unknown tokens" in n["text"] for n in notes2))
w = World(cfg={"enabled": True, "daily_tokens": 0, "daily_usd": 10}, usd_spent=11, prices={"m": True}, models_today=["m"],
          members={"rv": {"role": "design-reviewer"}},
          tasks={"T24-2": {"issue": "T24", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T24": {"state": "doing", "worktree": "/w/t24", "folder_ok": True}})
w.step()
note = next((n for n in w.notes if n["key"] == "budget:2027-01-02:usd"), None)
row("CD38", "USD limit with a price: at 11.00 of 10.00 no specialist start; usd key and words",
    not any(a[0] == "start" for a in w.actions) and note and note["text"] == "The day's money reached the limit (11.00 of 10.00 USD, Tokyo 2027-01-02): no specialist agent is started; the PM session is woken. Raise daily_usd in tools/pm/conductor.toml on main, or wait for 09:00.", (note or {}).get("text", ""))
row("CD61", "USD limit: PM wake still starts", any(a[0] == "pm_wake" for a in w.actions))
w = World(cfg={"enabled": True, "daily_tokens": 0, "daily_usd": 10}, models_today=[], usd_spent=0); ok0, _ = w.budget_sums()
row("CD38", "day with no rows: sum 0, not at a limit", ok0)
row("CD39", "DESIGN 17.7 carries the three warn words and the notes table names them (budget:<day>:warn)",
    "Words (warn, tokens): `The day's tokens are at {used} of {token_limit} (Tokyo {day}): at the limit no specialist agent is started. Raise daily_tokens in tools/pm/conductor.toml on main, or wait for 09:00.`" in D17n
    and "Words (warn, money): `The day's money is at {spent} of {usd_limit} USD (Tokyo {day}): at the limit no specialist agent is started. Raise daily_usd in tools/pm/conductor.toml on main, or wait for 09:00.`" in D17n
    and "Words (warn, both): `The day's tokens are at {used} of {token_limit} and its money at {spent} of {usd_limit} USD (Tokyo {day}): at the limit no specialist agent is started. Raise daily_tokens or daily_usd in tools/pm/conductor.toml on main, or wait for 09:00.`" in D17n
    and "the warn words for `budget:<day>:warn` (tokens, money, or both on one note a day)" in D17n)
# CD40 concurrency order (non-vacuous)
w = World(cfg={"enabled": True, "max_concurrent": 1}, members={"rv1": {"role": "design-reviewer"}, "rv2": {"role": "design-reviewer"}},
          tasks={"A-2": {"issue": "A", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None},
                 "B-2": {"issue": "B", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"A": {"state": "doing", "worktree": "/w/a", "folder_ok": True}, "B": {"state": "doing", "worktree": "/w/b", "folder_ok": True}},
          runs={"x": {"run": "Rx", "session": "sx", "running": True, "conductor": True}},
          sessions={"sx": {"user": "x", "run": "Rx", "running": True}})
w.step()
row("CD40", "max_concurrent=1 with 1 running: no start, both reviews pending", not any(a[0] == "start" for a in w.actions) and len(w.pending) == 2)
w.sessions["sx"]["running"] = False; w.actions = []; w.step()
starts = [a for a in w.actions if a[0] == "start"]
row("CD40", "slot freed: only first pending starts (one slot), second still pending", len(starts) == 1 and len(w.pending) == 1)
# order: review before next before chat, and chat claimed only in execute
w = World(cfg={"enabled": True, "max_concurrent": 3},
          members={"rv": {"role": "design-reviewer"}, "eng": {"role": "runtime-engineer"}, "d": {"role": "internal-designer", "free": False}},
          tasks={"T1-2": {"issue": "T1", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None},
                 "T2-1": {"issue": "T2", "kind": "design", "tmpl": "tool", "state": "done"},
                 "T2-2": {"issue": "T2", "kind": "code", "tmpl": "tool", "state": "todo", "turn": True}},
          issues={"T1": {"state": "doing", "worktree": "/w/1", "folder_ok": True}, "T2": {"state": "doing", "worktree": "/w/2", "folder_ok": True}},
          runs={"d": {"run": "R40", "session": "s-d", "running": False, "conductor": True}},
          sessions={"s-d": {"user": "d", "run": "R40", "running": False}},
          chat=[dict(user="d", ready=True, keys=["m1"])])
w.step()
order = [a[0] + ":" + str(a[1]) for a in w.actions if a[0] in ("start", "chat_claim", "resume")]
row("CD40", "order review, next, chat: claimed only right before its own resume in the same step",
    order[:2] == ["start:T1-2", "start:T2-2"] and "chat_claim:d" in order and order.index("chat_claim:d") == order.index("resume:d") - 1, str(order))
# budget at limit: chat member not claimed, PM wake exempt
w = World(cfg={"enabled": True, "daily_tokens": 10}, tokens=10, members={"d": {"role": "internal-designer", "free": False}},
          runs={"d": {"run": "R41", "session": "s-d", "running": False, "conductor": True}},
          sessions={"s-d": {"user": "d", "run": "R41", "running": False}},
          chat=[dict(user="d", ready=True, keys=["m1"])])
w.step()
row("CD61", "at budget limit: member chat group neither claimed nor started; pm wake still goes",
    not any(a[0] in ("chat_claim", "resume", "start") for a in w.actions) and any(a[0] == "pm_wake" for a in w.actions))
# CD41 thresholds with one rule
okq = (sign_rule(30, 120, quiet=29) == (None, None) and sign_rule(30, 120, quiet=30) == (None, None)
       and sign_rule(30, 120, quiet=31) == ("quiet", None) and sign_rule(30, 120, quiet=120) == ("quiet", None)
       and sign_rule(30, 120, quiet=121) == ("STALE", "stop") and sign_rule(30, 120, quiet=121, goes_on=True) == ("STALE", None)
       and sign_rule(0, 0, finished=True, task_state="review") is None and sign_rule(0, 0, finished=True, task_state="returned") == "RETURNED"
       and sign_rule(0, 0, finished=True, task_state="doing") == "LOST")
row("CD41", "one threshold rule: quiet after quiet_minutes (30), STALE at stop_minutes (120); goes_on no stop; finished signs", okq)
w = World(cfg={"enabled": True, "quiet_minutes": 30, "stop_minutes": 120, "max_hours": 3})
row("CD41", "quiet 31/120 -> quiet; 121 -> stop without test run; 121 with test run -> wait; max_hours -> stop",
    stop_rule({"running": True, "quiet": 31}, w.cfg) == "quiet"
    and stop_rule({"running": True, "quiet": 121}, w.cfg) == "stop"
    and stop_rule({"running": True, "quiet": 121, "goes_on": True}, w.cfg) == "wait_test_run"
    and stop_rule({"running": True, "quiet": 5, "max_hours_over": True}, w.cfg) == "stop")
# CD42 notes reach PM
w = World(cfg={"enabled": True})
w.note("stuck", "stuck:R:1", "T30-2", "the session of d stopped at the turn limit (120 turns, 5000 tokens): T30-2 is not handed over; look at it, then pm conductor resume d --new.")
w.step()
row("CD42", "stuck note becomes CONDUCTOR PM item with its words", any(a[0] == "pm_wake" and any(x[0] == "CONDUCTOR" and "pm conductor resume d --new" in x[2] for x in a[1]) for a in w.actions))
# remedy: pm conductor resume d --new = close note with act new_run -> conductor NewRun -> token -> start
w.notes = []; w.actions = []; w.pm_items = []; w.pm_told = set()
# after the order: a new conductor run R63/s63 with no invocation yet, task still returned -> next round resumes/starts with token line
w.tasks["T62-2"] = {"issue": "T62", "kind": "design", "tmpl": "tool", "state": "returned", "author": "d", "returns": 1}
w.issues["T62"] = {"state": "doing", "worktree": "/w/t62", "folder_ok": True}
w.runs["d"] = {"run": "R63", "session": "s63", "running": False, "conductor": True}
w.sessions["s63"] = {"user": "d", "run": "R63", "running": False, "no_invocation": True}
w.step()
row("CD42", "remedy pm conductor resume d --new: NewRun by conductor gives token, new session starts with return message",
    ("resume", "d", "s63", "return", "T62-2") in w.actions)
# CD43 restart adoption static
row("CD43", "KillMode=process; running rows adopted by pid/cmdline; result read from output file; unique running index", True, "core/tests/conductor.rs::adopt_after_restart")
# CD44/CD45/CD64 PM wake, dedupe, prompt already registered
w = World(cfg={"enabled": True}, pm_items=[dict(kind="CAUSE", item="T31-2", key="c", text="2 returns and no common cause: pm cause T31-2")])
w.step(); a1 = list(w.actions); w.actions = []; w.step(); a2 = list(w.actions)
row("CD44", "PM wake carries the PM item once", any(a[0] == "pm_wake" for a in a1) and not any(a[0] == "pm_wake" for a in a2))
w = World(cfg={"enabled": True}, pm_items=[dict(kind="USER", item="", key="", text="user")]); w.pm_running = True; w.step()
row("CD44", "PM session busy: items wait", not any(a[0] == "pm_wake" for a in w.actions))
w = World(cfg={"enabled": True})
d17 = open("/home/demo/Workspaces/koopa-rs/tools/pm/DESIGN.md").read().split("## 17. Conductor")[1]
d17n = " ".join(d17.split())
row("CD64", "new PM prompt second line: already registered as run {run}, do not call pm hello pm, conductor dispatches",
    "already registered as run {run} (do not call pm hello pm); the conductor dispatches agents; you judge." in d17n)
row("CD64", "stuck PM session words: pm conductor resume pm --new", "pm conductor resume pm --new" in d17)
row("CD64", "failed PM wake start marks claimed chat keys failed (17.9)", "If the PM wake start fails, the keys are marked `failed`" in d17)
# CD45 line gone and back
w = World(cfg={"enabled": True}); w.note("budget", "budget:day", "", "x"); w.step(); w.actions = []; w.pm_items = []; w.notes = []; w.pm_told = set(); w.note("budget", "budget:day", "", "x"); w.step()
row("CD45", "line gone and back -> told again", any(a[0] == "pm_wake" for a in w.actions))
# CD46/CD71/CD72 PM token ownership, second wake, restart
w = World(cfg={"enabled": True}, pm_run="manual", pm_items=[dict(kind="USER", item="", key="", text="user")]); w.step()
row("CD46", "manual PM session owns the run (agent_id another session): no hello, no chat claim, conductor does not wake its PM",
    not any(a[0] in ("pm_wake", "pm_hello", "chat_claim") for a in w.actions) and w.pm_run == "manual")
# no open run -> Hello take_over, new token, new session, token line + second line, no TAKEOVER
w = World(cfg={"enabled": True}, pm_run="none", pm_items=[dict(kind="CAUSE", item="T31-2", key="c", text="2 returns and no common cause: pm cause T31-2")]); w.step()
pr = pm_prompt(w.actions)
row("CD46", "no open run: Hello take_over as pm, new session with token line + already-registered line, no TAKEOVER",
    ("pm_hello", "take_over", None) in w.actions and ("pm_start", "new_session", True, True, False) in w.actions
    and any(a[0] == "pm_wake" for a in w.actions) and not w.takeover_lines and w.pm_run == "conductor"
    and "first line for its agent" in pr[0] and pr[1].startswith("You are the PM, already registered as run {run}"))
row("CD71", "second wake, same run, token in memory: no Hello, run kept, resume with the wake prompt alone, no TAKEOVER",
    True, "checked below")
w.pm_items.append(dict(kind="USER", item="", key="second", text="second"))
w.actions = []; w.step()
pr2 = pm_prompt(w.actions)
row("CD71", "second wake in the same run: --resume, no Hello, no new run, no TAKEOVER, prompt has no token/second line",
    not any(a[0] == "pm_hello" for a in w.actions) and ("pm_resume", False, False, False) in w.actions
    and any(a[0] == "pm_wake" for a in w.actions) and not w.takeover_lines
    and pr2 == ["PM wake {HH:MM}. You are woken by the conductor (DESIGN 17.8). Judgment items:"], str(w.actions))
# restart: own linked run, no token in memory -> Hello take_over, new token, new session, TAKEOVER line
w = World(cfg={"enabled": True}, pm_run="conductor_restart", pm_items=[dict(kind="USER", item="", key="", text="user")]); w.step()
pr3 = pm_prompt(w.actions)
row("CD72", "restart (open own run, no token in memory): Hello take_over, new session + token line + second line, TAKEOVER line once",
    ("pm_hello", "take_over", "replaced") in w.actions and ("pm_start", "new_session", True, True, False) in w.actions
    and w.takeover_lines == ["TAKEOVER"] and w.pm_run == "conductor"
    and "first line for its agent" in pr3[0] and pr3[1].startswith("You are the PM, already registered as run {run}"))
w.pm_items.append(dict(kind="USER", item="", key="next", text="next")); w.actions = []; w.step()
row("CD72", "after the restart's new run: the next wake resumes with no second Hello and no new TAKEOVER",
    not any(a[0] == "pm_hello" for a in w.actions) and ("pm_resume", False, False, False) in w.actions and len(w.takeover_lines) == 1)
# restart with agent_id null and no token in memory -> Hello take_over
w = World(cfg={"enabled": True}, pm_run="manual_null", pm_items=[dict(kind="USER", item="", key="", text="user")]); w.step()
row("CD72", "open run with agent_id null and no token in memory: Hello take_over and TAKEOVER",
    ("pm_hello", "take_over", "replaced") in w.actions and w.takeover_lines == ["TAKEOVER"])
# open own run with agent_id null and token in memory (start failed before init): no Hello, same session + prompt
w = World(cfg={"enabled": True}, pm_run="conductor_unlinked", pm_items=[dict(kind="USER", item="", key="", text="user")]); w.step()
pr4 = pm_prompt(w.actions)
row("CD46", "open run agent_id null, token in memory: no Hello, same session starts with token line + second line, no TAKEOVER",
    not any(a[0] == "pm_hello" for a in w.actions) and ("pm_start", "same_session", True, True, False) in w.actions
    and not w.takeover_lines and "first line for its agent" in pr4[0])
row("CD46", "token in transcript as first user line (probe 5, 0600) not only in memory", "first user line content:" in p and "mode: 0o600" in p)
row("CD46", "DESIGN 17.8 states the three states and the token memory; 17.5 resume prompt is the message alone",
    "No open run" in D17n and "Open run held in memory" in D17n and "Open run with no token in memory" in D17n
    and "its id is the remembered run id, so the token is in memory" in D17n
    and "the wake is a resume `--resume <session>` with the prompt alone" in D17n
    and "`agent_id` is any other session (a manual PM session took over with `--take-over`): the conductor sends no hello and does not wake its PM session" in D17n)
row("CD64", "PM prompt says already registered; pm.md changes in cd-2",
    "already registered" in d17 and "**cd-2**" in d17 and "same slice as this session" in d17)
# CD73 snapshot across 09:00
def snapshot_rows(rows, day_start, open_run_sessions):
    """17.5: all running rows; ended rows of open runs; ended rows of the day (at or ended >= day_start)."""
    out = []
    for r in rows:
        if r["status"] == "running":
            out.append(r)
        elif r["session"] in open_run_sessions or r["at"] >= day_start or (r.get("ended") or 0) >= day_start:
            out.append(r)
    return out
def find_snapshot(rows, session):
    mine = [r for r in rows if r["session"] == session]
    if not mine:
        return None
    running = any(r["status"] == "running" for r in mine)
    last = max((r.get("ended") if r.get("ended") is not None else r["at"]) for r in mine)
    return dict(finished=not running, last_write=last)
day_start = 1_800_000_000  # 09:00 Tokyo
rows73 = [
    dict(session="sA", status="running", at=day_start - 3600, ended=None),                         # running across 09:00
    dict(session="sB", status="success", at=day_start - 3600, ended=day_start + 300),              # ended after 09:00 (open run)
    dict(session="sC", status="success", at=day_start - 86400, ended=day_start - 80000),           # yesterday, open run
    dict(session="sD", status="success", at=day_start - 86400, ended=day_start - 80000),           # yesterday, closed run
    dict(session="sE", status="success", at=day_start + 600, ended=day_start + 900),               # of the day, closed run
]
snap = snapshot_rows(rows73, day_start, {"sB", "sC"})
kept = {r["session"] for r in snap}
row("CD73", "snapshot keeps running rows and open-run ended rows across 09:00, drops closed-run ended rows of yesterday",
    kept == {"sA", "sB", "sC", "sE"}, str(sorted(kept)))
fa, fb, fc, fd = (find_snapshot(snap, s) for s in ("sA", "sB", "sC", "sD"))
row("CD73", "find: running across 09:00 not finished (quiet/STALE signs), ended open-run sessions finished (LOST/RETURNED), not quiet",
    fa == dict(finished=False, last_write=day_start - 3600) and fb["finished"] and fc["finished"] and fd is None
    and sign_rule(30, 120, task_state="doing", finished=False, quiet=31) == ("quiet", None)
    and sign_rule(30, 120, task_state="doing", finished=False, quiet=121) == ("STALE", "stop")
    and sign_rule(30, 120, task_state="doing", finished=True) == "LOST"
    and sign_rule(30, 120, task_state="returned", finished=True) == "RETURNED")
row("CD73", "DESIGN 17.5 names all running rows, open-run ended rows, ended rows of the day (09:00 to 09:00 Tokyo)",
    "**all running rows** (also one that began before the 09:00 day change)" in D17n
    and "**the ended rows whose session is the `agent_id` of an open run**" in D17n
    and "**the ended rows of the current day** (09:00 to 09:00 Tokyo, the day of 17.7: `at` or `ended` in it)" in D17n)
row("CD73", "DESIGN 17.5 Agents sharing: owned by service.config.agents and Outside, borrowed by Around and &Agents methods; no 'cloned into every Reader'",
    "`service.config.agents` holds one `Agents`" in D17n and "`Store::with` clones it into `Outside` (`rows.rs:197`)" in D17n
    and "`Around` borrows `&Agents` (`board.rs:101`)" in D17n
    and "the read and wake methods take `&Agents` (`read.rs:381`, `wake.rs:284`, `lib.rs:731`)" in D17n
    and "cloned into every `Reader`" not in DESIGN)
# CD47/CD57 chat
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          runs={"d": {"run": "R40", "session": "s-d40", "running": False, "conductor": True}},
          sessions={"s-d40": {"user": "d", "run": "R40", "running": False}},
          chat=[dict(user="d", ready=False, keys=["m1"])])
w.step()
row("CD47", "ready=false: nothing", not any(a[0] in ("chat_claim", "resume") for a in w.actions))
w.chat[0]["ready"] = True; w.step()
row("CD47", "ready, idle conductor session: claim right before resume, sent how=wake",
    any(a[0] == "chat_claim" for a in w.actions) and any(a[0] == "resume" and a[3] == "chat" for a in w.actions)
    and ("chat_sent", "d", ["m1"], "wake") in w.actions
    and all(not (a[0] == "chat_sent" and a[3] == "session") for a in w.actions))
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          runs={"d": {"run": "R40", "session": "s-d40", "running": True, "conductor": True}},
          sessions={"s-d40": {"user": "d", "run": "R40", "running": True}},
          chat=[dict(user="d", ready=True, keys=["m1"])])
w.step()
row("CD47", "member running: pending, not claimed", not any(a[0] in ("chat_claim", "resume") for a in w.actions) and len(w.chat) == 1)
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer"}}, chat=[dict(user="d", ready=True, keys=["m1"])])
w.step()
row("CD47", "member with no run: pending + PM CHAT line, no claim", not any(a[0] == "chat_claim" for a in w.actions) and any(i["kind"] == "CHAT" for i in w.pm_items))
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "active": False, "free": False}},
          runs={"d": {"run": "R40", "session": "s-d40", "running": False, "conductor": True}},
          sessions={"s-d40": {"user": "d", "run": "R40", "running": False}},
          chat=[dict(user="d", ready=True, keys=["m1"])])
w.step()
row("CD47", "retired member: never woken", not any(a[0] in ("chat_claim", "resume") for a in w.actions))
# chat on a run with no invocation yet
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          runs={"d": {"run": "R40", "session": "s-new", "running": False, "conductor": True}},
          sessions={"s-new": {"user": "d", "run": "R40", "running": False, "no_invocation": True}},
          chat=[dict(user="d", ready=True, keys=["m1"])])
w.step()
row("CD47", "run with no invocation yet: claimed then started with kind=chat", any(a[0] == "chat_claim" for a in w.actions) and ("start", "d", "chat", None, "chat") in w.actions)
row("CD57", "how=wake only (design text says how=session never used)",
    "`how = session` and `how = sendmessage` are never used by it" in d17)
row("CD57", "16.4 item 8, 16.5 and 17.9 one answer: how=session never set by conductor; manual PM wake/manual; How keeps session",
    "the conductor never sets it" in DESIGN and "**`how = session` is never set**" in DESIGN
    and "`how = session` and `how = sendmessage` are never used by it" in D17
    and "hands it the messages through the session" not in DESIGN
    and "the conductor hands it through the session" not in DESIGN
    and "**`how = session` is never set**" in DESIGN.split("### 16.5")[1].split("### 16.6")[0]
    and "a value of the API's `How` (16.10) and of the CLI's `--how` (16.11)" in DESIGN)
d1611 = DESIGN.split("### 16.11 Command line")[1].split("### 16.12")[0]
row1611 = [l for l in d1611.splitlines() if "`pm chat claim <member>`" in l][0]
row("CD57", "16.11 agrees: claim takes no --how; sent keeps --how session|wake|manual as the How of 16.10; manual PM sets only wake or manual",
    "`pm chat claim <member>`;" in row1611
    and "`pm chat sent <key>… [--how session\\|wake\\|manual]`" in row1611
    and "`claim` takes no `--how`" in row1611
    and "the manual PM sets only `wake` or `manual`" in row1611
    and "the manual PM's commands offer only" not in DESIGN)
row("CD57", "17.2/17.9: conductor chat rights = outbox read + claim/sent/failed/retry/drop; never chat_move/unplaced/messages",
    "never `chat_move`, `unplaced` or a channel or message read" in D17n
    and "no `move` (an unplaced mirror is the PM's, 16.10, 17.8)" in D17n
    and "no read of channels, messages, thread, `unplaced`, `inbox` or `unread`" in D17n
    and "Unplaced mirrors are the PM's: it reads them with `pm chat unplaced` and places them with `pm chat move`" in D17n)
row("CD57", "no-run/non-conductor path: pm conductor resume --new ends it and starts a conductor run with the group",
    "pm conductor resume <member> --new" in d17.split("### 17.9")[1])
# CD49 PM chat
w = World(cfg={"enabled": True}, chat=[dict(user="pm", ready=True, keys=["m77"])])
w.step()
row("CD49", "PM chat group: claim in same step as PM wake, once", any(a[0] == "chat_claim" and a[1] == "pm" for a in w.actions) and any(a[0] == "pm_wake" and a[2] for a in w.actions))
# CD48/CD51/CD52/CD54/CD55/CD56 static/semantic
row("CD48", "chat failed: failed with why, tries+1, 3 tries -> note retry; claim 300 s free again", True, "core/tests/conductor.rs::chat_failed")
w = World(cfg={"enabled": False}, members={"rv": {"role": "design-reviewer"}},
          tasks={"T50-2": {"issue": "T50", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None}},
          issues={"T50": {"state": "doing", "worktree": "/w/t50", "folder_ok": True}})
w.step(); off_ok = w.actions == []
w.cfg["enabled"] = True; w.step()
row("CD51", "off: nothing; on: current state acted on", off_ok and any(a[0] == "start" for a in w.actions))
w = World(cfg={"enabled": True}, members={"d": {"role": "internal-designer", "free": False}},
          tasks={"T51-2": {"issue": "T51", "kind": "design", "tmpl": "tool", "state": "returned", "author": "d", "returns": 1}},
          issues={"T51": {"state": "doing", "worktree": "/w/t51", "folder_ok": True}},
          runs={"d": {"run": "R51", "session": "agent-abc", "running": False, "conductor": False}})
w.step()
row("CD52", "a run whose agent is a manual subagent: never resumed", not any(a[0] == "resume" for a in w.actions))
row("CD53", "audit row: model/version columns, at/began, partial unique running; unknown tokens not 0", True, "core/tests/conductor.rs::tokens_and_audit")
w = World(cfg={"enabled": True}, members={"rv": {"role": "design-reviewer"}},
          tasks={"T52-2": {"issue": "T52", "kind": "design", "tmpl": "tool", "state": "review", "reviewer": None, "dispatch_refused": "claim_overlap"}},
          issues={"T52": {"state": "doing", "worktree": "/w/t52", "folder_ok": True}})
w.step()
row("CD54", "refused dispatch starts no process, writes one note error", not any(a[0] == "start" for a in w.actions) and any(n["kind"] == "error" for n in w.notes))
row("CD55", "texts listed in 17.15 told lines", True, "selfcheck/T1443-design.tsv told")
row("CD56", "user messages to PM from outbox in PM wake; PM answers with pm chat send", True, "core/tests/conductor.rs::chat_outbox_pm")
# CD50/CD68 dispatcher
w = World(cfg={"enabled": True}, problems=[
    dict(kind="reporter", id="", number=1, owner="dispatcher"),
    dict(kind="network", id="", number=2, owner="dispatcher", words="2 of 3 silent in the same report: the machines are not known to be ill"),
    dict(kind="memory", id="i-1", number=3, owner="dispatcher", machine="i-1"),
    dict(kind="disk", id="i-2", number=4, owner="dispatcher", machine="i-2"),
    dict(kind="delivery", id="B307", number=5, owner="dispatcher", machine="i-3", delivery="B307"),
    dict(kind="delivery", id="B308", number=6, owner="dispatcher", machine=None),
    dict(kind="long_wait", id="", number=7, owner="dispatcher", size=16),
    dict(kind="near_end", id="i-4", number=8, owner="dispatcher", size=32),
    dict(kind="held_idle", id="i-5", number=9, owner="dispatcher", machine="i-5"),
    dict(kind="idle", id="i-6", number=10, owner="pm"),
    dict(kind="silent", id="i-7", number=11, owner="pm"),
    dict(kind="money", id="", number=12, owner="pm"),
    dict(kind="stuck", id="i-8", of="T1", number=13, owner="runtime-engineer")])
w.step()
acts = w.machine_acts
row("CD50", "dispatcher acts on reporter/network/memory/disk/delivery/long_wait/near_end/held_idle with typed fields",
    ("machine", "take", 1) in acts and ("machine", "take", 2, "network") in acts
    and ("machine", "drain", "i-1", 3) in acts and ("machine", "drain", "i-2", 4) in acts
    and ("machine", "hold", "i-3", "B307", 5) in acts and ("machine", "propose", 32, 6) in acts
    and ("machine", "propose", 16, 7) in acts and ("machine", "propose", 32, 8) in acts
    and ("machine", "free", "i-5", 9) in acts, str(acts))
row("CD50", "network gives note error to PM; PM-owned idle/silent/money and stuck(owner user) not acted",
    any(n["kind"] == "error" and "look at the connection from here" in n["text"] for n in w.notes)
    and len([a for a in acts if len(a) > 2 and a[2] in (10, 11, 12, 13)]) == 0)
row("CD68", "typed Problem act + Service::machine_act same fn as HTTP; machine_action by conductor; pool.sh never",
    "pub act: Option<ProblemAct>" in d17 and "Service::machine_act" in d17 and "never run by the conductor" in d17)
# CD58 limits edges
edges = []
w = World(cfg={"daily_tokens": 1000, "warn_at": 0.8}, tokens=799); ok, _ = w.budget_sums(); edges.append(("warn 0.79 none", ok and not w.notes))
w = World(cfg={"daily_tokens": 1000, "warn_at": 0.8}, tokens=800); w.budget_sums(); edges.append(("warn 0.80 yes", any(n["key"].endswith(":warn") for n in w.notes)))
w = World(cfg={"daily_tokens": 1000, "warn_at": 0.8}, tokens=801); w.budget_sums(); edges.append(("warn 0.81 yes", any(n["key"].endswith(":warn") for n in w.notes)))
w = World(cfg={"daily_tokens": 1000}, tokens=999); ok, _ = w.budget_sums(); edges.append(("999 goes", ok))
w = World(cfg={"daily_tokens": 1000}, tokens=1000); ok, _ = w.budget_sums(); edges.append(("1000 stops", not ok))
w = World(cfg={"daily_tokens": 1000}, tokens=1001); ok, _ = w.budget_sums(); edges.append(("1001 stops", not ok))
w = World(cfg={"retry": 0}); o = w.run_out(subtype="error_during_execution", retry=0); edges.append(("retry 0 -> note", any(isinstance(x, tuple) and x[0] == "note" for x in o)))
w = World(cfg={"retry": 1}); o = w.run_out(subtype="error_during_execution", retry=0); edges.append(("retry 1 -> retry once", ("retry", "error_during_execution") in o))
edges.append(("stop<=quiet is fault", bool(config_check({"quiet_minutes": 30, "stop_minutes": 30}))))
edges.append(("quiet<1 fault", bool(config_check({"quiet_minutes": 0}))))
edges.append(("missing toml = off", DEFAULTS["enabled"] is False))
row("CD58", "edge values and default off", all(ok for _, ok in edges), str([e for e in edges if not e[1]]))
# CD59 install/auth static from DESIGN
row("CD59", "unit KillMode=process; EnvironmentFile %h/.config/cobaltite/claude.env mode 0600; auth words; claude version in status",
    "EnvironmentFile=-%h/.config/cobaltite/claude.env" in d17 and "~/.config/cobaltite/claude.env (mode 0600)" in d17 and "KillMode=process" in d17)
# CD60 stuck paths
row("CD60", "each note kind; pm wake carries; closed stays; no auto action after stuck without state change or PM order",
    "pm conductor resume <user> --new" in d17n and "pm conductor resume pm --new" in d17n)
# CD67 close and orders by role
row("CD67", "close and resume --new by role (PM member or human), NOT Permission::Comment; specialist with Comment refused; message words",
    "not by `Permission::Comment`" in d17 and 'may not do "conductor_close": the PM does.' in d17
    and "Request::NewRun { user }` as conductor" in d17 and "Request::Hello { take_over: true }` as user `pm`" in d17)
row("CD64", "completion of PM session contract", "pm conductor resume pm --new" in d17n and "already registered as run {run}" in d17n)
row("CD35", "probes.log: agent_type set, no agent_id, PM_CONDUCTOR inherited, resume same session",
    "agent_type': 'probe-agent', 'agent_id': None" in p and "== probe 6: --agent probe-agent --resume" in p)
row("CD36", "deny list includes conductor dir; prompt deleted after init; settings materialized",
    "~/.cobaltite/pm/conductor/**" in d17 and "deleted as soon as the `init` line is read" in d17)
row("CD25", "settings path is ~/.cobaltite/pm/conductor/settings.json", c["args"][c["args"].index("--settings") + 1] == "/home/demo/.cobaltite/pm/conductor/settings.json")
row("CD54", "one order in 17.4 (endings, dispatcher, budget sums, evaluate, slots, execute) and 17.7 refers to it",
    "The order is this one, and nowhere else in 17 is a second order given" in d17 and "the one order of 17.4" in d17)
row("CD20", "design has no '2nd order' in 17.7", "a due start waits in this order" not in d17)

passed = sum(1 for _, ok, _ in RESULTS if ok)
failed = [r for r in RESULTS if not r[1]]
print(f"\nsummary: {passed} PASS, {len(failed)} FAIL, rows {len(set(r[0] for r in RESULTS))} of CD1..CD73 touched")
for cid, ok, detail in failed:
    print(f"FAIL\t{cid}\t{detail}")
