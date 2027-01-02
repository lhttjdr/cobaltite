#!/usr/bin/env python3
"""The rule model of the wake watchdog (tools/pm/DESIGN.md 6.1a, T1456).

Each case WF-001..WF-076 builds a synthetic world (issues, tasks, flags, links, deliveries, clock) and runs the
rules of 6.1a as they are written there; expected lines are written out by hand from DESIGN 6.1a, never from
the model's own output. `check_design()` reads DESIGN 6.1a back (threshold table, KINDS list, skill blocks).
No token, no service, no file is written by a case."""

import os
import re
import time

HERE = os.path.dirname(os.path.abspath(__file__))
LEDGER = os.path.dirname(os.path.dirname(HERE))
REPO = os.path.dirname(os.path.dirname(LEDGER))

WATCH = {
    "review": 300,
    "returned": 600,
    "lost": 600,
    "blocked": 3600,
    "joined": 3600,
    "hard_stop": 3600,
    "todo_high": 86400,
    "review_role": 3600,
    "moved_on": 600,
}

KINDS = [
    "SWITCH", "FOREIGN", "BACKUP", "COPY", "FILES", "REPORTS", "SEARCH", "AGENTS",
    "TYPES", "WORKFLOW", "SURFACES", "PEOPLE", "AGENT", "EPICS", "TAKEOVER", "MACHINE",
    "STALE-BLOCK", "REVIEW", "RETURNED", "LOST", "STALE", "PUSH-WAIT", "BOX", "NOBODY",
    "SURFACE", "BLOCKED", "RESUME", "CHAT", "CHAT-UNPLACED", "TODO-HIGH", "DEAD-RUN",
    "NO-REPORT", "UNPLACED", "RED", "CAUSE", "CLOSE", "JOIN", "GOAL", "REPORT", "PAUSED",
]

OVER = {"done", "dropped", "skipped", "unrecorded"}
T0 = 1_790_000_000  # UTC seconds; hhmm() renders it as 13:33


def how_long(sec):
    minutes = sec // 60
    if minutes < 120:
        return f"{minutes} min"
    hours, rest = divmod(minutes, 60)
    return f"{hours} h" if rest == 0 else f"{hours} h {rest} min"


def hhmm(at):
    return time.strftime("%H:%M", time.gmtime(at))


def world(now=T0):
    return {
        "now": now, "issues": {}, "tasks": {}, "flags": [], "deliveries": {},
        "reasons": {}, "after": {},
    }


def add_issue(w, iid, state="blocked", priority=None, state_since=None, joined_commit=None,
              joined_at=0, links=None, children=None, next_task=None, next_key=""):
    w["issues"][iid] = {
        "state": state, "priority": priority, "state_since": T0 if state_since is None else state_since,
        "joined_commit": joined_commit, "joined_at": joined_at,
        "links": links or [], "children": children or [],
        "next_task": next_task, "next_key": next_key,
    }
    return iid


def add_task(w, tid, state="doing", since=None, author="alice", key="study", **kw):
    t = {
        "state": state, "since": T0 if since is None else since, "author": author, "key": key,
        "turn": True, "returns": 0, "last_author": None, "no_author": False,
        "reviewer": None, "reviewer_assigned": False, "agent_linked": True, "agent_finished": False,
        "last_activity": 0, "quiet_min": 0, "test_run": False, "free": [], "turn_since": None,
    }
    t.update(kw)
    w["tasks"][tid] = t
    return tid


def add_flag(w, item, reason, since=None, on_item=None, user=None, comment=None, words=None):
    w["flags"].append({
        "item": item, "reason": reason, "since": T0 if since is None else since,
        "on_item": on_item, "user": user, "comment": comment, "words": words,
    })


def add_delivery(w, did, state="open", stop_at=0, contains=None):
    w["deliveries"][did] = {"state": state, "stop_at": stop_at, "contains": contains or []}
    return did


def over_target(w, tid):
    if tid in w["issues"]:
        return w["issues"][tid]["state"] in ("done", "dropped", "merge-queue")
    if tid in w["deliveries"]:
        return w["deliveries"][tid]["state"] in ("pushed", "given_up")
    if tid in w["tasks"]:
        return w["tasks"][tid]["state"] in OVER
    return False


def state_word(w, tid):
    if tid in w["issues"]:
        return w["issues"][tid]["state"]
    if tid in w["deliveries"]:
        return w["deliveries"][tid]["state"].replace("_", " ")
    if tid in w["tasks"]:
        return w["tasks"][tid]["state"]
    return "?"


def why_of(w, item):
    for flag in reversed(w["flags"]):
        if flag["item"] == item:
            return flag["reason"]
    return w["reasons"].get(item, "no reason is told")


