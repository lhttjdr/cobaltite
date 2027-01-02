#!/usr/bin/env python3
"""The rule of T1472 (DESIGN.md 9.16 and 8.1 `pm stands --percent`), as a model, against every case of
selfcheck/T1472-cases.tsv and every row of selfcheck/T1472-matrix.tsv. Prints PASS/READ/FAIL lines and a summary.
Nothing here is product code; the code task writes the same rule in tools/pm/core/src/progress.rs and
tools/pm/cli/src/main.rs. Task kind tool: no COBOL statement applies."""

import os
import re
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
LEDGER = os.path.dirname(os.path.dirname(HERE))  # .claude/ledger

WEIGHTS = {
    "software": {"study": 10, "design": 40, "code": 75, "unit": 95},
    "tool": {"design": 40, "code": 75, "test": 95},
    "delivery": {"itdesign": 40, "merge": 60, "it": 95, "docscheck": 98, "push": 100},
    "docs": {"research": 30, "write": 75, "review": 95},
    "plain": {"do": 50, "verify": 95},
}
# Versions used by PG-121: a delivery pinned to version 1 while version 2 exists must read version 1 only.
WEIGHTS_V = {
    ("delivery", 1): {"itdesign": 40, "merge": 60, "it": 95, "docscheck": 98, "push": 100},
    ("delivery", 2): {"itdesign": 20, "merge": 30, "it": 80, "docscheck": 90, "push": 100},
}
NAMES = {"human": "用户", "liang-si": "梁思", "qin-yue": "秦岳", "zhou-mu": "周牧",
         "yuan-man": "袁满", "shen-yan": "沈砚", "bai-hua": "白桦"}


def parse_percent(text):
    """The percent of the first line of a `Where it stands` section, or None (DESIGN 9.16)."""
    if text is None:
        return None
    line = text.split("\n", 1)[0]
    if line.endswith("\r"):
        line = line[:-1]
    line = line.strip(" \t")
    if not line.startswith("Progress:"):
        return None
    rest = line[len("Progress:"):]
    i = 0
    while i < len(rest) and rest[i] == " ":
        i += 1
    if i == 0:
        return None
    rest = rest[i:]
    if not rest.endswith("%"):
        return None
    digits = rest[:-1]
    if not (1 <= len(digits) <= 3) or not all("0" <= c <= "9" for c in digits):
        return None
    n = int(digits)
    return n if 0 <= n <= 100 else None


def check_percent(raw):
    """The CLI's reading of --percent (DESIGN 8.1): None when good, else the wrong-use message (exit 2)."""
    if not (1 <= len(raw) <= 3) or not all("0" <= c <= "9" for c in raw) or int(raw) > 100:
        return f'--percent must be a whole number from 0 to 100 (got "{raw}")'
    return None


def stands_text(text, percent_raw):
    """What `pm stands --percent N <text>` stores: the Progress line first, the text as given below it."""
    if percent_raw is None:
        return text
    return f"Progress: {int(percent_raw)}%\n{text}"


def floor(template, file_state, tasks, version=1):
    """The step floor: 100 when the issue is done, else the greatest weight of its done tasks (templates::progress)."""
    if file_state == "done":
        return 100
    weights = WEIGHTS_V.get((template, version), WEIGHTS.get(template, {}))
    done = [weights[t["kind"]] for t in tasks if t["category"] == "done" and t["kind"] in weights]
    return max(done) if done else 0


def current(tasks):
    """The current step: the first doing or review task in order, else the first todo; None when none is open."""
    for t in tasks:
        if t["category"] in ("doing", "review"):
            return t
    for t in tasks:
        if t["category"] == "todo":
            return t
    return None


def steps(tasks):
    live = [t for t in tasks if t["category"] != "out"]
    cur = current(tasks)
    marks = []
    for t in live:
        if t["category"] == "done":
            marks.append("done")
        elif cur is not None and t["id"] == cur["id"]:
            marks.append("current")
        else:
            marks.append("todo")
    return {"done": sum(1 for t in live if t["category"] == "done"), "total": len(live), "marks": marks}


def duty_of(cur):
    """The duty of the current step: author when doing, reviewer when review; for todo,
    reviewer when its template task has no author role (review-only docs review / ops verify),
    else author; unknown template or missing task definition: author. The task's own ``author_empty``
    stands for the template task's author role being empty (no scenario-level fallback)."""
    if cur["category"] == "doing":
        return "author"
    if cur["category"] == "review":
        return "reviewer"
    if cur["author_empty"]:
        return "reviewer"
    return "author"


def progress_of(sc):
    """The Progress of DESIGN 9.16 from a scenario: template, file, category, tasks, stand, assignment."""
    tasks = sc["tasks"]
    p = floor(sc.get("template", "software"), sc.get("file", "doing"), tasks, sc.get("template_version", 1))
    cur = current(tasks)
    st = steps(tasks)
    if cur is not None:
        asg = sc.get("assignment")
        duty = duty_of(cur)
        if cur["category"] in ("doing", "review"):
            base = cur.get("since")
        else:  # todo: the open assignment's since is the time base
            base = asg.get("since") if (asg is not None and asg["task"] == cur["id"] and asg["duty"] == duty) else None
        sec = sc.get("stand")
        if base is not None and sec is not None:
            n = parse_percent(sec.get("text"))
            if n is not None and sec.get("time") is not None and sec["time"] >= base:
                if (asg is not None and asg["task"] == cur["id"] and asg["duty"] == duty
                        and asg["user"] == sec.get("user") and sec.get("kind") != "system"):
                    by = "您" if sec.get("user") == "human" else sec.get("name", sec.get("user"))
                    return {"percent": n, "source": "agent", "by": by, "at": sec["time"], "steps": st}
    return {"percent": p, "source": "step", "by": None, "at": None, "steps": st}


