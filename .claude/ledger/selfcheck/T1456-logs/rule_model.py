#!/usr/bin/env python3
"""The rule model of the wake watchdog (tools/pm/DESIGN.md 6.1a, T1456).

Each case WF-001..WF-076 builds a synthetic world (issues, tasks, flags, links, deliveries, clock) and runs the
rules of 6.1a as they are written there; expected lines are written out by hand from DESIGN 6.1a, never from
the model's own output. `check_design()` reads DESIGN 6.1a back (threshold table, KINDS list, skill blocks).
No token, no service, no file is written by a case."""

import calendar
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

OVER = {"done", "dropped", "skipped", "unrecorded", "pushed", "given_up", "closed", "cancelled"}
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
              joined_at=0, links=None, children=None, next_task=None, next_key="", owner=None):
    w["issues"][iid] = {
        "state": state, "priority": priority, "state_since": T0 if state_since is None else state_since,
        "joined_commit": joined_commit, "joined_at": joined_at,
        "links": links or [], "children": children or [],
        "next_task": next_task, "next_key": next_key, "owner": owner,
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


def issue_of(w, item):
    if item in w["issues"] or item in w["deliveries"]:
        return item
    return item.rsplit("-", 1)[0] if "-" in item else item


def owner_word(w, item):
    """The owner word of DESIGN 6.1a: PM for the pm member (None), else the member id; a delivery is
    always PM (no owner column, 6.1a); '' if no item."""
    iid = issue_of(w, item)
    if iid in w["issues"]:
        own = w["issues"][iid].get("owner")
        return "PM" if own is None else own
    if iid in w["deliveries"]:
        return "PM"
    return ""


def what_of(item, key):
    """The what column of the CLI: item and key, trimmed (issue/delivery/TODO-HIGH lines have key '')."""
    return f"{item} {key}".strip()


def key_of(w, item):
    return w["tasks"][item]["key"] if item in w["tasks"] else ""


def in_review(t):
    """DESIGN 6.1a: the task is in the reviewer's hands (wake.rs in_review): state review, or a kind without
    an author role whose turn it is and not blocked."""
    return t["state"] == "review" or (t.get("no_author") and t.get("turn", True) and t["state"] != "blocked")


def assignee_of(w, item):
    """DESIGN 6.1a: the open reviewer when the task is in the reviewer's hands, else the open author, else ''."""
    if item in w["tasks"]:
        t = w["tasks"][item]
        if in_review(t) and t.get("reviewer"):
            return t["reviewer"]
        return t.get("author") or ""
    return ""


def over_target(w, tid):
    """DESIGN 6.1a Over (rules 1, 2 and (f)): issue merge-queue or state in OVER; delivery pushed or
    given_up; task state in OVER (OVER = work::OVER, eight states)."""
    if tid in w["issues"]:
        return w["issues"][tid]["state"] == "merge-queue" or w["issues"][tid]["state"] in OVER
    if tid in w["deliveries"]:
        return w["deliveries"][tid]["state"] in ("pushed", "given_up")
    if tid in w["tasks"]:
        return w["tasks"][tid]["state"] in OVER
    return False


def issue_through(w, iid):
    """sprint::is_through (sprint.rs:394-407): every task of the issue is over (done, skipped,
    unrecorded) with at least one done, and done_before_push is true (workflow.toml:67, default) or the
    template finish is Direct."""
    tasks = [t for tid, t in w["tasks"].items() if tid.rsplit("-", 1)[0] == iid]
    if not tasks:
        return False
    done = sum(t["state"] == "done" for t in tasks)
    over = sum(t["state"] in ("done", "skipped", "unrecorded") for t in tasks)
    if done == 0 or over < len(tasks):
        return False
    return w.get("done_before_push", True) or w.get("finish_direct", False)


def rule3_over(w, on):
    """DESIGN 6.1a rule 3 target-over as the code today (wake.rs:480-481): work::OVER.contains(state)
    || (kind == 'issue' && sprint::is_through)."""
    if on in w["issues"]:
        return w["issues"][on]["state"] in OVER or issue_through(w, on)
    if on in w["deliveries"]:
        return w["deliveries"][on]["state"] in OVER
    if on in w["tasks"]:
        return w["tasks"][on]["state"] in OVER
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
    key = tasks[item]["key"] if is_task else ""

    def issue_hint():
        return f'pm state {item} doing --why "…"'

    def task_hint():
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
        kids = [(cid, issues[cid]) for cid in iss.get("children", []) if cid in issues]
        open_children = [(cid, c["state"]) for cid, c in kids
                         if not over_target(w, cid)]
        counting_children = [(cid, c["state"]) for cid, c in kids
                             if over_target(w, cid)
                             and (since == 0 or c.get("state_since", 0) >= since)]
        if (counting or counting_children) and not open_links and not open_children:
            parts = []
            for to, until in counting:
                parts.append(f"{to} (waived)" if until is not None
                             else f"{to} ({state_word(w, to)})")
            for cid, st in counting_children:
                parts.append(f"{cid} ({st})")
            text = f"waits for {', '.join(parts)}: the block is stale; {issue_hint()}"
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
            if rule3_over(w, on):
                return [("RESUME", item, key, since,
                         f"{on} is done: 受阻 can be taken away ({why}); pm unblock {item}")]
            return [("PAUSED", item, key, since, f"{why}; waits for {on}")]
        if flag.get("comment") or flag.get("user") == "human":
            target = flag.get("user") if flag.get("user") else f"#{flag['comment']}"
            return [("BLOCKED", item, key, since, f"{why}; waits for {target}")]
        if flag.get("user") or flag.get("words"):
            target = flag.get("user") or flag["words"]
            if age is not None and age > WATCH["blocked"]:
                return [("STALE-BLOCK", item, key, since,
                         f"blocked for {how_long(age)}: {why}; waits for {target}; pm unblock {item}")]
            return [("BLOCKED", item, key, since, f"{why}; waits for {target}")]
    if is_task and tasks[item]["state"] == "blocked":
        # Rule 6: no line of its own when its issue is in state blocked (the issue's line stands).
        parent = issue_of(w, item)
        if parent in issues and issues[parent]["state"] == "blocked":
            return []
        t = tasks[item]
        since = t.get("since", 0)
        why = why_of(w, item)
        age = now - since if since > 0 else None
        who = t.get("author") or "nobody"
        if age is not None and age > WATCH["blocked"]:
            return [("STALE-BLOCK", item, key, since,
                     f"blocked for {how_long(age)}: {who}: {why}; {task_hint()}")]
        return [("BLOCKED", item, key, since, f"{who}: {why}")]
    # Rule 7: since is the item's state change (null when none: an imported old block shows no time).
    since = issues[item].get("state_since", 0) if is_issue else (
        tasks[item].get("since", 0) if is_task else 0)
    return [("BLOCKED", item, key, since, why_of(w, item))]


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
        if st == "review" and not reviewer_empty:
            # The reviewer is dispatched (rule c): an agent not linked 10 min after the dispatch is LOST.
            if t.get("reviewer") and not t.get("agent_linked", True):
                since = t["since"]
                if since > 0 and now - since > WATCH["lost"]:
                    lines.append(("LOST", tid, t["key"], since,
                                  f"{t['reviewer']}: no agent has taken it up since {hhmm(since)}: start it, or pm resume {t['reviewer']} --new"))
            continue
        if st in ("todo", "doing"):
            author = t.get("author")
            assignee = author or t.get("reviewer")
            if author is None and not assignee and not t.get("no_author"):
                lines.append(("NOBODY", tid, t["key"], t["since"],
                              "in work, and its next task has no author"))
                continue
            if st == "doing":
                if author is None:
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
            t = w["tasks"].get(task)
            assignee = (t.get("author") or t.get("reviewer")) if t else None
            if t is not None and assignee:
                continue  # dispatched: LOST or the task's state line owns it
            owner = owner_word(w, iid)
            text = f"high priority, todo for {age}, not dispatched; owner: {owner} — dispatch {task}"
        else:
            text = f'high priority, todo for {age}, not dispatched: pm state {iid} doing --why "…"'
        lines.append(("TODO-HIGH", iid, "", since, text))
    lines.sort(key=lambda l: KINDS.index(l[0]) if l[0] in KINDS else len(KINDS))
    return lines


def shown(w):
    return [f"{kind} {what_of(item, key)}: {text}" for kind, item, key, _since, text in wake(w)]


def line_roles(w, kind, item):
    """DESIGN 6.1a Lines::roles: owner and assignee from the owners() records (issues in work
    doing/blocked/merge-queue, open deliveries, their tasks) and from high_todo for a TODO-HIGH
    issue in todo; a line whose item is none of those (MACHINE, GOAL) has both empty."""
    if item in w["tasks"]:
        parent = issue_of(w, item)
        if parent in w["issues"]:
            st = w["issues"][parent]["state"]
            o = owner_word(w, parent) if st in ("doing", "blocked", "merge-queue") else ""
        elif parent in w["deliveries"]:
            o = "PM" if w["deliveries"][parent]["state"] == "open" else ""
        else:
            o = "PM"  # a task of an issue outside the test world: still an issue of the PM
        return o, assignee_of(w, item)
    if item in w["issues"]:
        iss = w["issues"][item]
        if iss["state"] in ("doing", "blocked", "merge-queue"):
            return owner_word(w, item), ""
        if kind == "TODO-HIGH" and iss["state"] == "todo" and iss.get("priority") == "high":
            return owner_word(w, item), ""  # from the high_todo map the TODO-HIGH rule filled
        return "", ""
    if item in w["deliveries"]:
        return ("PM" if w["deliveries"][item]["state"] == "open" else ""), ""
    return "", ""


def shown_cols(w):
    out = []
    for kind, item, key, _since, text in wake(w):
        o, a = line_roles(w, kind, item)
        out.append(f"{kind} {what_of(item, key)} owner={o or '-'} assignee={a or '-'}: {text}")
    return out


def shown_since(w):
    """`KIND what since=<offset from T0, or null>`: the since field of each line, as the CLI shows its time."""
    out = []
    for kind, item, key, since, _text in wake(w):
        out.append(f"{kind} {what_of(item, key)} since={'null' if since <= 0 else since - T0}")
    return out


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
    add_issue(w, "T0002", state="blocked", state_since=T0, children=["T0003"])
    add_issue(w, "T0003", state="doing", state_since=T0)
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
    w = todo_world(T0, next_task="T0002-1", next_key="study", children=["T0003"])
    add_issue(w, "T0003", state="doing", state_since=T0)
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


def c079():
    w = world()
    add_task(w, "T0002-1", state="todo", since=T0 - 86400, author=None, key="review",
             no_author=True, turn_since=T0)
    w["now"] = T0 + 299
    return shown(w)


def c080():
    w = world()
    add_task(w, "T0002-1", state="todo", since=T0 - 86400, author=None, key="review",
             no_author=True, turn_since=T0)
    w["now"] = T0 + 301
    return shown(w)


def c081():
    w = world()
    add_task(w, "T0002-1", state="todo", since=T0 - 86400, author=None, key="review",
             no_author=True, reviewer="bob", reviewer_assigned=True, turn_since=T0)
    w["now"] = T0 + 301
    return shown(w)


def c082():
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author=None, key="study")
    w["now"] = T0 + 301
    return shown(w)