def blocked_lines(w, item):
    now = w["now"]
    issues, tasks = w["issues"], w["tasks"]
    flag = next((f for f in w["flags"] if f["item"] == item), None)
    is_issue = item in issues
    is_task = item in tasks

    def hint():
        if is_issue:
            return f'pm state {item} doing --why "…"'
        author = tasks[item].get("author")
        return f"pm resume {author}" if author else f"pm dispatch {item}"

    if is_issue and issues[item]["state"] == "blocked":
        iss = issues[item]
        since = iss.get("state_since", 0)
        links = iss.get("links", [])
        counting = [(to, until) for to, until in links
                    if until is None or since == 0 or until >= since]
        open_links = [(to, until) for to, until in links
                      if until is None and not over_target(w, to)]
        open_children = [(cid, st) for cid, st in iss.get("children", []) if st not in OVER]
        if counting and not open_links and not open_children:
            parts = []
            for to, until in counting:
                parts.append(f"{to} (waived)" if until is not None
                             else f"{to} ({state_word(w, to)})")
            text = f"waits for {', '.join(parts)}: the block is stale; {hint()}"
            return [("STALE-BLOCK", item, "", since, text)]
        if open_links or open_children:
            open_list = sorted([f"{to} ({state_word(w, to)})" for to, _ in open_links]
                               + [f"{cid} ({st})" for cid, st in open_children])
            why = why_of(w, item)
            return [("PAUSED", item, "", since, f"{why}; waits for {', '.join(open_list)}")]
    if flag:
        since = flag.get("since", 0)
        why = flag["reason"]
        age = now - since if since > 0 else None
        if flag.get("on_item"):
            on = flag["on_item"]
            if over_target(w, on):
                return [("RESUME", item, "", since, f"{on} is done: 受阻 can be taken away ({why})")]
            return [("PAUSED", item, "", since, f"{why}; waits for {on}")]
        if flag.get("comment") or flag.get("user") == "human":
            target = flag.get("user") if flag.get("user") else f"#{flag['comment']}"
            return [("BLOCKED", item, "", since, f"{why}; waits for {target}")]
        if flag.get("user") or flag.get("words"):
            target = flag.get("user") or flag["words"]
            if age is not None and age > WATCH["blocked"]:
                return [("STALE-BLOCK", item, "", since,
                         f"blocked for {how_long(age)}: {why}; waits for {target}; {hint()}")]
            return [("BLOCKED", item, "", since, f"{why}; waits for {target}")]
    if is_task and tasks[item]["state"] == "blocked":
        t = tasks[item]
        since = t.get("since", 0)
        why = why_of(w, item)
        age = now - since if since > 0 else None
        who = t.get("author") or "nobody"
        if age is not None and age > WATCH["blocked"]:
            return [("STALE-BLOCK", item, "", since,
                     f"blocked for {how_long(age)}: {who}: {why}; {hint()}")]
        return [("BLOCKED", item, "", since, f"{who}: {why}")]
    since = issues[item].get("state_since", 0) if is_issue else (
        tasks[item].get("since", 0) if is_task else (flag or {}).get("since", 0))
    return [("BLOCKED", item, "", since, why_of(w, item))]