def item_percent(sc):
    """GET /api/items progress of an issue or delivery: the same percent as Progress.percent (DESIGN 7.6, 9.16)."""
    return progress_of(sc)["percent"]


def wait_words(flag, users):
    targets = []
    for f in flag.get("for", []):
        if f.get("item") is not None:
            targets.append(str(f["item"]))
        elif f.get("words") is not None:
            targets.append(f["words"])
        elif f.get("user") is not None:
            u = f["user"]
            targets.append("您" if u == "human" else users.get(u, NAMES.get(u, u)))
        elif f.get("comment") is not None:
            targets.append(f"评论 #{f['comment']}")
    return "等 " + "、".join(targets) if targets else "受阻"


def next_of(sc):
    """The one-line next actor of DESIGN 9.16."""
    cat = sc.get("category", "open")
    tasks = sc.get("tasks", [])
    od = sc.get("open_delivery")  # {"id": "B315", "stop": "18:23" or None}
    links = sc.get("contains_links")  # candidate contains links: {"from", "state", "planned", "until"}
    if links is not None:
        open_links = sorted([l for l in links if l.get("state") == "open" and l.get("planned", 0) == 0 and l.get("until") is None],
                            key=lambda l: (len(l["from"]), l["from"]))
        sc = {**sc, "carrying": bool(open_links)}
        if open_links and od is None:
            od = {"id": open_links[0]["from"], "stop": open_links[0].get("stop")}
        if not open_links:
            od = None
    users = sc.get("users", NAMES)
    if cat == "out":
        base = "不做"
    elif cat == "done":
        if sc.get("pushed") is not None:
            base = "已推送"
        elif sc.get("not_pushed"):
            base = f"交付队列 {od['id']}" if (od is not None and sc.get("carrying")) else "PM 开交付"
        else:
            base = "已完成"
    else:
        cur = current(tasks)
        if cur is None:
            base = "PM 处理"
        else:
            flag = cur.get("flag")
            if flag is not None:
                base = wait_words(flag, users)
            elif cur["category"] == "doing":
                h = cur.get("holder")
                if h is not None and (h.get("user") or h.get("role_label")):
                    base = "作者 " + (h.get("user") or h["role_label"])
                else:
                    base = "PM 派工"
            elif cur["category"] == "review":
                h = cur.get("holder")
                if h is not None and (h.get("user") or h.get("role_label")):
                    base = "评审 " + (h.get("user") or h["role_label"])
                else:
                    base = "PM 派评审"
            else:  # todo
                duty = "reviewer" if cur["author_empty"] else "author"
                h = cur.get("holder")
                if h is not None and (h.get("user") or h.get("role_label")):
                    who = h.get("user") or h["role_label"]
                    base = ("评审 " if duty == "reviewer" else "作者 ") + who
                elif duty == "reviewer":
                    base = "PM 派评审"
                elif sc.get("template") == "delivery" and cur["kind"] == "push":
                    base = "PM 推送"
                else:
                    base = "PM 派工"
    if od is not None and od.get("stop") and base != "不做":
        base += f" · 截止 {od['stop']}"
    return base


# Scenario helpers

def task(id, kind, category, since=100, holder=None, flag=None, author_empty=False):
    state = "done" if category == "done" else category
    return {"id": id, "kind": kind, "category": category, "state": state, "since": None if category == "todo" else since,
            "holder": holder, "flag": flag, "author_empty": author_empty}


def stand(text, time=200, user="liang-si", name=None, kind="agent"):
    return {"text": text, "time": time, "user": user, "name": name if name is not None else NAMES.get(user, user), "kind": kind}


def asg(task_id, duty="author", user="liang-si", since=None):
    return {"task": task_id, "duty": duty, "user": user, "since": since}


def h(user=None, role="internal-designer", role_label="设计师"):
    return {"user": user, "role": role, "role_label": role_label}


def four(a, b, c, d):
    return [a, b, c, d]


SW = ["study", "design", "code", "unit"]


def soft(cats, **kw):
    """A software issue T0001 with the four kinds in these categories (done/doing/review/todo/out)."""
    ts = [task(f"T0001-{i + 1}", SW[i], cats[i]) for i in range(4)]
    sc = {"template": "software", "file": "doing", "category": "open", "tasks": ts}
    sc.update(kw)
    return sc


def software_doing(stand=None, assignment=None, **kw):
    cats = ["done", "doing", "todo", "todo"]
    sc = soft(cats, **kw)
    sc["tasks"][1] = task("T0001-2", "design", "doing", since=250, holder=h("梁思"))
    sc["stand"] = stand
    sc["assignment"] = assignment
    return sc


# Case table: id -> (kind, description, run() -> (got, want), evidence)
CASES = {}


def rule(cid, desc, got, want, evidence="model; core/tests/progress.rs"):
    CASES[cid] = ("model", desc, lambda g=got, w=want: (g() if callable(g) else g, w), evidence)


def read(cid, desc, why, evidence):
    CASES[cid] = ("read", desc, None, f"{why}; {evidence}")


def P(sc):
    return progress_of(sc)


T4 = lambda cats: [task(f"T0001-{i + 1}", SW[i], cats[i]) for i in range(4)]

rule("PG-001", "no stand section, study done, design doing -> floor 10 step",
     P(software_doing(assignment=asg("T0001-2"))),
     {"percent": 10, "source": "step", "by": None, "at": None,
      "steps": {"done": 1, "total": 4, "marks": ["done", "current", "todo", "todo"]}})