def c083():
    w = world()
    add_task(w, "T0001-1", state="returned", since=T0, author="alice", returns=1)
    w["now"] = T0 + 600
    return shown(w)


def c084():
    w = world()
    add_task(w, "T0001-1", state="blocked", since=T0, author="alice")
    w["reasons"]["T0001-1"] = "no manual"
    w["now"] = T0 + 3600
    return shown(w)


def c085():
    w = world()
    add_task(w, "T0001-1", state="blocked", since=T0, author="alice")
    w["reasons"]["T0001-1"] = "no manual"
    w["now"] = T0 + 3601
    return shown(w)


def c086():
    w = world()
    add_task(w, "T0001-1", state="blocked", since=T0, author=None)
    w["reasons"]["T0001-1"] = "no manual"
    w["now"] = T0 + 3600
    return shown(w)


def c087():
    w = flag_doing(user="pm")
    w["now"] = T0 + 3600
    return shown(w)


def c088():
    w = flag_doing(user="pm")
    w["now"] = T0 + 3601
    return shown(w)


def c089():
    w = flag_doing(user="wen-ru")
    w["now"] = T0 + 59 * 60
    return shown(w)


def c090():
    w = flag_doing(user="wen-ru")
    w["now"] = T0 + 3600
    return shown(w)


def c091():
    w = flag_doing(user="wen-ru")
    w["now"] = T0 + 3601
    return shown(w)


def c092():
    w = world()
    add_task(w, "T0001-1", state="todo", since=T0, author="alice")
    add_flag(w, "T0001-1", "waits for a machine", since=T0, words="a pool machine")
    w["now"] = T0 + 3600
    return shown(w)


def c093():
    w = world()
    add_task(w, "T0001-1", state="todo", since=T0, author="alice")
    add_flag(w, "T0001-1", "waits for a machine", since=T0, words="a pool machine")
    w["now"] = T0 + 3601
    return shown(w)


def c094():
    w = merged()
    w["now"] = T0 + 3600
    return shown(w)


def c095():
    w = merged()
    w["now"] = T0 + 3601
    return shown(w)


def c096():
    w = blocked_issue([("T0001", None)])
    add_issue(w, "T0001", state="done")
    return shown_cols(w)


def c097():
    w = blocked_issue([("T0001", None)])
    add_issue(w, "T0001", state="done")
    w["issues"]["T0002"]["owner"] = "wen-ru"
    return shown_cols(w)


def c098():
    w = world()
    add_issue(w, "T0001", state="doing")
    add_task(w, "T0001-1", state="returned", since=T0, author="alice", returns=1)
    w["now"] = T0 + 601
    return shown_cols(w)


def c099():
    w = world()
    add_issue(w, "T0001", state="doing")
    add_task(w, "T0001-1", state="blocked", since=T0, author=None, reviewer="bob")
    w["reasons"]["T0001-1"] = "no manual"
    w["now"] = T0 + 61 * 60
    return shown_cols(w)


def c100():
    w = todo_world(T0, next_task="T0002-1", next_key="study", owner="wen-ru")
    w["now"] = T0 + 25 * 3600
    return shown_cols(w)


def c101():
    w = todo_world(T0, next_task="T0002-1", next_key="study")
    add_task(w, "T0002-1", state="todo", since=T0, author="alice", key="study")
    w["now"] = T0 + 25 * 3600
    return shown(w)


def c102():
    def set_owner(member, retired=False, kind="issue"):
        if kind == "delivery":
            return "B001 is no issue and no task: it has requests of its own."
        if kind == "task":
            return "owner of T0001-1 cannot be set here. These can: title, short."
        if member == "pm":
            return None
        if retired:
            return f"{member} is retired."
        if member not in ("wen-ru", "alice"):
            return f"There is no member {member}."
        return member
    return [set_owner("pm"), set_owner("wen-ru"), set_owner("ghost"), set_owner("ghost", retired=True),
            set_owner("wen-ru", kind="delivery"), set_owner("wen-ru", kind="task")]