def wake(w):
    now = w["now"]
    lines = []
    for tid, t in w["tasks"].items():
        if not t.get("turn", True):
            continue
        st = t["state"]
        if st == "blocked":
            continue
        if st == "returned":
            since = t["since"]
            if since > 0 and now - since > WATCH["returned"]:
                age = how_long(now - since)
                n = t.get("returns", 0)
                if t.get("author"):
                    text = f"returned {age} ago, {n} returns, {t['author']} has not begun: pm resume {t['author']}"
                else:
                    was = f"; was {t['last_author']}" if t.get("last_author") else ""
                    text = f"returned {age} ago, {n} returns, nobody at it{was}: pm dispatch {tid}"
                lines.append(("RETURNED", tid, t["key"], since, text))
            continue
        reviewer_empty = t.get("reviewer_assigned") is False
        waits_reviewer = reviewer_empty and (st == "review" or (t.get("no_author") and st != "blocked"))
        if waits_reviewer:
            since = t["since"] if st == "review" else (t.get("turn_since") or t["since"])
            if since > 0 and now - since > WATCH["review"]:
                free = ", ".join(t.get("free", []))
                freew = f"free: {free}" if free else "nobody is free"
                text = f"waits for a reviewer for {how_long(now - since)}; {freew}; pm dispatch {tid}"
                lines.append(("REVIEW", tid, t["key"], since, text))
            continue
        if st == "doing":
            author = t.get("author")
            if author is None:
                lines.append(("NOBODY", tid, t["key"], t["since"],
                              "in work, and its next task has no author"))
                continue
            if t.get("agent_finished"):
                lines.append(("LOST", tid, t["key"], t.get("last_activity", 0),
                              f"{author}: its agent ended without a hand-over: pm resume {author}"))
                continue
            if not t.get("agent_linked"):
                since = t["since"]
                if since > 0 and now - since > WATCH["lost"]:
                    lines.append(("LOST", tid, t["key"], since,
                                  f"{author}: no agent has taken it up since {hhmm(since)}: start it, or pm resume {author} --new"))
                continue
            quiet = t.get("quiet_min", 0)
            if quiet > 120 and not t.get("test_run", False):
                lines.append(("STALE", tid, t["key"], t.get("last_activity", 0),
                              f"{author}, no activity for {quiet} minutes: pm resume {author}"))
    for iid, iss in w["issues"].items():
        if iss["state"] == "merge-queue" and iss.get("joined_commit"):
            at = iss.get("joined_at", 0)
            if at > 0 and now - at > WATCH["joined"]:
                commit = iss["joined_commit"][:10]
                deliv = next((d for d, dd in w["deliveries"].items()
                              if dd["state"] == "open" and iid in dd.get("contains", [])), None)
                hint = f"pm check {deliv}" if deliv else "pm delivery open"
                lines.append(("PUSH-WAIT", iid, "", at,
                              f"joined {commit} {how_long(now - at)} ago, not pushed: {hint}"))
    for did, d in w["deliveries"].items():
        if d["state"] != "open":
            continue
        stop = d.get("stop_at", 0)
        if stop <= 0:
            continue
        if now >= stop:
            lines.append(("BOX", did, "", stop,
                          f"its hard stop was {hhmm(stop)}: take out what is not green; pm check {did}"))
        elif stop - now <= WATCH["hard_stop"]:
            lines.append(("BOX", did, "", stop,
                          f"its hard stop is {hhmm(stop)}, in {how_long(stop - now)}: push it or take out what is not green; pm check {did}"))
    blocked = []
    for iid, iss in w["issues"].items():
        if iss["state"] == "blocked" or any(f["item"] == iid for f in w["flags"]):
            blocked.append(iid)
    for tid, t in w["tasks"].items():
        if t["state"] == "blocked" or any(f["item"] == tid for f in w["flags"]):
            blocked.append(tid)
    for item in sorted(set(blocked), key=lambda x: (len(x), x)):
        lines.extend(blocked_lines(w, item))
    for iid, iss in w["issues"].items():
        if iss["state"] != "todo" or iss.get("priority") != "high":
            continue
        since = iss.get("state_since", 0)
        if since <= 0 or now - since <= WATCH["todo_high"]:
            continue
        waits_open = any(until is None and not over_target(w, to)
                         for to, until in iss.get("links", []))
        if waits_open:
            continue
        age = how_long(now - since)
        task = iss.get("next_task")
        if task:
            text = f"high priority, todo for {age}, not dispatched: pm dispatch {task}"
        else:
            text = f'high priority, todo for {age}, not dispatched: pm state {iid} doing --why "…"'
        lines.append(("TODO-HIGH", iid, iss.get("next_key", ""), since, text))
    lines.sort(key=lambda l: KINDS.index(l[0]) if l[0] in KINDS else len(KINDS))
    return lines


def shown(w):
    return [f"{kind} {item}: {text}" for kind, item, _key, _since, text in wake(w)]


# ---- the cases -------------------------------------------------------------

def review_world(**kw):
    w = world()
    add_task(w, "T0001-1", state="review", since=T0, author="alice", key="study")
    w["tasks"]["T0001-1"].update(kw)
    return w


def c001():
    w = review_world(free=["bob"])
    w["now"] = T0 + 299
    return shown(w)


def c002():
    w = review_world(free=["bob"])
    w["now"] = T0 + 300
    return shown(w)


def c003():
    w = review_world(free=["bob"])
    w["now"] = T0 + 301
    return shown(w)


def c004():
    w = review_world(free=[])
    w["now"] = T0 + 301
    return shown(w)


def c005():
    w = review_world(reviewer="bob", reviewer_assigned=True)
    w["now"] = T0 + 26 * 3600
    return shown(w)


def c006():
    w = world()
    add_task(w, "T0002-1", state="todo", since=T0 - 86400, author=None, key="review",
             no_author=True, turn_since=T0)
    w["now"] = T0 + 301
    return shown(w)


def c007():
    w = world()
    add_task(w, "T0002-1", state="todo", since=T0 - 86400, author=None, key="review",
             no_author=True, turn=False)
    w["now"] = T0 + 301
    return shown(w)


def c008():
    w = review_world(free=["bob"])
    w["now"] = T0 + 26 * 3600
    return shown(w)


def c009():
    w = world()
    add_task(w, "T0001-1", state="returned", since=T0, author="alice", returns=1)
    w["now"] = T0 + 599
    return shown(w)


def c010():
    w = world()
    add_task(w, "T0001-1", state="returned", since=T0, author="alice", returns=1)
    w["now"] = T0 + 601
    return shown(w)


def c011():
    w = world()
    add_task(w, "T0001-1", state="returned", since=T0, author=None, returns=1, last_author="bob")
    w["now"] = T0 + 601
    return shown(w)


def c012():
    w = world()
    add_task(w, "T0001-1", state="returned", since=T0, author="alice", returns=1,
             agent_finished=True, agent_linked=True)
    w["now"] = T0 + 601
    return shown(w)