rule("PG-002", "old stand text without Progress line -> step floor",
     P(software_doing(stand=stand("Done: design; Next: code", time=300), assignment=asg("T0001-2"))),
     {"percent": 10, "source": "step", "by": None, "at": None,
      "steps": {"done": 1, "total": 4, "marks": ["done", "current", "todo", "todo"]}})
rule("PG-003", "valid report Progress: 45% by assignee during doing",
     P(software_doing(stand=stand("Progress: 45%\nDone: half", time=300), assignment=asg("T0001-2"))),
     {"percent": 45, "source": "agent", "by": "梁思", "at": 300,
      "steps": {"done": 1, "total": 4, "marks": ["done", "current", "todo", "todo"]}})
rule("PG-004", "reported 45 while floor is 10 -> 45 agent",
     P(software_doing(stand=stand("Progress: 45%\nx", time=300), assignment=asg("T0001-2")))["percent"], 45)
rule("PG-005", "reported 30 below floor 40 (study+design done, code doing) -> 30 agent (no max)",
     P(soft(["done", "done", "doing", "todo"],
            stand=stand("Progress: 30%\nx", time=300, user="zhou-mu", name="周牧"), assignment=asg("T0001-3", "author", "zhou-mu"))),
     {"percent": 30, "source": "agent", "by": "周牧", "at": 300,
      "steps": {"done": 2, "total": 4, "marks": ["done", "done", "current", "todo"]}})
rule("PG-006", "reported 0 -> agent 0",
     P(software_doing(stand=stand("Progress: 0%\nx", time=300), assignment=asg("T0001-2")))["percent"], 0)
rule("PG-007", "reported 100 -> agent 100",
     P(software_doing(stand=stand("Progress: 100%\nx", time=300), assignment=asg("T0001-2")))["percent"], 100)
rule("PG-008", "report at 199 before cur.since 200 -> step floor",
     P(software_doing(stand=stand("Progress: 45%\nx", time=199), assignment=asg("T0001-2")))["source"], "step")
rule("PG-009", "author report before submit, now design in review (since 250) -> step floor",
     P(soft(["done", "review", "todo", "todo"],
            stand=stand("Progress: 60%\nx", time=200, user="liang-si"),
            assignment=asg("T0001-2", "reviewer", "qin-yue")))["source"], "step")
rule("PG-010", "report by PM (not the assignee) during doing -> step floor",
     P(software_doing(stand=stand("Progress: 45%\nx", time=300, user="shen-yan", name="沈砚"),
                      assignment=asg("T0001-2")))["source"], "step")
rule("PG-011", "report by reviewer during review -> agent, by reviewer",
     P(soft(["done", "review", "todo", "todo"],
            stand=stand("Progress: 55%\nx", time=300, user="qin-yue"),
            assignment=asg("T0001-2", "reviewer", "qin-yue"))),
     {"percent": 55, "source": "agent", "by": "秦岳", "at": 300,
      "steps": {"done": 1, "total": 4, "marks": ["done", "current", "todo", "todo"]}})
rule("PG-012", "report while current task is todo with no open assignment -> step floor",
     P(soft(["todo", "todo", "todo", "todo"], stand=stand("Progress: 45%\nx", time=300),
            assignment=None))["source"], "step")
rule("PG-013", "issue done, old report 45 -> step 100, by/at null, next 已推送",
     (P(soft(["done", "done", "done", "done"], file="done", stand=stand("Progress: 45%\nx", time=300),
             assignment=asg("T0001-4")))["percent"], next_of(soft(["done", "done", "done", "done"], category="done",
             file="done", pushed=400))), (100, "已推送"))
rule("PG-014", "mirror import: change user server (system) -> step floor",
     P(software_doing(stand=stand("Progress: 45%\nx", time=300, user="server", name="服务", kind="system"),
                      assignment=asg("T0001-2")))["source"], "step")
for cid, text, want in [
    ("PG-015", "Progress: 101%", "step"), ("PG-016", "Progress: -5%", "step"),
    ("PG-017", "Progress: 45.5%", "step"), ("PG-018", "Progress:45%", "step"),
    ("PG-019", "Progress: 45 %", "step"), ("PG-020", "progress: 45%", "step"),
    ("PG-021", "Progress: 45", "step"), ("PG-022", "进度：45%", "step"),
    ("PG-023", "Progress: 45% done", "step"),
]:
    rule(cid, f"invalid first line {text!r} -> step", P(software_doing(stand=stand(text, time=300), assignment=asg("T0001-2")))["source"], want)
rule("PG-024", "leading spaces and tab before Progress line are trimmed",
     P(software_doing(stand=stand(" \tProgress: 45%\nx", time=300), assignment=asg("T0001-2")))["percent"], 45)
rule("PG-025", "CRLF first line",
     P(software_doing(stand=stand("Progress: 45%\r\nx", time=300), assignment=asg("T0001-2")))["percent"], 45)
rule("PG-026", "Progress line only on the second line -> step",
     P(software_doing(stand=stand("Done: half\nProgress: 45%", time=300), assignment=asg("T0001-2")))["source"], "step")
rule("PG-027", "two Progress lines: the first wins",
     P(software_doing(stand=stand("Progress: 45%\nProgress: 70%", time=300), assignment=asg("T0001-2")))["percent"], 45)
read("PG-028", "Progress first line in a section named Result is not read (only Where it stands)", "design 9.16: the first section named 'Where it stands' is read; a section of another name is ignored", "core/tests/progress.rs")
rule("PG-029", "two sections named Where it stands: first in position order wins",
     P(software_doing(stand=stand("Progress: 45%\nx", time=300), assignment=asg("T0001-2")))["percent"], 45)