def c103():
    text = design_text()
    end = text.index("$ pm team")
    start = text.rindex("$ pm wake\nwake 15:10: 10 lines", 0, end)
    lines = text[start:end].strip().splitlines()
    header = lines[1]
    data = [l for l in lines[2:] if l.strip()]
    count = int(re.search(r": (\d+) lines", header).group(1))
    order = ["MACHINE", "STALE-BLOCK", "REVIEW", "RETURNED", "LOST", "STALE", "PUSH-WAIT",
             "NOBODY", "BLOCKED", "TODO-HIGH"]
    # the fixed format of 6.1a: {:<13} {:<18} {:<10} {:<10} {since:<11}  {}
    cols = [(l[0:13].strip(), l[14:32].strip(), l[33:43].strip(), l[44:54].strip(),
             l[55:66].strip(), l[68:].strip()) for l in data]
    kinds = [next((k for k in order if l.startswith(k)), "?") for l in data]
    nobody = next((l for l in data if l.startswith("NOBODY")), "")
    # the two copies of the example (6.1a and section 8) agree
    first_start = text.index("$ pm wake\nwake 15:10: 10 lines")
    first_block = text[first_start:text.index("\n```", first_start)].strip().splitlines()
    second_block = text[start:end].strip().splitlines()
    both_examples = first_block[1:11] == second_block[1:11]

    # the world the example shows at 2027-01-02 15:10 UTC, with the author bound after hand-over (2.2)
    base = calendar.timegm((2027, 1, 2, 15, 10, 0))
    w = world(now=base)
    add_issue(w, "T0918", state="blocked", state_since=base - (30 * 3600 + 36 * 60),
              links=[("T0889", None)])
    add_issue(w, "T0889", state="done")
    add_issue(w, "T1213", state="doing")
    add_task(w, "T1213-3", state="review", since=base - 9 * 60, author="zhou-mu", key="code",
             free=["bai-hua"])
    add_issue(w, "T1268", state="doing")
    add_task(w, "T1268-3", state="returned", since=base - 29 * 60, author=None, key="code",
             returns=2, last_author="lin-zhou")
    add_issue(w, "T1207", state="doing")
    add_task(w, "T1207-3", state="doing", since=base - 3 * 3600, author="ye-qing", key="code",
             agent_finished=True, last_activity=base - (1 * 3600 + 12 * 60))
    add_issue(w, "T1146", state="doing")
    add_task(w, "T1146-2", state="doing", since=base - 4 * 3600, author="wen-ru", key="design",
             quiet_min=134, last_activity=base - 134 * 60)
    add_issue(w, "T1406", state="merge-queue", state_since=base - (3 * 3600 + 22 * 60),
              joined_commit="19ead82d3d", joined_at=base - (3 * 3600 + 22 * 60))
    add_delivery(w, "B315", state="open", stop_at=0, contains=["T1406"])
    add_issue(w, "T1286", state="doing")
    add_task(w, "T1286-3", state="doing", since=base - 12 * 60, author=None, key="code")
    add_issue(w, "T0004", state="blocked", state_since=0)
    w["reasons"]["T0004"] = "缺实际使用的 Pro*COBOL 批处理程序"
    add_issue(w, "T1123", state="todo", priority="high",
              state_since=base - (24 * 3600 + 26 * 60), next_task="T1123-1")
    add_task(w, "T1123-1", state="todo", since=base - (24 * 3600 + 26 * 60), author=None,
             key="study")

    def since_word(at):
        return "" if at <= 0 else time.strftime("%m-%d %H:%M", time.gmtime(at))

    model_lines = wake(w)
    model_by = {item: (kind, key, since, txt) for kind, item, key, since, txt in model_lines}
    # the text and since of each example line against the rule output (MACHINE comes from 6.3; NOBODY's
    # words gain the "passed" and "not yet" parts from the rules of 6.1a, so its text must start with the model's)
    text_bad, since_bad = [], []
    for kind, what, _owner, _assignee, since, body in cols:
        item = what.split()[0]
        if kind == "MACHINE":
            if since != "":
                since_bad.append((what, since, ""))
            continue
        if item not in model_by:
            text_bad.append(what)
            continue
        mkind, _mkey, msince, mtext = model_by[item]
        ok = kind == mkind and (body.startswith(mtext) if kind == "NOBODY" else body == mtext)
        if not ok:
            text_bad.append(what)
        if since != since_word(msince):
            since_bad.append((what, since, since_word(msince)))

    def rule_of(kind, what):
        item = what.split()[0] if what else ""
        o, a = line_roles(w, kind, item)
        return f"{o or '-'} / {a or '-'}"

    def model_what(what):
        item = what.split()[0]
        return what_of(item, key_of(w, item))

    roles = [f"{c[2]} / {c[3]}" for c in cols]
    whats = [c[1] for c in cols]
    stale_row = next((c for c in cols if c[1] == "T1146-2 design"), None)
    return {
        "no_day": "<day>" not in "\n".join(lines),
        "count_matches": count == len(data),
        "nobody_parts": "design passed 14:58; not yet: T1286 claims no path" in nobody,
        "nobody_cols": "PM         -" in nobody,
        "order": kinds == order,
        "cols": [c[0] for c in cols] == order,
        "whats": whats,
        "what_match": whats == [model_what(x) for x in whats],
        "roles": roles,
        "roles_match": roles == [rule_of(c[0], c[1]) for c in cols],
        "both_examples": both_examples,
        "texts_match": not text_bad,
        "since_match": not since_bad,
        "stale_since": stale_row[4] if stale_row else "",
    }


def c104():
    sec = section_61a(design_text())
    return {
        "machine_sentence": "stand right after `MACHINE` and before `NOBODY`" in sec,
        "todo_sentence": "`TODO-HIGH` stands after `CHAT` and `CHAT-UNPLACED` and before `DEAD-RUN`" in sec,
        "old_sentence_gone": "the watchdog kinds right after the service's own lines" not in sec,
    }


def _tok(s):
    """Tokens for the mechanical readback: no backticks, no punctuation, `waits_for` dropped (the
    summaries write `waits_for link` where a rule writes `link`)."""
    s = s.replace("`", " ").replace("waits_for", " ")
    return re.findall(r"[a-z0-9#]+|[\u4e00-\u9fff]+", s.lower())


def _has(hay, needle):
    """Every token of needle stands in hay in order, without a gap."""
    h, n = _tok(hay), _tok(needle)
    if not n:
        return True
    return any(h[i:i + len(n)] == n for i in range(len(h) - len(n) + 1))