def c013():
    w = world()
    add_task(w, "T0001-1", state="returned", since=T0, author="alice", returns=1,
             agent_finished=True)
    w["now"] = T0 + 599
    return shown(w)


def c014():
    w = world()
    add_task(w, "T0001-1", state="returned", since=T0, author=None, returns=0)
    w["now"] = T0 + 601
    return shown(w)


def c015():
    w = world()
    add_task(w, "T0001-1", state="returned", since=T0, author="alice", returns=1)
    w["now"] = T0 + 2 * 3600 + 5 * 60
    return shown(w)


def c016():
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author="alice", agent_linked=False)
    w["now"] = T0 + 600
    return shown(w)


def c017():
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author="alice", agent_linked=False)
    w["now"] = T0 + 601
    return shown(w)


def c018():
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author="alice", agent_finished=True,
             last_activity=T0 + 10)
    w["now"] = T0 + 10
    return shown(w)


def c019():
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author="alice", quiet_min=30)
    w["now"] = T0 + 30 * 60
    return shown(w)


def c020():
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author="alice", quiet_min=121)
    w["now"] = T0 + 121 * 60
    return shown(w)


def c021():
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author="alice", quiet_min=121, test_run=True)
    w["now"] = T0 + 121 * 60
    return shown(w)


def c022():
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author=None, returns=0)
    w["now"] = T0 + 10
    return shown(w)


def blocked_issue(links, **kw):
    w = world()
    add_issue(w, "T0002", state="blocked", state_since=T0, links=links)
    w["reasons"]["T0002"] = "the dependency"
    w.update({k: v for k, v in kw.items() if k in ("now",)})
    return w


def c023():
    w = blocked_issue([("T0001", None)])
    add_issue(w, "T0001", state="done")
    return shown(w)


def c024():
    w = blocked_issue([("T0001", None)])
    add_issue(w, "T0001", state="merge-queue")
    return shown(w)


def c025():
    w = blocked_issue([("B001", None)])
    add_delivery(w, "B001", state="pushed")
    return shown(w)


def c026():
    w = blocked_issue([("B001", None)])
    add_delivery(w, "B001", state="given_up")
    return shown(w)


def c027():
    w = blocked_issue([("T0001", None)])
    add_issue(w, "T0001", state="dropped")
    return shown(w)


def c028():
    w = blocked_issue([("T0001", None)])
    add_issue(w, "T0001", state="doing")
    return shown(w)


def c029():
    w = blocked_issue([("T0001", None), ("T0003", None)])
    add_issue(w, "T0001", state="done")
    add_issue(w, "T0003", state="doing")
    return shown(w)


def c030():
    w = blocked_issue([("T0001", T0 + 60)])
    add_issue(w, "T0001", state="doing")
    return shown(w)


def c031():
    w = blocked_issue([("T0001", T0 - 60)])
    add_issue(w, "T0001", state="doing")
    return shown(w)


def c032():
    w = world()
    add_issue(w, "T0003", state="blocked", state_since=T0 - 10 * 86400)
    add_flag(w, "T0003", "要有人在桌面窗口里操作", since=T0 - 10 * 86400)
    return shown(w)


def c033():
    w = world()
    add_issue(w, "T0003", state="blocked", state_since=T0 - 10 * 86400)
    w["reasons"]["T0003"] = "which page holds?"
    return shown(w)


def c034():
    w = world()
    add_task(w, "T0001-1", state="blocked", since=T0, author="alice")
    w["reasons"]["T0001-1"] = "no manual"
    w["now"] = T0 + 59 * 60
    return shown(w)


def c035():
    w = world()
    add_task(w, "T0001-1", state="blocked", since=T0, author="alice")
    w["reasons"]["T0001-1"] = "no manual"
    w["now"] = T0 + 61 * 60
    return shown(w)


def c036():
    w = world()
    add_task(w, "T0001-1", state="blocked", since=T0, author=None)
    w["reasons"]["T0001-1"] = "no manual"
    w["now"] = T0 + 61 * 60
    return shown(w)


def flag_doing(**kw):
    w = world()
    add_issue(w, "T0002", state="doing", state_since=T0 - 86400)
    add_flag(w, "T0002", "same file", since=T0, **kw)
    return w


def c037():
    w = flag_doing(on_item="T0001")
    add_issue(w, "T0001", state="doing")
    w["now"] = T0 + 61 * 60
    return shown(w)


def c038():
    w = flag_doing(on_item="T0001")
    add_issue(w, "T0001", state="done")
    return shown(w)


def c039():
    w = flag_doing(comment=5120)
    w["now"] = T0 + 61 * 60
    return shown(w)


def c040():
    w = flag_doing(user="human")
    w["now"] = T0 + 61 * 60
    return shown(w)


def c041():
    w = flag_doing(user="pm")
    w["now"] = T0 + 59 * 60
    return shown(w)


def c042():
    w = flag_doing(user="pm")
    w["now"] = T0 + 61 * 60
    return shown(w)