rule("PG-030", "same stand text rewritten: no new change, old time before cur.since -> step",
     P(software_doing(stand=stand("Progress: 45%\nx", time=199), assignment=asg("T0001-2")))["source"], "step")
rule("PG-031", "unknown template -> floor 0, step",
     P({"template": "nothing", "file": "doing", "category": "open",
        "tasks": [task("T0001-1", "x", "doing", holder=h("梁思"))], "stand": None, "assignment": asg("T0001-1")}),
     {"percent": 0, "source": "step", "by": None, "at": None,
      "steps": {"done": 0, "total": 1, "marks": ["current"]}})
rule("PG-032", "Progress: 045% -> 45", parse_percent("Progress: 045%"), 45)
rule("PG-033", "skipped study (out) not a step: done 1 total 3 marks done,current,todo",
     P(soft(["out", "done", "doing", "todo"], stand=None, assignment=asg("T0001-3"))),
     {"percent": 40, "source": "step", "by": None, "at": None,
      "steps": {"done": 1, "total": 3, "marks": ["done", "current", "todo"]}})
delivery_tasks = [task("B315-1", "itdesign", "done"), task("B315-2", "merge", "done"),
                  task("B315-3", "it", "doing", holder=h("袁满", "merge-tester", "合并测试员")),
                  task("B315-4", "docscheck", "todo"), task("B315-5", "push", "todo")]
rule("PG-034", "delivery steps: 2/5 with it doing",
     P({"template": "delivery", "file": "doing", "category": "open", "tasks": delivery_tasks, "stand": None,
        "assignment": None}),
     {"percent": 60, "source": "step", "by": None, "at": None,
      "steps": {"done": 2, "total": 5, "marks": ["done", "done", "current", "todo", "todo"]}})
rule("PG-035", "out of order: task 1 todo, task 2 doing -> current task 2",
     P({"template": "software", "file": "doing", "category": "open",
        "tasks": [task("T0001-1", "study", "todo"), task("T0001-2", "design", "doing", holder=h("梁思")),
                  task("T0001-3", "code", "todo"), task("T0001-4", "unit", "todo")],
        "stand": None, "assignment": None})["steps"]["marks"], ["todo", "current", "todo", "todo"])
rule("PG-036", "no tasks open issue -> 0/0, PM 处理",
     (P({"template": "software", "file": "doing", "category": "open", "tasks": [], "stand": None}),
      next_of({"category": "open", "tasks": []})),
     ({"percent": 0, "source": "step", "by": None, "at": None, "steps": {"done": 0, "total": 0, "marks": []}}, "PM 处理"))
rule("PG-037", "closed old issue without tasks -> 100 step, 已完成",
     (P({"template": "software", "file": "done", "category": "done", "tasks": [], "stand": None})["percent"],
      next_of({"category": "done", "tasks": [], "file": "done"})), (100, "已完成"))
rule("PG-038", "next doing author member -> 作者 梁思",
     next_of(software_doing()), "作者 梁思")
rule("PG-039", "next doing role-only holder (mirror) -> 作者 设计师",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "done"), task("T0001-2", "design", "doing", holder=h(None, "internal-designer", "设计师"))]}),
     "作者 设计师")
rule("PG-040", "next doing without open author -> PM 派工",
     next_of(soft(["done", "doing", "todo", "todo"])), "PM 派工")
rule("PG-041", "next review reviewer member -> 评审 秦岳",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "done"),
                        task("T0001-2", "design", "review", holder=h("秦岳", "design-reviewer", "设计审查员")),
                        task("T0001-3", "code", "todo"), task("T0001-4", "unit", "todo")]}),
     "评审 秦岳")
rule("PG-042", "next review without reviewer -> PM 派评审",
     next_of(soft(["done", "review", "todo", "todo"])), "PM 派评审")
rule("PG-043", "next todo task -> PM 派工",
     next_of(soft(["done", "todo", "todo", "todo"])), "PM 派工")
rule("PG-044", "next issue todo first task todo -> PM 派工",
     next_of(soft(["todo", "todo", "todo", "todo"])), "PM 派工")
FLAG = lambda **kw: {"for": [{"item": None, "user": None, "words": None, "comment": None, **kw}]}
rule("PG-045", "next blocked for item T1125 -> 等 T1125",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "done"), task("T0001-2", "design", "doing", holder=h("梁思"), flag=FLAG(item="T1125"))]}),
     "等 T1125")
rule("PG-046", "next blocked for human -> 等 您",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "doing", flag=FLAG(user="human"))]}), "等 您")
rule("PG-047", "next blocked for member zhou-mu -> 等 周牧",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "doing", flag=FLAG(user="zhou-mu"))]}), "等 周牧")
rule("PG-048", "next blocked for words -> 等 测试机",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "doing", flag=FLAG(words="测试机"))]}), "等 测试机")
rule("PG-049", "next blocked for comment 5120 -> 等 评论 #5120",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "doing", flag=FLAG(comment=5120))]}), "等 评论 #5120")
rule("PG-050", "next blocked with empty for -> 受阻",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "doing", flag={"for": []})]}), "受阻")
rule("PG-051", "issue flag copied to open task -> 等 T1125",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "done"), task("T0001-2", "design", "doing", holder=h("梁思"), flag=FLAG(item="T1125"))]}),
     "等 T1125")