def _readback_all():
    """Mechanical readback of every 6.1 wake row and of the 4.1 blocked summary against 6.1a: not one
    phrase at a time but each rule's own text.
    - thresholds: every WATCH row with a kind (and STALE 120 min from the sign paragraph) is read from
      6.1a; the kind's 6.1 row must state its duration with the strict operator (more than/over/older
      than), or within for the near hard stop; every row that mentions a threshold's kind must too;
    - commands: the command words of each (a)-(f) Words/Moves column must appear in its kind's 6.1 row;
    - age source: each set_at(...) in a rule's When column must appear in its kind's row;
    - qualifiers: the waits_for/clause phrases of (a)-(f) and the counting-wait and open-wait clauses of
      rules 1 and 2 must appear in their kind's 6.1 row, and the 4.1 summary for rules 1 and 2;
    - rule word templates (1-7): each literal segment and significant word of the template a rule gives
      its kind must appear in that kind's 6.1 row, and for rules 1, 3, 4, 5, 6, 7 in the 4.1 blocked
      summary; a 受阻 flag stays until `pm unblock {id}` (never taken away by itself); a flag waiting for
      the user stays BLOCKED at any age after the answer too; a blocked issue stays BLOCKED per rule 7.
    Returns (all_61_ok, summary_41_ok, rows_count)."""
    text = design_text()
    sec = section_61a(text)
    # the 6.1 wake-kind table only (the skills block of 6.1a has a table of the same shape)
    w61 = text[text.index("**Wake list**"):text.index("### 6.1a The wake watchdog")]
    rows = {}
    for line in w61.splitlines():
        m = re.match(r"\| ((?:`[A-Z-]+`(?:, )?)+) \| (.+) \|$", line)
        if m:
            for k in re.findall(r"`([A-Z-]+)`", m.group(1)):
                rows[k] = m.group(2)
    kinds_a = set(KINDS)
    # the WATCH threshold table of 6.1a: field -> (seconds, kinds its Rule column names)
    th = {}
    for line in sec.splitlines():
        m = re.match(r"\| `([a-z_]+)` \| (\d+) \| (.+) \|$", line)
        if m:
            kk = [k for k in re.findall(r"`([A-Z-]+)`", m.group(3)) if k in kinds_a]
            th[m.group(1)] = (int(m.group(2)), kk)
    m = re.search(r"`STALE` (\d+) min", sec)
    stop_min = int(m.group(1)) if m else 0
    strict_re = re.compile(r"(?:more than|older than|(?<![-\w])over)\b", re.I)
    within_re = re.compile(r"\bwithin\b", re.I)

    def dur_forms(seconds):
        mins = seconds // 60
        out = {f"{mins} min", f"{mins} minutes"}
        if mins % 60 == 0:
            out.add(f"{mins // 60} h")
        return out

    bad = []
    # every kind a threshold names in 6.1a has a 6.1 row
    named = {k for _, kk in th.values() for k in kk} | {"STALE"}
    for k in sorted(named):
        if k not in rows:
            bad.append(("row missing", k))
    # threshold + strict operator: the kind's own row and every row that mentions that kind
    checks = [(field, kk, secs) for field, (secs, kk) in th.items() if field != "review_role"]
    if stop_min:
        checks.append(("STALE", ["STALE"], stop_min * 60))
    for field, kk, secs in checks:
        forms = dur_forms(secs)
        cand = [k for k, row in rows.items()
                if k in kk or any(f"`{x}`" in row for x in kk)]
        for k in cand:
            own = k in kk
            row = rows[k]
            if field == "hard_stop" and re.search(r"within\s+`?hard_stop`?\s*\(\s*1 h\s*\)|within 1 h", row):
                continue
            hit = False
            for f in forms:
                for mm in re.finditer(re.escape(f) + r"\b", row):
                    pre = row[max(0, mm.start() - 28):mm.start()]
                    if strict_re.search(pre):
                        hit = True
                    elif within_re.search(pre) and field == "hard_stop":
                        hit = True
                    else:
                        bad.append(("bare age", field, k, f))
            if own and not hit and field != "hard_stop":
                bad.append(("age missing", field, k))

    # rules (a)-(f) table rows: kind, When, Words, Moves it on
    rules = {}
    for line in sec.splitlines():
        m = re.match(r"\| \(([a-f])\) \| (.+) \| (.+) \| (.+) \| (.+) \|$", line)
        if m:
            rules.setdefault(m.group(1), []).append(m.groups()[1:])
    for letter, rlist in rules.items():
        if letter == "d":  # "see below": its lines are rules 1-7
            continue
        for kindcol, when, words, moves in rlist:
            ks = [k for k in re.findall(r"`([A-Z-]+)`", kindcol) if k in kinds_a]
            cmds = set(re.findall(r"\b(state|dispatch|resume|unblock|check|delivery open)\b", words + " " + moves))
            for k in ks:
                row = rows.get(k, "")
                for c in sorted(cmds):
                    if not re.search(r"\b" + c + r"\b", row):
                        bad.append(("command", letter, k, c))
                for call in re.findall(r"set_at\([a-z_]+\)", when):
                    if call not in row:
                        bad.append(("age source", letter, k, call))
                for ph in re.findall(r"no open `[^`]+` link to a target not over|open `waits_for` links to targets not over|with an open `waits_for` link to a target not over", when):
                    if not _has(row, ph):
                        bad.append(("qualifier", letter, k, ph))

    # rules 1-7: the word templates each rule gives its kind
    rules17, tpls = {}, {}
    for i in range(1, 8):
        m = re.search(rf"^{i}\. \*\*(.+?)\*\*(.*)$", sec, re.M)
        if m:
            rules17[i] = m.group(1) + " " + m.group(2)
    for i, body in rules17.items():
        pairs = []
        for mm in re.finditer(r"`(STALE-BLOCK|PAUSED|RESUME|BLOCKED)`((?:\s*`[^`]+`\s*/?)+)", body):
            for tpl in re.findall(r"`([^`]+)`", mm.group(2)):
                pairs.append((mm.group(1), tpl))
        if i == 1:
            m = re.search(r"`(waits for [^`]+)`", body)
            if m:
                pairs = [("STALE-BLOCK", m.group(1))] + pairs
        tpls[i] = pairs

    def template_problems(tpl, where, i, kind):
        out = []
        if i != 1:  # rule 1 shows a full example line (T1265 ...); its words are checked below
            for seg in re.split(r"\{[^}]*\}", tpl):
                if len(re.sub(r"\W", "", seg)) >= 3 and not _has(where, seg):
                    out.append(("template segment", i, kind, seg.strip()))
        words = re.sub(r"\{[^}]*\}", " ", tpl).lower()
        words += " " + " ".join(p for p in re.findall(r"\{([^}]*)\}", tpl) if " " in p).lower()
        for w in re.findall(r"[a-z]{3,}|[\u4e00-\u9fff]+", words):
            if w in {"the", "for", "and", "is", "why", "age", "with", "its", "has", "not"}:
                continue
            if i == 1 and w in {"done", "waived"}:  # example state words
                continue
            if not re.search(r"\b" + re.escape(w) + r"\b", where):
                out.append(("template word", i, kind, w))
        return out

    for i, pairs in tpls.items():
        for kind, tpl in pairs:
            bad.extend(template_problems(tpl, rows.get(kind, ""), i, kind))
    # rule 1 and 2 clauses repeated by the summaries
    r1, r2 = rules17.get(1, ""), rules17.get(2, "")
    for ph in ["a `waits_for` link that is open", "ended or waived at or after the block",
               "an issue cut from it that is over at or after the block",
               "no open link to a target not over and no open issue cut from it"]:
        if ph not in r1:
            bad.append(("rule 1 text", ph))
    if "open `waits_for` links to targets not over, and open issues cut from it" not in r2:
        bad.append(("rule 2 text",))
    block_41 = next((l for l in text.splitlines() if l.startswith("- A flagged task keeps its state.")), "")
    sbad = []
    for where_name, txt in (("STALE-BLOCK row", rows.get("STALE-BLOCK", "")), ("4.1 summary", block_41)):
        for ph in ["a `waits_for` link that is open", "ended or waived at or after the block",
                   "no open link to a target not over and no open issue cut from it"]:
            if not _has(txt, ph):
                sbad.append(("rule 1 qualifier", where_name, ph))
        if not (_has(txt, "an issue cut from it that is over at or after the block")
                or _has(txt, "cut issue over at or after the block")):
            sbad.append(("rule 1 cut issue", where_name))
    if not _has(rows.get("PAUSED", ""), "open `waits_for` links to targets not over, and open issues cut from it"):
        sbad.append(("rule 2 qualifier", "PAUSED row"))
    # rules 1, 3, 4, 5, 6, 7 templates in the 4.1 blocked summary and their kind's row
    self_check = ("RESUME row", rows.get("RESUME", "")), ("4.1 summary", block_41), ("BLOCKED row", rows.get("BLOCKED", ""))
    for i in (1, 3, 4, 5, 6, 7):
        for kind, tpl in tpls.get(i, []):
            sbad.extend(template_problems(tpl, block_41, i, "4.1:" + kind))
    for where_name, txt in self_check:
        if not re.search(r"stays until `pm unblock \{id\}`", txt):
            sbad.append(("never removed by itself", where_name, "stays until pm unblock {id}"))
        if "never taken away by itself" not in txt:
            sbad.append(("never removed by itself", where_name))
        if "at any age" not in txt:
            sbad.append(("rule 4 age", where_name))
    if "waits for #" not in rows.get("RESUME", ""):
        sbad.append(("rule 4 words", "RESUME row"))
    if not re.search(r"stays `BLOCKED`", block_41) or "before the block" not in block_41:
        sbad.append(("rule 7", "4.1 summary"))
    if not ("older than 60 min" in block_41 and "pm resume" in block_41 and "pm dispatch" in block_41):
        sbad.append(("rule 6 hint", "4.1 summary"))
    all_61_ok = not bad
    summary_41_ok = not sbad
    return all_61_ok, summary_41_ok, len(rows)