def c043():
    w = world()
    add_task(w, "T0001-1", state="todo", since=T0, author="alice")
    add_flag(w, "T0001-1", "waits for a machine", since=T0, words="a pool machine")
    w["now"] = T0 + 61 * 60
    return shown(w)


def c044():
    w = flag_doing()
    return shown(w)


def c045():
    w = world()
    add_issue(w, "T0002", state="blocked", state_since=T0, children=[("T0003", "doing")])
    w["reasons"]["T0002"] = "cut"
    return shown(w)


def c046():
    w = world()
    add_issue(w, "T1373", state="blocked", state_since=T0, links=[("T1265", None)])
    add_issue(w, "T1265", state="done")
    add_flag(w, "T1373", "等您回答：动态加载还是静态链接？", since=T0)
    return shown(w)


def c047():
    w = world()
    add_issue(w, "T0002", state="blocked", state_since=T0, links=[("T0001", None)])
    add_issue(w, "T0001", state="doing")
    add_flag(w, "T0002", "等您回答", since=T0, comment=5120)
    return shown(w)


def merged(commit="19ead82d3d", joined_at=T0, joined=True):
    w = world()
    add_issue(w, "T1406", state="merge-queue", state_since=T0 - 3600,
              joined_commit=commit if joined else None, joined_at=joined_at)
    return w


def c048():
    w = merged()
    w["now"] = T0 + 59 * 60
    return shown(w)


def c049():
    w = merged()
    w["now"] = T0 + 61 * 60
    return shown(w)


def c050():
    w = merged()
    add_delivery(w, "B315", state="open", stop_at=T0 + 10 * 3600, contains=["T1406"])
    w["now"] = T0 + 61 * 60
    return shown(w)


def c051():
    w = merged(joined=False)
    w["now"] = T0 + 61 * 60
    return shown(w)


def c052():
    w = merged(joined=False)
    w["now"] = T0 + 61 * 60
    return shown(w)


def delivery_world(stop_at):
    w = world()
    add_delivery(w, "B001", state="open", stop_at=stop_at)
    return w


def c053():
    w = delivery_world(T0 + 61 * 60)
    w["now"] = T0
    return shown(w)


def c054():
    w = delivery_world(T0 + 60 * 60)
    w["now"] = T0
    return shown(w)


def c055():
    w = delivery_world(T0)
    w["now"] = T0
    return shown(w)


def c056():
    w = delivery_world(0)
    w["now"] = T0 + 100 * 3600
    return shown(w)


def todo_world(since, **kw):
    w = world()
    add_issue(w, "T0002", state="todo", priority="high", state_since=since,
              next_task="T0002-1", next_key="study")
    w["issues"]["T0002"].update(kw)
    return w


def c057():
    w = todo_world(T0, next_task="T0002-1", next_key="study")
    w["now"] = T0 + 23 * 3600 + 59 * 60
    return shown(w)


def c058():
    w = todo_world(T0, next_task="T0002-1", next_key="study")
    w["now"] = T0 + 24 * 3600
    return shown(w)


def c059():
    w = todo_world(T0, next_task="T0002-1", next_key="study")
    w["now"] = T0 + 24 * 3600 + 1
    return shown(w)


def c060():
    w = todo_world(T0, next_task="T0002-1", next_key="study")
    w["now"] = T0 + 24 * 3600 + 60
    return shown(w)


def c061():
    w = todo_world(T0, next_task="T0002-1", next_key="study", links=[("T0001", None)])
    add_issue(w, "T0001", state="doing")
    w["now"] = T0 + 25 * 3600
    return shown(w)


def c062():
    w = todo_world(T0, next_task="T0002-1", next_key="study", links=[("T0001", None)])
    add_issue(w, "T0001", state="done")
    w["now"] = T0 + 25 * 3600
    return shown(w)


def c063():
    # after links are ordering only and do not hide the issue (the model has no `after` gate).
    w = todo_world(T0, next_task="T0002-1", next_key="study")
    w["after"]["T0002"] = [("T0001", None)]
    add_issue(w, "T0001", state="doing")
    w["now"] = T0 + 25 * 3600
    return shown(w)


def c064():
    w = world()
    add_issue(w, "T0002", state="todo", priority="medium", state_since=T0,
              next_task="T0002-1", next_key="study")
    w["now"] = T0 + 25 * 3600
    return shown(w)


def c065():
    w = world()
    add_issue(w, "T0002", state="doing", priority="high", state_since=T0,
              next_task="T0002-1", next_key="study")
    w["now"] = T0 + 25 * 3600
    return shown(w)


def c066():
    # missing claims refuse a dispatch, but the issue is still todo and not dispatched.
    w = todo_world(T0, next_task="T0002-1", next_key="study")
    w["now"] = T0 + 25 * 3600
    return shown(w)


def c067():
    w = todo_world(T0, next_task="T0002-1", next_key="study")
    w["now"] = T0 + 25 * 3600
    return shown(w)


def c068():
    w = todo_world(T0, next_task=None, next_key="")
    w["now"] = T0 + 25 * 3600
    return shown(w)