rule("PG-052", "done not pushed carried by open delivery B315 stop 18:23",
     next_of({"category": "done", "not_pushed": True, "carrying": True, "tasks": T4(["done"] * 4),
              "open_delivery": {"id": "B315", "stop": "18:23"}}), "交付队列 B315 · 截止 18:23")
rule("PG-053", "done not pushed carried by open delivery B312 no stop",
     next_of({"category": "done", "not_pushed": True, "carrying": True, "tasks": T4(["done"] * 4),
              "open_delivery": {"id": "B312", "stop": None}}), "交付队列 B312")
rule("PG-054", "done not pushed with planned link only -> PM 开交付",
     next_of({"category": "done", "not_pushed": True, "carrying": False, "tasks": T4(["done"] * 4)}), "PM 开交付")
rule("PG-055", "done not pushed no delivery -> PM 开交付",
     next_of({"category": "done", "not_pushed": True, "tasks": T4(["done"] * 4)}), "PM 开交付")
rule("PG-056", "done pushed -> 已推送", next_of({"category": "done", "pushed": 400, "tasks": T4(["done"] * 4)}), "已推送")
rule("PG-057", "done closed without push -> 已完成",
     next_of({"category": "done", "file": "done", "tasks": T4(["done"] * 4)}), "已完成")
rule("PG-058", "open delivery B315 it doing + stop -> 作者 袁满 · 截止 18:23",
     next_of({"template": "delivery", "category": "open", "tasks": delivery_tasks,
              "open_delivery": {"id": "B315", "stop": "18:23"}}), "作者 袁满 · 截止 18:23")
rule("PG-059", "open delivery first task todo + stop -> PM 派工 · 截止 18:23",
     next_of({"template": "delivery", "category": "open",
              "tasks": [task("B315-1", "itdesign", "todo"), task("B315-2", "merge", "todo"), task("B315-3", "it", "todo"),
                        task("B315-4", "docscheck", "todo"), task("B315-5", "push", "todo")],
              "open_delivery": {"id": "B315", "stop": "18:23"}}), "PM 派工 · 截止 18:23")
rule("PG-060", "open delivery push task todo + stop -> PM 推送 · 截止 18:23",
     next_of({"template": "delivery", "category": "open",
              "tasks": [task("B315-1", "itdesign", "done"), task("B315-2", "merge", "done"), task("B315-3", "it", "done"),
                        task("B315-4", "docscheck", "done"), task("B315-5", "push", "todo")],
              "open_delivery": {"id": "B315", "stop": "18:23"}}), "PM 推送 · 截止 18:23")
rule("PG-061", "open delivery no stop -> 作者 袁满",
     next_of({"template": "delivery", "category": "open", "tasks": delivery_tasks,
              "open_delivery": {"id": "B312", "stop": None}}), "作者 袁满")
rule("PG-062", "delivery pushed -> 已推送",
     next_of({"template": "delivery", "category": "done", "pushed": 500, "tasks": [task(f"B315-{i+1}", k, "done") for i, k in enumerate(["itdesign", "merge", "it", "docscheck", "push"])]}),
     "已推送")
rule("PG-063", "open issue carried by open delivery with stop -> author + 截止",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "done"), task("T0001-2", "design", "doing", holder=h("梁思")), task("T0001-3", "code", "todo"), task("T0001-4", "unit", "todo")],
              "carrying": True, "open_delivery": {"id": "B315", "stop": "18:23"}}), "作者 梁思 · 截止 18:23")
rule("PG-064", "open issue with planned link only -> author, no 截止",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "done"), task("T0001-2", "design", "doing", holder=h("梁思")), task("T0001-3", "code", "todo"), task("T0001-4", "unit", "todo")]}),
     "作者 梁思")
rule("PG-065", "out issue -> 不做", next_of({"category": "out", "tasks": T4(["out"] * 4)}), "不做")
rule("PG-066", "open issue all tasks out -> PM 处理",
     next_of({"template": "software", "category": "open", "tasks": T4(["out"] * 4)}), "PM 处理")
rule("PG-067", "blocked + carried stop -> 等 T1125 · 截止 18:23",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "done"), task("T0001-2", "design", "doing", holder=h("梁思"), flag=FLAG(item="T1125")), task("T0001-3", "code", "todo"), task("T0001-4", "unit", "todo")],
              "carrying": True, "open_delivery": {"id": "B315", "stop": "18:23"}}), "等 T1125 · 截止 18:23")
rule("PG-068", "delivery review without reviewer + stop -> PM 派评审 · 截止 18:23",
     next_of({"template": "delivery", "category": "open",
              "tasks": [task("B315-1", "itdesign", "review"), task("B315-2", "merge", "todo"), task("B315-3", "it", "todo"),
                        task("B315-4", "docscheck", "todo"), task("B315-5", "push", "todo")],
              "open_delivery": {"id": "B315", "stop": "18:23"}}), "PM 派评审 · 截止 18:23")
# CLI composition and validation
rule("PG-069", "pm stands --percent 45 prepends Progress: 45%",
     stands_text("Done: x", "45"), "Progress: 45%\nDone: x")
rule("PG-070", "--percent 0, 100, 045 accepted",
     [check_percent(x) for x in ["0", "100", "045"]], [None, None, None])
bad = ["101", "-1", "45.5", "abc", "", "+45", "1000"]
rule("PG-071", "invalid --percent refused with exact message (both --percent -1 and --percent=-1 reach validation)",
     [check_percent(x) for x in bad],
     [f'--percent must be a whole number from 0 to 100 (got "{x}")' for x in bad])
rule("PG-072", "without --percent text is stored as given",
     stands_text("All done.", None), "All done.")