def c105():
    text = design_text()
    sec = section_61a(text)
    issue_row = next((l for l in text.splitlines() if l.startswith("| `issue` | item, epic")), "")
    stale_row = next((l for l in text.splitlines() if l.startswith("| `STALE-BLOCK` |")), "")
    block_41 = next((l for l in text.splitlines() if l.startswith("- A flagged task keeps its state.")), "")
    rb61, rb41, rb_rows = _readback_all()
    todo_row = next((l for l in text.splitlines() if l.startswith("| `TODO-HIGH` |")), "")
    todo_prose = next((l for l in text.splitlines() if l.startswith("A task in `todo` of a high issue")), "")
    resume_row = next((l for l in text.splitlines() if l.startswith("| `RESUME` |")), "")
    return {
        "issue_owner_field": "owner (member id; null: the PM; 6.1a)" in issue_row
                             and "adds `owner`" in issue_row and "next free number" in issue_row,
        "two_roles": "**The two roles: owner and assignee.**" in sec,
        "set_term": "`Form::Member`" in sec and "There is no member {id}." in sec and "{id} is retired." in sec,
        "todo_owner_words": "owner: {owner} — dispatch {task}" in sec,
        "lines_roles": "`Lines::roles`" in sec and '"owner"` and `"assignee"' in sec,
        "assignee_rule": "**The open reviewer is the assignee when the task is in the reviewer's hands" in sec
                         and "otherwise the open author" in sec and "`REVIEW T1213-3 code PM zhou-mu`" in sec,
        "in_review": "`in_review(task)`" in sec and "asked by `waits_for_reviewer(task)`" in sec,
        "assignee_one_place": "the same `Owner`/`At` records that `owners()` built" in sec
                              and "`assignee_of_task` of the first code is not written" in sec,
        "delivery_owner": "A delivery (`delivery`, no `issue` row) has no owner column of its own: it is always the PM's" in sec
                          and "B001 is no issue and no task: it has requests of its own." in sec,
        "release_paths": "`only_members`, people.rs:295-317" in sec and "`release_owned`, people.rs:333-339" in sec,
        "rule1_open": "no open link to a target not over" in sec and "waived `waits_for` link is over by itself" in sec,
        "hint_unblock": "`pm unblock {id}`" in sec and '`pm unblock <item> [--why "<text>"]`' in sec
                        and "`{item} is unblocked`" in sec,
        "since_rule": "`since` is `flag.since` for rules 3-5" in sec
                      and '`set_at(item, "state")` for rules 1, 2, 6, 7' in sec,
        "todo_key": "the line's `item` is the issue and its `key` is `\"\"` in both branches" in sec,
        "line_key": "The `key` field of a line: a task line carries the task's key" in sec
                    and "and so does `TODO-HIGH`" in sec,
        "report_columns": "`show::wake_line` in `cli/src/show.rs`" in sec
                          and "called by `show::wake` and by `show::report`" in sec,
        "over_rule": "`OVER` is `work::OVER`: `done`, `dropped`, `skipped`, `unrecorded`, `pushed`, `given_up`, `closed`, `cancelled`" in sec
                     and "an issue is over when it is `merge-queue` or its state is in `OVER`" in sec,
        "cut_part_rule": "or an issue cut from it that is over at or after the block" in sec
                         and "A link with `until < since` or a cut issue over before the block" in sec,
        "rule6_excluded": "whose issue is not in state `blocked`" in sec
                          and "A task in state `blocked` of an issue in state `blocked` has no line of its own" in sec,
        "roles_source": "the `high_todo` map the `TODO-HIGH` rule fills" in sec
                        and "`owners()` keeps its three callers unchanged and loads no `todo` issue" in sec
                        and "A line whose item is none of the issues or deliveries of `owners()`, a task of one of them, or a `TODO-HIGH` issue" in sec
                        and "`MACHINE` with a machine id" in sec and "`GOAL` with a sprint id" in sec,
        "since_lost_stale": "`since` = the dispatch time (the assignment's `since`) for `LOST` with no agent linked" in sec
                            and "the member's last activity" in sec and "134 minutes at 15:10 is since 12:56" in sec,
        "rule3_through": "**Rule 3's target-over is as the code today**" in sec
                         and "`sprint::is_through`" in sec and "WF-127" in sec and "WF-128" in sec
                         and "`core/tests/change.rs` `a_flag_which_waited_for_an_issue_is_told_and_stays`" in sec,
        "rule6_refusal": "`{issue} is blocked: ask the PM.`" in sec
                         and "rules 1, 2, 3, 4, 5 or 7" in sec,
        "last_fields": "max(heard, run_started, agent.last_write)" in sec
                       and "read.rs:476-478" in sec and "wake.rs:1090-1091" in sec,
        "owners_owner_role": "`owners()`'s SELECT (`wake.rs:203-207`) takes `i.*` from `item` only" in sec
                             and "into the `Owner` record" in sec
                             and "`Reader::wake` keeps the vector it gets at `wake.rs:490`" in sec,
        "rule1_summaries": ("a `waits_for` link that is open to a target over" in block_41
                            and "a `waits_for` link that is open to a target over" in stale_row
                            and "ended or waived at or after the block" in block_41
                            and "ended or waived at or after the block" in stale_row
                            and "no open `waits_for` link to a target not over and no open issue cut from it" in block_41
                            and "no open `waits_for` link to a target not over and no open issue cut from it" in stale_row
                            and "at or after the block" in block_41 and "WF-031, WF-126" in block_41
                            and "at or after the block" in stale_row and "WF-031, WF-126" in stale_row
                            and "delivered" not in stale_row
                            and "skipped" in stale_row and "cancelled" in stale_row),
        "rulef_summaries": ("no open `waits_for` link to a target not over" in todo_row
                            and "with an open `waits_for` link to a target not over is not `TODO-HIGH`" in todo_prose
                            and "no open `waits_for` target" not in todo_row
                            and "with an open `waits_for` target" not in todo_prose),
        "stale_row_wording": ("rule 1 (blocked issue, waits over) carries only" in stale_row
                              and "with no age and no why" in stale_row
                              and "rules 5 and 6" in stale_row and "which carries its age and why" in stale_row
                              and "with its age, why, and" not in stale_row),
        "resume_row": ("An issue blocked with at least one counting wait and no open wait is `STALE-BLOCK` (6.1a), not `RESUME`" in resume_row
                       and "An issue blocked with `waits_for` links over is `STALE-BLOCK`" not in resume_row),
        "no_dropped_qualifier": ("waits_for` target" not in text and "waits_for target" not in text
                                 and "waits_for` links over" not in text),
        "all_61_rows_vs_rules": rb61 and rb_rows == 47,
        "summary_41_vs_rules": rb41,
    }


def c106():
    # In review with BOTH the author (bound after hand-over, 2.2) and the reviewer open: the reviewer is the assignee.
    # The reviewer was dispatched and no agent is linked 10 min later: LOST on the task, with the two columns.
    w = world()
    add_issue(w, "T0001", state="doing")
    add_task(w, "T0001-1", state="review", since=T0, author="alice", key="code",
             reviewer="bob", reviewer_assigned=True, agent_linked=False)
    w["now"] = T0 + 601
    return shown_cols(w)


def c107():
    # In review with ONLY the author open (bound after hand-over; no reviewer dispatched): the author is the assignee.
    w = world()
    add_issue(w, "T0001", state="doing")
    add_task(w, "T0001-1", state="review", since=T0, author="alice", key="code", free=["bob"])
    w["now"] = T0 + 301
    return shown_cols(w)


def c108():
    # c lost below: 599 s, no agent linked yet (the threshold is strictly > 600).
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author="alice", agent_linked=False)
    w["now"] = T0 + 599
    return shown(w)


def c109():
    # c stale below: quiet 119 min, not yet over stop_minutes 120.
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author="alice", quiet_min=119)
    w["now"] = T0 + 119 * 60
    return shown(w)


def c110():
    # c stale at: quiet 120 min, exactly stop_minutes (STALE only when quiet over 120).
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author="alice", quiet_min=120)
    w["now"] = T0 + 120 * 60
    return shown(w)


def c111():
    # A blocked task with both the author and the reviewer still bound (flagged 受阻, 2.2): the author is the assignee.
    w = world()
    add_issue(w, "T0001", state="doing")
    add_task(w, "T0001-1", state="blocked", since=T0, author="alice", reviewer="bob", reviewer_assigned=True)
    w["reasons"]["T0001-1"] = "no manual"
    w["now"] = T0 + 59 * 60
    return shown_cols(w)


def c112():
    # Rule 5 (a flag for pm/member/words): since is flag.since (today), not the state's time (yesterday).
    w = flag_doing(user="pm")
    w["now"] = T0 + 3601
    return shown_since(w)


def c113():
    # Rule 7 (a flag with no target on an item not in state blocked): since is the state change (yesterday), not the flag (today).
    w = world()
    add_issue(w, "T0002", state="doing", state_since=T0 - 86400)
    add_flag(w, "T0002", "same file", since=T0 - 600)
    w["reasons"]["T0002"] = "same file"
    w["now"] = T0
    return shown_since(w)


def c114():
    # Rule 7 imported old block with no state change recorded: since null (no time shown).
    w = world()
    add_issue(w, "T0002", state="blocked", state_since=0)
    w["reasons"]["T0002"] = "which page holds?"
    w["now"] = T0 + 10 * 86400
    return shown_since(w)


def c115():
    # Rule 1 (waits over): since is set_at(item, "state").
    w = blocked_issue([("T0001", None)], now=T0)
    w["issues"]["T0002"]["state_since"] = T0 - 7200
    add_issue(w, "T0001", state="done")
    return shown_since(w)


def c116():
    # Rule 2 (open waits): since is set_at(item, "state").
    w = blocked_issue([("T0001", None)], now=T0)
    w["issues"]["T0002"]["state_since"] = T0 - 7200
    add_issue(w, "T0001", state="doing")
    return shown_since(w)


def c117():
    # Rule 6 (task in state blocked by pm block): since is the task's state change.
    w = world()
    add_task(w, "T0001-1", state="blocked", since=T0 - 7200, author="alice")
    w["reasons"]["T0001-1"] = "no manual"
    w["now"] = T0
    return shown_since(w)


def c118():
    # A member who retires (RetirePerson) or whom a template load drops from people.toml (only_members) releases the
    # open issues it owns back to the PM (owner null); closed issues keep the value.
    w = world()
    for iid, state in (("T0001", "doing"), ("T0002", "blocked"), ("T0003", "done"),
                       ("T0004", "todo"), ("T0005", "dropped")):
        add_issue(w, iid, state=state)
    for iid in ("T0001", "T0002", "T0003", "T0004", "T0005"):
        w["issues"][iid]["owner"] = "wen-ru"
    # release_owned (people.rs:333-339): open issues it owns go back to the PM (owner null).
    for iid, iss in w["issues"].items():
        if iss.get("owner") == "wen-ru" and iss["state"] in ("todo", "doing", "blocked", "merge-queue"):
            iss["owner"] = None
    return {iid: owner_word(w, iid) for iid in ("T0001", "T0002", "T0003", "T0004", "T0005")}