def c069():
    w = todo_world(T0, next_task="T0002-1", next_key="study", children=[("T0003", "doing")])
    w["now"] = T0 + 25 * 3600
    return shown(w)


def c070():
    w = todo_world(0, next_task="T0002-1", next_key="study")
    w["now"] = T0 + 100 * 3600
    return shown(w)


def c077():
    w = world()
    add_issue(w, "T1168", state="blocked", state_since=T0 - 27 * 3600)
    add_flag(w, "T1168", "暂停：先做更急的", since=T0 - 27 * 3600)
    add_task(w, "T1168-2", state="returned", since=T0 - 27 * 3600, author=None,
             key="design", returns=1, last_author="bob")
    w["now"] = T0
    return shown(w)


def c078():
    w = world()
    add_issue(w, "T0010", state="blocked", state_since=T0 - 3600)
    add_flag(w, "T0010", "暂停", since=T0 - 3600)
    add_task(w, "T0010-1", state="review", since=T0, author="alice", key="code",
             reviewer_assigned=False, free=["bob"])
    w["now"] = T0 + 301
    return shown(w)


# ---- design and helper checks ---------------------------------------------

def design_text():
    with open(os.path.join(REPO, "tools/pm/DESIGN.md"), encoding="utf8") as f:
        return f.read()


def section_61a(text):
    start = text.index("### 6.1a The wake watchdog")
    end = text.index("### 6.2 Work in progress", start)
    return text[start:end]


def c071():
    idx = {k: i for i, k in enumerate(KINDS)}
    checks = [
        len(KINDS) == 40,
        idx["STALE-BLOCK"] < idx["BLOCKED"],
        idx["REVIEW"] < idx["BLOCKED"],
        idx["RETURNED"] < idx["BLOCKED"],
        idx["LOST"] < idx["BLOCKED"],
        idx["STALE"] < idx["BLOCKED"],
        idx["PUSH-WAIT"] < idx["BLOCKED"],
        idx["BOX"] < idx["BLOCKED"],
        idx["TODO-HIGH"] < idx["DEAD-RUN"],
        idx["SURFACE"] == idx["NOBODY"] + 1,
        idx["SURFACES"] == idx["WORKFLOW"] + 1,
        idx["CHAT"] > idx["RESUME"],
        idx["CHAT"] < idx["DEAD-RUN"],
        idx["CHAT-UNPLACED"] < idx["DEAD-RUN"],
        idx["PAUSED"] == 39,
    ]
    return {"all": all(checks), "failed": [i for i, ok in enumerate(checks) if not ok]}


def c072():
    return [how_long(3600), how_long(7200), how_long(86401), how_long(86460),
            how_long(301), how_long(61 * 60)]


def c073():
    sec = section_61a(design_text())
    found = {}
    for line in sec.splitlines():
        m = re.match(r"\| `([a-z_]+)` \| (\d+) \|", line)
        if m:
            found[m.group(1)] = int(m.group(2))
    return found


def c074():
    sec = section_61a(design_text())
    m = re.search(r"`(SWITCH, FOREIGN[^`]+)`", sec)
    names = [n.strip() for n in m.group(1).split(",")] if m else []
    return names


def c075():
    sec = section_61a(design_text())
    blocks = re.findall(r"```\n(.*?)\n```", sec, re.S)
    pm_skill = open(os.path.join(REPO, ".claude/skills/pm-service/SKILL.md"), encoding="utf8").read()
    tf_skill = open(os.path.join(REPO, ".claude/skills/task-flow/SKILL.md"), encoding="utf8").read()
    old_pm = "- `wake` at every dispatch round and progress report: each line is dealt with in the same round."
    old_tf1 = "1. `$PM wake` says what waits for you, `$PM next [<delivery>]` for each task what comes next."
    old_tf4 = "4. Dispatch the next task of the issue at once. A review waiting without a reviewer is the PM's delay."
    return {
        "blocks": len(blocks),
        "pm_ok": len(blocks) > 0 and "every line is handled in the same round" in blocks[0]
                 and "pm wake --all" in blocks[0],
        "tf1_ok": len(blocks) > 1 and "`$PM wake --all`" in blocks[1] and "same round" in blocks[1],
        "tf4_ok": len(blocks) > 2 and "5 minutes" in blocks[2] and "REVIEW" in blocks[2],
        "old_pm_in_file": old_pm in pm_skill,
        "old_tf1_in_file": old_tf1 in tf_skill,
        "old_tf4_in_file": old_tf4 in tf_skill,
    }


def c076():
    sec = section_61a(design_text())
    show = open(os.path.join(REPO, "tools/pm/cli/src/show.rs"), encoding="utf8").read()
    return {
        "design_13": "{:<13}" in sec,
        "today_show_9": "{:<9}" in show,
    }