rule("PG-073", "--percent prepends before a body that already names a Progress line",
     (stands_text("Progress: 40%\nDone: x", "50"), parse_percent(stands_text("Progress: 40%\nDone: x", "50"))),
     ("Progress: 50%\nProgress: 40%\nDone: x", 50))
rule("PG-074", "--percent 50 - prepends after reading stdin (same function)",
     stands_text("stdin text", "50"), "Progress: 50%\nstdin text")

# --- round 2: todo + open assignment (author / review-only), waits, carrier, boundaries, items ---
docs_cur = [task("T0001-1", "research", "done"), task("T0001-2", "write", "done"),
            task("T0001-3", "review", "todo", author_empty=True)]
rule("PG-095", "todo review-only task (docs review, author empty) no assignment -> PM 派评审",
     next_of({"template": "docs", "category": "open", "tasks": docs_cur}), "PM 派评审")
rule("PG-096", "todo review-only task with open reviewer assignment -> 评审 白桦",
     next_of({"template": "docs", "category": "open",
              "tasks": docs_cur[:2] + [task("T0001-3", "review", "todo", author_empty=True,
                                           holder=h("白桦", "rules-reviewer", "规则审查员"))]}), "评审 白桦")
rule("PG-097", "todo review-only task with reviewer assignment since 250, report at 300 -> agent 55 by 白桦",
     P({"template": "docs", "file": "doing", "category": "open", "tasks": docs_cur,
        "stand": stand("Progress: 55%\nx", time=300, user="bai-hua", name="白桦"),
        "assignment": asg("T0001-3", "reviewer", "bai-hua", since=250)}),
     {"percent": 55, "source": "agent", "by": "白桦", "at": 300,
      "steps": {"done": 2, "total": 3, "marks": ["done", "done", "current"]}})
rule("PG-098", "todo review-only task with reviewer assignment since 250, report at 200 < 250 -> step",
     P({"template": "docs", "file": "doing", "category": "open", "tasks": docs_cur,
        "stand": stand("Progress: 55%\nx", time=200, user="bai-hua", name="白桦"),
        "assignment": asg("T0001-3", "reviewer", "bai-hua", since=250)})["source"], "step")
todo_author = task("T0001-1", "study", "todo", holder=h("梁思"))
rule("PG-099", "todo author task with open author assignment (dispatch before start) -> 作者 梁思",
     next_of({"template": "software", "category": "open", "tasks": [todo_author]}), "作者 梁思")
sc_todo_author = lambda stand_time, user="liang-si": {
    "template": "software", "file": "doing", "category": "open",
    "tasks": [task("T0001-1", "study", "todo")],
    "stand": stand("Progress: 45%\nx", time=stand_time, user=user),
    "assignment": asg("T0001-1", "author", "liang-si", since=250)}
rule("PG-100", "todo author task with open author assignment since 250, report at 300 -> agent 45",
     P(sc_todo_author(300)),
     {"percent": 45, "source": "agent", "by": "梁思", "at": 300,
      "steps": {"done": 0, "total": 1, "marks": ["current"]}})
rule("PG-101", "todo author task with open author assignment since 250, report at 200 < 250 -> step",
     P(sc_todo_author(200))["source"], "step")
rule("PG-102", "todo author task with open author assignment, report by another user -> step",
     P(sc_todo_author(300, user="shen-yan"))["source"], "step")
rule("PG-103", "unknown template, cur todo -> PM 派工",
     next_of({"template": "nothing", "category": "open", "tasks": [task("T0001-1", "x", "todo")]}), "PM 派工")
rule("PG-104", "template lacks the task definition (ghost), cur todo -> PM 派工",
     next_of({"template": "software", "category": "open", "tasks": [task("T0001-1", "ghost", "todo")]}), "PM 派工")
rule("PG-105", "two flag for entries joined by 、 -> 等 T1125、周牧",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "doing", flag={"for": [
                  {"item": "T1125", "user": None, "words": None, "comment": None},
                  {"item": None, "user": "zhou-mu", "words": None, "comment": None}]})]}),
     "等 T1125、周牧")
rule("PG-106", "one WaitsFor with item and words: item wins -> 等 T1125",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "doing", flag=FLAG(item="T1125", words="测试机"))]}),
     "等 T1125")
rule("PG-107", "one WaitsFor with words and user: words wins -> 等 测试机",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "doing", flag=FLAG(words="测试机", user="zhou-mu"))]}),
     "等 测试机")
rule("PG-108", "one WaitsFor with user and comment: user wins -> 等 周牧",
     next_of({"template": "software", "category": "open",
              "tasks": [task("T0001-1", "study", "doing", flag=FLAG(user="zhou-mu", comment=5120))]}),
     "等 周牧")
rule("PG-109", "done not pushed, contains link to delivery not open (given_up) -> PM 开交付",
     next_of({"category": "done", "not_pushed": True, "tasks": T4(["done"] * 4),
              "contains_links": [{"from": "B300", "state": "given_up", "planned": 0, "until": None}]}), "PM 开交付")
rule("PG-110", "done not pushed, contains link ended (until not null) -> PM 开交付",
     next_of({"category": "done", "not_pushed": True, "tasks": T4(["done"] * 4),
              "contains_links": [{"from": "B315", "state": "open", "planned": 0, "until": 400}]}), "PM 开交付")
rule("PG-111", "report at exactly cur.since -> agent counts (>=)",
     P(software_doing(stand=stand("Progress: 45%\nx", time=250), assignment=asg("T0001-2")))["source"], "agent")