def c119():
    # A delivery has no owner column: it is always the PM's; a BOX line shows owner=PM assignee=-.
    w = delivery_world(T0)
    w["now"] = T0
    return shown_cols(w)


def c120():
    # TODO-HIGH: item is the issue and key is "" in both branches (with a next task and with none).
    out = []
    for next_task in ("T0002-1", None):
        w = todo_world(T0, next_task=next_task, next_key="study")
        w["now"] = T0 + 25 * 3600
        kind, item, key, _since, _text = next(l for l in wake(w) if l[0] == "TODO-HIGH")
        out.append(f"{item}/{key}/{what_of(item, key)}")
    return out


def c121():
    # pm unblock = Request::TakeFlag (change::take_flag): ends the open flag; a blocked item becomes doing;
    # an item with neither an open flag nor state blocked is refused.
    def take_flag(item, state, has_flag):
        if state == "blocked":
            state, ended = "doing", True
        else:
            ended = has_flag
        if not ended:
            return {"state": state, "flag": has_flag, "refusal": f"{item} 没有标记“受阻”。"}
        return {"state": state, "flag": False, "refusal": None}
    return [take_flag("T0001-1", "blocked", False), take_flag("T0002", "doing", True),
            take_flag("T0002", "doing", False)]


def c122():
    # Rule 1: a blocked issue whose only wait was a cut part over at or after the block: STALE-BLOCK.
    w = world()
    add_issue(w, "T0002", state="blocked", state_since=T0, children=["T0003"])
    add_issue(w, "T0003", state="done", state_since=T0 + 60)
    w["reasons"]["T0002"] = "cut"
    return shown(w)


def c123():
    # Rule 6: a task in state blocked whose issue is in state blocked has no line of its own (with and
    # without an author); the issue's line stands.
    out = []
    for author in ("alice", None):
        w = world()
        add_issue(w, "T0002", state="blocked", state_since=T0)
        add_task(w, "T0002-1", state="blocked", since=T0, author=author)
        w["reasons"]["T0002"] = "the dependency"
        w["reasons"]["T0002-1"] = "no manual"
        w["now"] = T0 + 61 * 60
        out.append(" | ".join(shown(w)))
    return out


def c124():
    # Rule (c): since of LOST (dispatch time when no agent; last activity when the agent ended) and
    # STALE (last activity).
    out = []
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author="alice", agent_linked=False)
    w["now"] = T0 + 601
    out += shown_since(w)
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author="alice", agent_finished=True,
             last_activity=T0 - 300)
    w["now"] = T0
    out += shown_since(w)
    w = world()
    add_task(w, "T0001-1", state="doing", since=T0, author="alice", quiet_min=134,
             last_activity=T0 - 134 * 60)
    w["now"] = T0
    out += shown_since(w)
    return out


def c125():
    # Lines::roles: a line whose item is none of the issues/deliveries of owners(), their tasks, or a
    # TODO-HIGH issue (MACHINE machine id, GOAL sprint id) has owner and assignee empty; TODO-HIGH owner comes
    # from high_todo; an issue line in todo which is not TODO-HIGH is empty too.
    w = todo_world(T0, next_task="T0002-1", next_key="study", owner="wen-ru")
    w["now"] = T0 + 25 * 3600
    machine = line_roles(w, "MACHINE", "i-066288")
    goal = line_roles(w, "GOAL", "S1")
    todo = line_roles(w, "TODO-HIGH", "T0002")
    add_issue(w, "T0003", state="todo", priority="low")
    w["issues"]["T0003"]["owner"] = "wen-ru"
    other = line_roles(w, "FIRST", "T0003")
    fmt = lambda r: f"{r[0] or '-'} / {r[1] or '-'}"
    return [fmt(machine), fmt(goal), fmt(todo), fmt(other)]


def c126():
    # Rule 1: a cut part over before the block does not count (state change < since): rule 7 BLOCKED.
    w = world()
    add_issue(w, "T0002", state="blocked", state_since=T0, children=["T0003"])
    add_issue(w, "T0003", state="done", state_since=T0 - 60)
    w["reasons"]["T0002"] = "cut"
    return shown(w)


def c127():
    # Rule 3: a flag waiting on a doing issue whose tasks have all passed (CLOSE state) is RESUME:
    # sprint::is_through is true (every task done/skipped/unrecorded with at least one done).
    w = flag_doing(on_item="T0001")
    add_issue(w, "T0001", state="doing")
    add_task(w, "T0001-1", state="done")
    add_task(w, "T0001-2", state="skipped", author="alice")
    return shown(w)


def c128():
    # Rule 3: a flag waiting on a merge-queue issue whose tasks are not all over is PAUSED:
    # sprint::is_through is false, and merge-queue is not in OVER.
    w = flag_doing(on_item="T0001")
    add_issue(w, "T0001", state="merge-queue")
    add_task(w, "T0001-1", state="done")
    add_task(w, "T0001-2", state="doing")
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
    # the example of 8 is also fenced; the seven skill blocks are the rest
    skills = [b for b in blocks if not b.startswith("$ pm wake")]
    pm_skill = open(os.path.join(REPO, ".claude/skills/pm-service/SKILL.md"), encoding="utf8").read()
    tf_skill = open(os.path.join(REPO, ".claude/skills/task-flow/SKILL.md"), encoding="utf8").read()
    ds_skill = open(os.path.join(REPO, ".claude/skills/daily-scrum/SKILL.md"), encoding="utf8").read()
    sch_skill = open(os.path.join(REPO, ".claude/skills/schedule/SKILL.md"), encoding="utf8").read()
    old_pm = "- `wake` at every dispatch round and progress report: each line is dealt with in the same round."
    old_tf1 = "1. `$PM wake` says what waits for you, `$PM next [<delivery>]` for each task what comes next."
    old_tf4 = "4. Dispatch the next task of the issue at once. A review waiting without a reviewer is the PM's delay."
    ds_step2 = "2. 对每位手上有任务的成员发一条短消息"
    old_sch_blocked = "| `BLOCKED`, `RESUME` | A decision, an owner or a drop; `RESUME`: what it waited for is over |"
    old_sch_ret = "| `RETURNED`, `NOBODY` | Dispatch the author; the line says what the dispatch would refuse |"
    old_sch_review = "| `REVIEW` | Dispatch the reviewer |"
    return {
        "skill_blocks": len(skills),
        "pm_ok": len(skills) > 0 and "every line is handled in the same round" in skills[0]
                 and "pm wake --all" in skills[0] and "pm unblock <id>" in skills[0],
        "pm_owner_ok": len(skills) > 1 and "no issue without an owner" in skills[1].lower()
                       and "no open task without an assignee" in skills[1].lower() and "three lines" in skills[1],
        "tf1_ok": len(skills) > 2 and "`$PM wake --all`" in skills[2] and "same round" in skills[2]
                  and "`$PM unblock`" in skills[2],
        "tf4_ok": len(skills) > 3 and "5 minutes" in skills[3] and "REVIEW" in skills[3],
        "tf5_ok": len(skills) > 4 and "no issue without an owner" in skills[4].lower()
                  and "owner: PM — dispatch" in skills[4] and "three lines" in skills[4],
        "ds_ok": len(skills) > 5 and "所有者" in skills[5] and "担当者" in skills[5]
                 and "三行" in skills[5] and "owner: PM — dispatch" in skills[5]
                 and "under `## 约束`, a new bullet" in sec,
        "sch_ok": len(skills) > 6 and skills[6].startswith("| Line | What the PM does |")
                  and "`owner` and `assignee` columns" in skills[6]
                  and "`STALE-BLOCK`" in skills[6] and "`BLOCKED`" in skills[6] and "`RESUME`" in skills[6]
                  and "`PAUSED`" in skills[6] and "`RETURNED`" in skills[6] and "`NOBODY`" in skills[6]
                  and "`REVIEW`" in skills[6] and "5 minutes" in skills[6]
                  and "`PUSH-WAIT`" in skills[6] and "`TODO-HIGH`" in skills[6]
                  and "`$PM unblock <id>`" in skills[6],
        "old_pm_in_file": old_pm in pm_skill,
        "old_tf1_in_file": old_tf1 in tf_skill,
        "old_tf4_in_file": old_tf4 in tf_skill,
        "ds_step2_unchanged": ds_step2 in ds_skill,
        "old_sch_in_file": old_sch_blocked in sch_skill and old_sch_ret in sch_skill
                           and old_sch_review in sch_skill
                           and "STALE-BLOCK" not in sch_skill and "PUSH-WAIT" not in sch_skill
                           and "TODO-HIGH" not in sch_skill,
    }