CASES = [
    ("WF-001", "review 299s below", c001, []),
    ("WF-002", "review exactly 300s", c002, []),
    ("WF-003", "review 301s", c003, [f"REVIEW T0001-1: waits for a reviewer for 5 min; free: bob; pm dispatch T0001-1"]),
    ("WF-004", "review nobody free", c004, ["REVIEW T0001-1: waits for a reviewer for 5 min; nobody is free; pm dispatch T0001-1"]),
    ("WF-005", "review reviewer assigned", c005, []),
    ("WF-006", "reviewer-only task its turn", c006, ["REVIEW T0002-1: waits for a reviewer for 5 min; nobody is free; pm dispatch T0002-1"]),
    ("WF-007", "reviewer-only task before turn", c007, []),
    ("WF-008", "review 26 h", c008, ["REVIEW T0001-1: waits for a reviewer for 26 h; free: bob; pm dispatch T0001-1"]),
    ("WF-009", "returned 599s", c009, []),
    ("WF-010", "returned 601s author", c010, ["RETURNED T0001-1: returned 10 min ago, 1 returns, alice has not begun: pm resume alice"]),
    ("WF-011", "returned 601s no author", c011, ["RETURNED T0001-1: returned 10 min ago, 1 returns, nobody at it; was bob: pm dispatch T0001-1"]),
    ("WF-012", "returned agent finished one line", c012, ["RETURNED T0001-1: returned 10 min ago, 1 returns, alice has not begun: pm resume alice"]),
    ("WF-013", "returned 599s agent finished none", c013, []),
    ("WF-014", "reopened 0 returns", c014, ["RETURNED T0001-1: returned 10 min ago, 0 returns, nobody at it: pm dispatch T0001-1"]),
    ("WF-015", "returned 2 h 5 min", c015, ["RETURNED T0001-1: returned 2 h 5 min ago, 1 returns, alice has not begun: pm resume alice"]),
    ("WF-016", "unlinked 600s", c016, []),
    ("WF-017", "unlinked 601s", c017, [f"LOST T0001-1: alice: no agent has taken it up since {hhmm(T0)}: start it, or pm resume alice --new"]),
    ("WF-018", "agent finished doing", c018, ["LOST T0001-1: alice: its agent ended without a hand-over: pm resume alice"]),
    ("WF-019", "quiet 30 min", c019, []),
    ("WF-020", "quiet 121 min stale", c020, ["STALE T0001-1: alice, no activity for 121 minutes: pm resume alice"]),
    ("WF-021", "quiet 121 min with test run", c021, []),
    ("WF-022", "doing no author nobody", c022, ["NOBODY T0001-1: in work, and its next task has no author"]),
    ("WF-023", "blocked waits_for done", c023, [f"STALE-BLOCK T0002: waits for T0001 (done): the block is stale; pm state T0002 doing --why \"…\""]),
    ("WF-024", "blocked waits_for merge-queue", c024, ["STALE-BLOCK T0002: waits for T0001 (merge-queue): the block is stale; pm state T0002 doing --why \"…\""]),
    ("WF-025", "blocked waits_for delivery pushed", c025, ["STALE-BLOCK T0002: waits for B001 (pushed): the block is stale; pm state T0002 doing --why \"…\""]),
    ("WF-026", "blocked waits_for delivery given up", c026, ["STALE-BLOCK T0002: waits for B001 (given up): the block is stale; pm state T0002 doing --why \"…\""]),
    ("WF-027", "blocked waits_for dropped", c027, ["STALE-BLOCK T0002: waits for T0001 (dropped): the block is stale; pm state T0002 doing --why \"…\""]),
    ("WF-028", "blocked waits_for open", c028, ["PAUSED T0002: the dependency; waits for T0001 (doing)"]),
    ("WF-029", "two links one open", c029, ["PAUSED T0002: the dependency; waits for T0003 (doing)"]),
    ("WF-030", "link waived after block", c030, ["STALE-BLOCK T0002: waits for T0001 (waived): the block is stale; pm state T0002 doing --why \"…\""]),
    ("WF-031", "link ended before block", c031, ["BLOCKED T0002: the dependency"]),
    ("WF-032", "T0003-style flag no target", c032, ["BLOCKED T0003: 要有人在桌面窗口里操作"]),
    ("WF-033", "blocked no link no flag", c033, ["BLOCKED T0003: which page holds?"]),
    ("WF-034", "task blocked 59 min", c034, ["BLOCKED T0001-1: alice: no manual"]),
    ("WF-035", "task blocked 61 min author", c035, ["STALE-BLOCK T0001-1: blocked for 61 min: alice: no manual; pm resume alice"]),
    ("WF-036", "task blocked 61 min no author", c036, ["STALE-BLOCK T0001-1: blocked for 61 min: nobody: no manual; pm dispatch T0001-1"]),
    ("WF-037", "flag on_item open 61 min", c037, ["PAUSED T0002: same file; waits for T0001"]),
    ("WF-038", "flag on_item done", c038, ["RESUME T0002: T0001 is done: 受阻 can be taken away (same file)"]),
    ("WF-039", "flag comment 61 min", c039, ["BLOCKED T0002: same file; waits for #5120"]),
    ("WF-040", "flag user human 61 min", c040, ["BLOCKED T0002: same file; waits for human"]),
    ("WF-041", "flag user pm 59 min", c041, ["BLOCKED T0002: same file; waits for pm"]),
    ("WF-042", "flag user pm 61 min", c042, [f"STALE-BLOCK T0002: blocked for 61 min: same file; waits for pm; pm state T0002 doing --why \"…\""]),
    ("WF-043", "flag words 61 min task", c043, ["STALE-BLOCK T0001-1: blocked for 61 min: waits for a machine; waits for a pool machine; pm resume alice"]),
    ("WF-044", "flag no target doing", c044, ["BLOCKED T0002: same file"]),
    ("WF-045", "blocked child open", c045, ["PAUSED T0002: cut; waits for T0003 (doing)"]),
    ("WF-046", "T1373 one STALE-BLOCK", c046, ["STALE-BLOCK T1373: waits for T1265 (done): the block is stale; pm state T1373 doing --why \"…\""]),
    ("WF-047", "open link and flag comment", c047, ["PAUSED T0002: 等您回答; waits for T0001 (doing)"]),
    ("WF-048", "joined 59 min", c048, []),
    ("WF-049", "joined 61 min no delivery", c049, ["PUSH-WAIT T1406: joined 19ead82d3d 61 min ago, not pushed: pm delivery open"]),
    ("WF-050", "joined 61 min open delivery", c050, ["PUSH-WAIT T1406: joined 19ead82d3d 61 min ago, not pushed: pm check B315"]),
    ("WF-051", "merge-queue not joined", c051, []),
    ("WF-052", "red not joined", c052, []),
    ("WF-053", "hard stop in 61 min", c053, []),
    ("WF-054", "hard stop in 60 min near", c054, [f"BOX B001: its hard stop is {hhmm(T0 + 3600)}, in 60 min: push it or take out what is not green; pm check B001"]),
    ("WF-055", "hard stop passed", c055, [f"BOX B001: its hard stop was {hhmm(T0)}: take out what is not green; pm check B001"]),
    ("WF-056", "no stop_at", c056, []),
    ("WF-057", "todo high 23h59m", c057, []),
    ("WF-058", "todo high exact 24h", c058, []),
    ("WF-059", "todo high 24h1s", c059, ["TODO-HIGH T0002: high priority, todo for 24 h, not dispatched: pm dispatch T0002-1"]),
    ("WF-060", "todo high 24h1m", c060, ["TODO-HIGH T0002: high priority, todo for 24 h 1 min, not dispatched: pm dispatch T0002-1"]),
    ("WF-061", "todo high waits_for open", c061, []),
    ("WF-062", "todo high waits_for done", c062, ["TODO-HIGH T0002: high priority, todo for 25 h, not dispatched: pm dispatch T0002-1"]),
    ("WF-063", "todo high after open", c063, ["TODO-HIGH T0002: high priority, todo for 25 h, not dispatched: pm dispatch T0002-1"]),
    ("WF-064", "todo medium 25h", c064, []),
    ("WF-065", "high doing 25h", c065, []),
    ("WF-066", "todo high missing claims", c066, ["TODO-HIGH T0002: high priority, todo for 25 h, not dispatched: pm dispatch T0002-1"]),
    ("WF-067", "todo high imported age", c067, ["TODO-HIGH T0002: high priority, todo for 25 h, not dispatched: pm dispatch T0002-1"]),
    ("WF-068", "todo high no next task", c068, [f"TODO-HIGH T0002: high priority, todo for 25 h, not dispatched: pm state T0002 doing --why \"…\""]),
    ("WF-069", "todo high open child", c069, ["TODO-HIGH T0002: high priority, todo for 25 h, not dispatched: pm dispatch T0002-1"]),
    ("WF-070", "todo high unknown age", c070, []),
    ("WF-071", "KINDS order", c071, {"all": True, "failed": []}),
    ("WF-072", "how_long values", c072, ["60 min", "2 h", "24 h", "24 h 1 min", "5 min", "61 min"]),
    ("WF-073", "WATCH table in DESIGN", c073, WATCH),
    ("WF-074", "KINDS list in DESIGN", c074, KINDS),
    ("WF-075", "skills blocks and old lines", c075, {
        "blocks": 3, "pm_ok": True, "tf1_ok": True, "tf4_ok": True,
        "old_pm_in_file": True, "old_tf1_in_file": True, "old_tf4_in_file": True,
    }),
    ("WF-076", "CLI kind column 13", c076, {"design_13": True, "today_show_9": True}),
    ("WF-077", "returned task under blocked issue", c077, [
        "RETURNED T1168-2: returned 27 h ago, 1 returns, nobody at it; was bob: pm dispatch T1168-2",
        "BLOCKED T1168: 暂停：先做更急的"]),
    ("WF-078", "review task under blocked issue", c078, [
        "REVIEW T0010-1: waits for a reviewer for 5 min; free: bob; pm dispatch T0010-1",
        "BLOCKED T0010: 暂停"]),
]