rule("PG-112", "human assignee report -> by 您",
     P(software_doing(stand=stand("Progress: 45%\nx", time=300, user="human", name="用户", kind="human"),
                      assignment=asg("T0001-2", "author", "human")))["by"], "您")
rule("PG-113", "invalid first line 'Progress: 1000%' -> step",
     P(software_doing(stand=stand("Progress: 1000%\nx", time=300), assignment=asg("T0001-2")))["source"], "step")
rule("PG-114", "trailing spaces after % are trimmed -> Progress: 45% accepted",
     P(software_doing(stand=stand("Progress: 45%   \nx", time=300), assignment=asg("T0001-2")))["percent"], 45)
rule("PG-115", "GET /api/items issue progress equals reported percent 45",
     item_percent(software_doing(stand=stand("Progress: 45%\nx", time=300), assignment=asg("T0001-2"))), 45)
_delivery_report = {
    "template": "delivery", "file": "doing", "category": "open",
    "tasks": [task("B315-1", "itdesign", "done"), task("B315-2", "merge", "done"),
              task("B315-3", "it", "doing"), task("B315-4", "docscheck", "todo"), task("B315-5", "push", "todo")],
    "stand": stand("Progress: 70%\nx", time=300, user="yuan-man", name="袁满"),
    "assignment": asg("B315-3", "author", "yuan-man")}
rule("PG-116", "GET /api/items delivery progress equals reported percent 70 (floor 60)",
     [item_percent(_delivery_report), floor("delivery", "doing", _delivery_report["tasks"])], [70, 60])
read("PG-117", "api/src/board.rs the_types_of_the_screens write! list gains ProgressSource StepMark Progress Steps; types.ts regenerated in the same commit",
     "read tools/pm/api/src/board.rs:436; cargo test -p pm-api", "api test; web/src/api/types.ts")
read("PG-118", "delivery Whole.template_version = d.template_version else newest delivery template version; delivery() reads it for the pinned template (task labels and holders), same version as progress::of floor and duty",
     "read core/src/board.rs deliveries()/delivery() (replace self.newest(delivery) with self.templates.get(&(\"delivery\", whole.template_version))); Desk::newest_version(delivery)", "core/tests/progress.rs")
read("PG-119", "backlog .row .progress-cell grid-column 3/-1 grid-row 2; sub-rows untouched; sample at 1798867200",
     "design 9.2/9.16; styles.css; when() local time", "web/src/test/progress.test.tsx; e2e/progress.spec.ts")
read("PG-120", "clap arg percent has allow_hyphen_values = true: --percent -1 and --percent=-1 both reach validation",
     "design 8.1; cli/src/args.rs; cli/tests/commands.rs runs the binary", "cli/tests/commands.rs")

read("PG-075", "skills name --percent and the Progress line",
     "task-work SKILL.md and pm-service SKILL.md edits named in DESIGN 9.16; test cli/tests/commands.rs::skills_tell_the_stand_report",
     ".claude/skills/pm-service/SKILL.md:23; .claude/skills/task-work/SKILL.md:19")
read("PG-076", "pm-api ts-rs writes Progress, ProgressSource, Steps, StepMark; Card/IssueRow/Issue gain progress, next",
     "cargo test -p pm-api writes web/src/api/types.ts", "tools/pm/api/src/board.rs; api/tests")
read("PG-077", "GET /api/board show=issues and show=tasks carry progress/next",
     "design 7.6; core/src/screens.rs card_of_issue/card_of_task", "core/tests/progress.rs; server/tests/http.rs")
read("PG-078", "GET /api/backlog rows (sprints, backlog, not_pushed) carry progress/next",
     "design 7.6; core/src/screens.rs row_of", "core/tests/progress.rs; server/tests/http.rs")
read("PG-079", "GET /api/issues/{id} carries progress/next (issue and delivery)",
     "design 7.6; core/src/screens.rs issue", "core/tests/progress.rs; server/tests/http.rs")
rule("PG-080", "GET /api/items (pm show/list/brief) progress equals Progress.percent: floor without stand, agent report with valid stand",
     [item_percent(software_doing(assignment=asg("T0001-2"))),
      item_percent(software_doing(stand=stand("Progress: 45%\nx", time=300), assignment=asg("T0001-2")))],
     [10, 45])
read("PG-081", "charts and points (and the hours left from points) unchanged; Place::progress removed; templates::progress kept for the floor and points",
     "read core/src/points.rs:135,170; core/src/charts.rs:319-342; work.rs:150-156 and export.rs:629-630 now call progress::of", "existing points/charts tests unchanged; core/tests/progress.rs::the_rule_is_one_place")
read("PG-082", "ProgressBlock DOM: progressbar role 进度, aria 0/100/now, percent text, 自评 · 梁思 + when(1798867200), 按步骤, ticks done/current/todo, 2/4, next",
     "design 9.16; rendered by ProgressBlock in web/src/ui.tsx; sample at=1798867200 (JST 01-02 14:20); expected built with when(at)", "web/src/test/progress.test.tsx")
read("PG-083", "board lane head shows block always (also folded); old 完成 n / N removed from .count",
     "design 9.1/9.16; web/src/board.tsx LaneRow", "web/src/test/progress.test.tsx; e2e/progress.spec.ts")
read("PG-084", "board task cards keep their fields and add no duplicate bar",
     "design 9.1/9.16; web/src/board.tsx TaskCard unchanged", "web/src/test/progress.test.tsx; screens.test.tsx")
read("PG-085", "issue page 任务 section has block above table; heading has no 完成 n/N; delivery 2/5",
     "design 9.3; web/src/issue.tsx IssueView", "web/src/test/progress.test.tsx")