def c076():
    sec = section_61a(design_text())
    show = open(os.path.join(REPO, "tools/pm/cli/src/show.rs"), encoding="utf8").read()
    return {
        "design_cols": "{:<13} {:<18} {:<10} {:<10} {since:<11}" in sec,
        "design_13": "{:<13}" in sec,
        "today_show_9": "{:<9} {:<18} {since:<11}" in show,
    }


CASES = [
    ("WF-001", "review 299s below", c001, []),
    ("WF-002", "review exactly 300s", c002, []),
    ("WF-003", "review 301s", c003, [f"REVIEW T0001-1 study: waits for a reviewer for 5 min; free: bob; pm dispatch T0001-1"]),
    ("WF-004", "review nobody free", c004, ["REVIEW T0001-1 study: waits for a reviewer for 5 min; nobody is free; pm dispatch T0001-1"]),
    ("WF-005", "review reviewer assigned", c005, []),
    ("WF-006", "reviewer-only task its turn", c006, ["REVIEW T0002-1 review: waits for a reviewer for 5 min; nobody is free; pm dispatch T0002-1"]),
    ("WF-007", "reviewer-only task before turn", c007, []),
    ("WF-008", "review 26 h", c008, ["REVIEW T0001-1 study: waits for a reviewer for 26 h; free: bob; pm dispatch T0001-1"]),
    ("WF-009", "returned 599s", c009, []),
    ("WF-010", "returned 601s author", c010, ["RETURNED T0001-1 study: returned 10 min ago, 1 returns, alice has not begun: pm resume alice"]),
    ("WF-011", "returned 601s no author", c011, ["RETURNED T0001-1 study: returned 10 min ago, 1 returns, nobody at it; was bob: pm dispatch T0001-1"]),
    ("WF-012", "returned agent finished one line", c012, ["RETURNED T0001-1 study: returned 10 min ago, 1 returns, alice has not begun: pm resume alice"]),
    ("WF-013", "returned 599s agent finished none", c013, []),
    ("WF-014", "reopened 0 returns", c014, ["RETURNED T0001-1 study: returned 10 min ago, 0 returns, nobody at it: pm dispatch T0001-1"]),
    ("WF-015", "returned 2 h 5 min", c015, ["RETURNED T0001-1 study: returned 2 h 5 min ago, 1 returns, alice has not begun: pm resume alice"]),
    ("WF-016", "unlinked 600s", c016, []),
    ("WF-017", "unlinked 601s", c017, [f"LOST T0001-1 study: alice: no agent has taken it up since {hhmm(T0)}: start it, or pm resume alice --new"]),
    ("WF-018", "agent finished doing", c018, ["LOST T0001-1 study: alice: its agent ended without a hand-over: pm resume alice"]),
    ("WF-019", "quiet 30 min", c019, []),
    ("WF-020", "quiet 121 min stale", c020, ["STALE T0001-1 study: alice, no activity for 121 minutes: pm resume alice"]),
    ("WF-021", "quiet 121 min with test run", c021, []),
    ("WF-022", "doing no author nobody", c022, ["NOBODY T0001-1 study: in work, and its next task has no author"]),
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
    ("WF-034", "task blocked 59 min", c034, ["BLOCKED T0001-1 study: alice: no manual"]),
    ("WF-035", "task blocked 61 min author", c035, ["STALE-BLOCK T0001-1 study: blocked for 61 min: alice: no manual; pm resume alice"]),
    ("WF-036", "task blocked 61 min no author", c036, ["STALE-BLOCK T0001-1 study: blocked for 61 min: nobody: no manual; pm dispatch T0001-1"]),
    ("WF-037", "flag on_item open 61 min", c037, ["PAUSED T0002: same file; waits for T0001"]),
    ("WF-038", "flag on_item done (state in OVER, no tasks)", c038, ["RESUME T0002: T0001 is done: 受阻 can be taken away (same file); pm unblock T0002"]),
    ("WF-039", "flag comment 61 min", c039, ["BLOCKED T0002: same file; waits for #5120"]),
    ("WF-040", "flag user human 61 min", c040, ["BLOCKED T0002: same file; waits for human"]),
    ("WF-041", "flag user pm 59 min", c041, ["BLOCKED T0002: same file; waits for pm"]),
    ("WF-042", "flag user pm 61 min", c042, [f"STALE-BLOCK T0002: blocked for 61 min: same file; waits for pm; pm unblock T0002"]),
    ("WF-043", "flag words 61 min task", c043, ["STALE-BLOCK T0001-1 study: blocked for 61 min: waits for a machine; waits for a pool machine; pm unblock T0001-1"]),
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
    ("WF-059", "todo high 24h1s", c059, ["TODO-HIGH T0002: high priority, todo for 24 h, not dispatched; owner: PM — dispatch T0002-1"]),
    ("WF-060", "todo high 24h1m", c060, ["TODO-HIGH T0002: high priority, todo for 24 h 1 min, not dispatched; owner: PM — dispatch T0002-1"]),
    ("WF-061", "todo high waits_for open", c061, []),
    ("WF-062", "todo high waits_for done", c062, ["TODO-HIGH T0002: high priority, todo for 25 h, not dispatched; owner: PM — dispatch T0002-1"]),
    ("WF-063", "todo high after open", c063, ["TODO-HIGH T0002: high priority, todo for 25 h, not dispatched; owner: PM — dispatch T0002-1"]),
    ("WF-064", "todo medium 25h", c064, []),
    ("WF-065", "high doing 25h", c065, []),
    ("WF-066", "todo high missing claims", c066, ["TODO-HIGH T0002: high priority, todo for 25 h, not dispatched; owner: PM — dispatch T0002-1"]),
    ("WF-067", "todo high imported age", c067, ["TODO-HIGH T0002: high priority, todo for 25 h, not dispatched; owner: PM — dispatch T0002-1"]),
    ("WF-068", "todo high no next task", c068, [f"TODO-HIGH T0002: high priority, todo for 25 h, not dispatched: pm state T0002 doing --why \"…\""]),
    ("WF-069", "todo high open child", c069, ["TODO-HIGH T0002: high priority, todo for 25 h, not dispatched; owner: PM — dispatch T0002-1"]),
    ("WF-070", "todo high unknown age", c070, []),
    ("WF-071", "KINDS order", c071, {"all": True, "failed": []}),
    ("WF-072", "how_long values", c072, ["60 min", "2 h", "24 h", "24 h 1 min", "5 min", "61 min"]),
    ("WF-073", "WATCH table in DESIGN", c073, WATCH),
    ("WF-074", "KINDS list in DESIGN", c074, KINDS),
    ("WF-075", "skills blocks and old lines", c075, {
        "skill_blocks": 7, "pm_ok": True, "pm_owner_ok": True, "tf1_ok": True, "tf4_ok": True,
        "tf5_ok": True, "ds_ok": True, "sch_ok": True,
        "old_pm_in_file": True, "old_tf1_in_file": True, "old_tf4_in_file": True,
        "ds_step2_unchanged": True, "old_sch_in_file": True,
    }),
    ("WF-076", "CLI kind and owner/assignee columns", c076, {
        "design_cols": True, "design_13": True, "today_show_9": True,
    }),
    ("WF-077", "returned task under blocked issue", c077, [
        "RETURNED T1168-2 design: returned 27 h ago, 1 returns, nobody at it; was bob: pm dispatch T1168-2",
        "BLOCKED T1168: 暂停：先做更急的"]),
    ("WF-078", "review task under blocked issue", c078, [
        "REVIEW T0010-1 code: waits for a reviewer for 5 min; free: bob; pm dispatch T0010-1",
        "BLOCKED T0010: 暂停"]),
    ("WF-079", "reviewer-only next task 299s", c079, []),
    ("WF-080", "reviewer-only next task 301s REVIEW only", c080, ["REVIEW T0002-1 review: waits for a reviewer for 5 min; nobody is free; pm dispatch T0002-1"]),
    ("WF-081", "reviewer-only task reviewer assigned no NOBODY", c081, []),
    ("WF-082", "author-role doing no author at 301s NOBODY only", c082, ["NOBODY T0001-1 study: in work, and its next task has no author"]),
    ("WF-083", "returned exactly 600s", c083, []),
    ("WF-084", "task blocked exactly 3600s author", c084, ["BLOCKED T0001-1 study: alice: no manual"]),
    ("WF-085", "task blocked 3601s author", c085, ["STALE-BLOCK T0001-1 study: blocked for 60 min: alice: no manual; pm resume alice"]),
    ("WF-086", "task blocked exactly 3600s no author", c086, ["BLOCKED T0001-1 study: nobody: no manual"]),
    ("WF-087", "flag pm exactly 3600s", c087, ["BLOCKED T0002: same file; waits for pm"]),
    ("WF-088", "flag pm 3601s", c088, ['STALE-BLOCK T0002: blocked for 60 min: same file; waits for pm; pm unblock T0002']),
    ("WF-089", "flag member 59 min", c089, ["BLOCKED T0002: same file; waits for wen-ru"]),
    ("WF-090", "flag member exactly 3600s", c090, ["BLOCKED T0002: same file; waits for wen-ru"]),
    ("WF-091", "flag member 3601s", c091, ['STALE-BLOCK T0002: blocked for 60 min: same file; waits for wen-ru; pm unblock T0002']),
    ("WF-092", "flag words exactly 3600s task", c092, ["BLOCKED T0001-1 study: waits for a machine; waits for a pool machine"]),
    ("WF-093", "flag words 3601s task", c093, ["STALE-BLOCK T0001-1 study: blocked for 60 min: waits for a machine; waits for a pool machine; pm unblock T0001-1"]),
    ("WF-094", "joined exactly 3600s", c094, []),
    ("WF-095", "joined 3601s", c095, ["PUSH-WAIT T1406: joined 19ead82d3d 60 min ago, not pushed: pm delivery open"]),
    ("WF-096", "owner default PM issue line", c096, ['STALE-BLOCK T0002 owner=PM assignee=-: waits for T0001 (done): the block is stale; pm state T0002 doing --why "…"']),
    ("WF-097", "owner set to member issue line", c097, ['STALE-BLOCK T0002 owner=wen-ru assignee=-: waits for T0001 (done): the block is stale; pm state T0002 doing --why "…"']),
    ("WF-098", "task line owner PM assignee author alice", c098, ["RETURNED T0001-1 study owner=PM assignee=alice: returned 10 min ago, 1 returns, alice has not begun: pm resume alice"]),
    ("WF-099", "task line owner PM assignee none (reviewer bob bound, not in review, no author)", c099, ["STALE-BLOCK T0001-1 study owner=PM assignee=-: blocked for 61 min: nobody: no manual; pm dispatch T0001-1"]),
    ("WF-100", "todo high owner wen-ru", c100, ["TODO-HIGH T0002 owner=wen-ru assignee=-: high priority, todo for 25 h, not dispatched; owner: wen-ru — dispatch T0002-1"]),
    ("WF-101", "todo high next task has assignee", c101, []),
    ("WF-102", "owner set pm, member and refusals", c102, [None, "wen-ru", "There is no member ghost.", "ghost is retired.",
        "B001 is no issue and no task: it has requests of its own.",
        "owner of T0001-1 cannot be set here. These can: title, short."]),
    ("WF-103", "example of 8 readback", c103, {
        "no_day": True, "count_matches": True,
        "nobody_parts": True, "nobody_cols": True, "order": True,
        "cols": True,
        "whats": ["i-066288…", "T0918", "T1213-3 code", "T1268-3 code", "T1207-3 code",
                  "T1146-2 design", "T1406", "T1286-3 code", "T0004", "T1123"],
        "what_match": True,
        "roles": ["- / -", "PM / -", "PM / zhou-mu", "PM / -", "PM / ye-qing", "PM / wen-ru",
                  "PM / -", "PM / -", "PM / -", "PM / -"],
        "roles_match": True,
        "both_examples": True, "texts_match": True, "since_match": True,
        "stale_since": "01-02 12:56",
    }),
    ("WF-104", "order sentence readback", c104, {
        "machine_sentence": True, "todo_sentence": True, "old_sentence_gone": True,
    }),
    ("WF-105", "two roles readback in DESIGN", c105, {
        "issue_owner_field": True, "two_roles": True, "set_term": True,
        "todo_owner_words": True, "lines_roles": True,
        "assignee_rule": True, "in_review": True,
        "assignee_one_place": True, "delivery_owner": True, "release_paths": True,
        "rule1_open": True, "hint_unblock": True, "since_rule": True,
        "todo_key": True, "line_key": True, "report_columns": True,
        "over_rule": True, "cut_part_rule": True, "rule6_excluded": True,
        "roles_source": True, "since_lost_stale": True,
        "rule3_through": True, "rule6_refusal": True, "last_fields": True,
        "owners_owner_role": True, "rule1_summaries": True,
        "rulef_summaries": True, "stale_row_wording": True,
        "resume_row": True, "no_dropped_qualifier": True,
        "all_61_rows_vs_rules": True, "summary_41_vs_rules": True,
    }),
    ("WF-106", "review both author and reviewer open assignee reviewer", c106, [
        f"LOST T0001-1 code owner=PM assignee=bob: bob: no agent has taken it up since {hhmm(T0)}: start it, or pm resume bob --new"]),
    ("WF-107", "review only author open assignee author", c107, [
        "REVIEW T0001-1 code owner=PM assignee=alice: waits for a reviewer for 5 min; free: bob; pm dispatch T0001-1"]),
    ("WF-108", "unlinked 599s below", c108, []),
    ("WF-109", "quiet 119 min below", c109, []),
    ("WF-110", "quiet 120 min at", c110, []),
    ("WF-111", "blocked task both author and reviewer bound assignee author", c111, [
        "BLOCKED T0001-1 study owner=PM assignee=alice: alice: no manual"]),
    ("WF-112", "rule 5 since is the flag's time, not the state's", c112, ["STALE-BLOCK T0002 since=0"]),
    ("WF-113", "rule 7 since is the state change, not the flag's time", c113, ["BLOCKED T0002 since=-86400"]),
    ("WF-114", "rule 7 imported old block no state change since null", c114, ["BLOCKED T0002 since=null"]),
    ("WF-115", "rule 1 since is the state change", c115, ["STALE-BLOCK T0002 since=-7200"]),
    ("WF-116", "rule 2 since is the state change", c116, ["PAUSED T0002 since=-7200"]),
    ("WF-117", "rule 6 task blocked since is the state change", c117, ["STALE-BLOCK T0001-1 study since=-7200"]),
    ("WF-118", "owner release on retire or only_members", c118, {
        "T0001": "PM", "T0002": "PM", "T0003": "wen-ru", "T0004": "PM", "T0005": "wen-ru"}),
    ("WF-119", "delivery BOX line owner PM assignee -", c119, [
        "BOX B001 owner=PM assignee=-: its hard stop was 14:13: take out what is not green; pm check B001"]),
    ("WF-120", "TODO-HIGH key empty in both branches", c120, ["T0002//T0002", "T0002//T0002"]),
    ("WF-121", "pm unblock ends flag, blocked to doing, refusal without either", c121, [
        {"state": "doing", "flag": False, "refusal": None},
        {"state": "doing", "flag": False, "refusal": None},
        {"state": "doing", "flag": False, "refusal": "T0002 没有标记“受阻”。"}]),
    ("WF-122", "blocked issue waits only on a cut part done after the block", c122, [
        'STALE-BLOCK T0002: waits for T0003 (done): the block is stale; pm state T0002 doing --why "…"']),
    ("WF-123", "task blocked under a blocked issue has no line of its own", c123, [
        "BLOCKED T0002: the dependency", "BLOCKED T0002: the dependency"]),
    ("WF-124", "rule c since of LOST and STALE", c124, [
        "LOST T0001-1 study since=0", "LOST T0001-1 study since=-300",
        "STALE T0001-1 study since=-8040"]),
    ("WF-125", "lines whose item is no owner record have empty owner and assignee", c125, [
        "- / -", "- / -", "wen-ru / -", "- / -"]),
    ("WF-126", "cut part done before the block does not count", c126, [
        "BLOCKED T0002: cut"]),
    ("WF-127", "flag on doing issue with all tasks passed (through) RESUME", c127, [
        "RESUME T0002: T0001 is done: 受阻 can be taken away (same file); pm unblock T0002"]),
    ("WF-128", "flag on merge-queue issue with an open task PAUSED", c128, [
        "PAUSED T0002: same file; waits for T0001"]),
]