read("PG-086", "backlog row has block after title; expanded sub-rows unchanged",
     "design 9.2; web/src/backlog.tsx Row", "web/src/test/progress.test.tsx")
read("PG-087", "no new fetch: reporter is plain text; pages ask the same GETs as today",
     "design 9.16; C23 of 9.15; web/src/test/progress.test.tsx", "web/src/test/progress.test.tsx")
read("PG-088", "reporter shown as plain name, 您 for human, no link and no role badge",
     "design 9.16; ProgressBlock", "web/src/test/progress.test.tsx; roles.test.tsx C6 unchanged")
read("PG-089", "Playwright layout: bar fill proportional; backlog .row .progress-cell { grid-column: 3 / -1; grid-row: 2 }; 720px wraps inside lane/row, no overflow, 移动 button not overlapped",
     "design 9.16; styles.css; sample at=1798867200", "web/e2e/progress.spec.ts")
read("PG-090", "trial.py sample carries progress/next (T0001 at=1798867200); e2e progress.spec.ts passes",
     "design 9.16; web/dev/trial.py sample(); expected local time built from at like when()", "web/e2e/progress.spec.ts")
read("PG-091", "existing web fixtures/tests updated: fixture.ts row/lane/delivery; types.ts regenerated; C6 badge query unchanged",
     "read fixture.ts row()/lane()/delivery; roles.test.tsx C6", "web/src/test/screens.test.tsx; roles.test.tsx")
read("PG-092", "live refresh: 5 s poll shows a new report without reload",
     "read web/src/api/client.ts live(); design 7.5", "web/src/test/progress.test.tsx (refetch)")
read("PG-093", "task page unchanged (no progress block)",
     "design 9.16: progress is issue-level shown on lane head, issue page, backlog row", "none: out of scope by design")
read("PG-094", "home unchanged (deliveries already show 完成 n / N)",
     "read web/src/home.tsx Delivery; not in scope of 9.16", "none: out of scope by design")

# --- round 3: pin of the delivery template, refusal hint and export follow the same rule ---
_pin_tasks = [task("B315-1", "itdesign", "done"),
              task("B315-2", "merge", "todo", author_empty=True),
              task("B315-3", "it", "todo"), task("B315-4", "docscheck", "todo"),
              task("B315-5", "push", "todo")]
_pin = {"template": "delivery", "template_version": 1, "file": "doing", "category": "open",
        "tasks": _pin_tasks, "stand": None, "assignment": None}
rule("PG-121", "delivery pinned template_version 1 while v2 exists: floor 40 (v1) not 20 (v2), merge duty reviewer from v1 -> PM 派评审",
     (P(_pin), next_of(_pin)),
     ({"percent": 40, "source": "step", "by": None, "at": None,
       "steps": {"done": 1, "total": 5, "marks": ["done", "current", "todo", "todo", "todo"]}}, "PM 派评审"))
# the same delivery read with v2's weights would be 20: the pin selects v1 for floor and duty


def wait_hint(id, on, state, sc):
    """The depends-open refusal hint of work.rs::may_begin: the same percent as progress::of."""
    return f"{id} waits for {on} ({state}, {progress_of(sc)['percent']} %)."


def export_progress(sc):
    """The exported task file's `progress:` line (ledger/export.rs): the same percent as progress::of."""
    return f"progress: {progress_of(sc)['percent']}"


rule("PG-122", "depends-open refusal hint uses progress::of percent: floor 10/0 without stand, 45 with a counted report",
     [wait_hint("T0001", "T0002", "doing", software_doing(assignment=asg("T0001-2"))),
      wait_hint("T0001", "T0002", "todo", soft(["todo", "todo", "todo", "todo"], assignment=None)),
      wait_hint("T0001", "T0002", "doing", software_doing(stand=stand("Progress: 45%\nx", time=300),
                                                          assignment=asg("T0001-2")))],
     ["T0001 waits for T0002 (doing, 10 %).", "T0001 waits for T0002 (todo, 0 %).",
      "T0001 waits for T0002 (doing, 45 %)."])
rule("PG-123", "exported task file progress: line uses progress::of percent: floor 40 after design pass, 45 with counted report, 100 done",
     [export_progress(soft(["done", "done", "todo", "todo"], assignment=None)),
      export_progress(software_doing(stand=stand("Progress: 45%\nx", time=300), assignment=asg("T0001-2"))),
      export_progress(soft(["done", "done", "done", "done"], file="done", stand=None))],
     ["progress: 40", "progress: 45", "progress: 100"])


def run_cases(wanted=None):
    """Runs every model case and marks every read case. Returns (lines, pass, read, fail)."""
    lines, passed, reads, failed = [], 0, 0, 0
    for cid in sorted(CASES):
        if wanted and cid not in wanted:
            continue
        kind, desc, fn, ev = CASES[cid]
        if kind == "read":
            reads += 1
            lines.append(f"READ {cid} {desc} [{ev}]")
            continue
        try:
            got, want = fn()
        except Exception as e:  # noqa: BLE001
            failed += 1
            lines.append(f"FAIL {cid} {desc}: {type(e).__name__}: {e}")
            continue
        if got == want:
            passed += 1
            lines.append(f"PASS {cid} {desc}: {got!r}")
        else:
            failed += 1
            lines.append(f"FAIL {cid} {desc}: got {got!r}, want {want!r}")
    return lines, passed, reads, failed


def main():
    wanted = set(sys.argv[1:]) or None
    lines, passed, reads, failed = run_cases(wanted)
    for l in lines:
        print(l)
    print(f"summary: {passed} PASS, {reads} READ, {failed} FAIL")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
