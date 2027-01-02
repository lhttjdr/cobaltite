#!/usr/bin/env python3
"""trial.py [--port 8772] [--from http://127.0.0.1:8771]: the screens as they are after the switch, to try what can be written on them.

Everything is in memory and gone with the program; no file of the ledger and no service is changed. Without --from it has three issues of its
own (the tests use them), with it a copy of what a server shows. The rules are those of workflow.toml as far as a screen meets them; the real
ones are in the core of the service. Tests of the screens never write to the real service: that would be an act of the user (DESIGN.md 2.4)."""
import argparse, copy, json, os, re, threading, time, urllib.error, urllib.parse, urllib.request
from urllib.parse import unquote
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE = os.path.dirname(os.path.abspath(__file__))
ap = argparse.ArgumentParser()
ap.add_argument("--port", type=int, default=8772)
ap.add_argument("--from", dest="source")
A = ap.parse_args()
LOCK, SEEN = threading.RLock(), {}
now = lambda: int(time.time())


class Refused(Exception):
    def __init__(self, status, code, message, current=None):
        super().__init__(message)
        self.status, self.code, self.current = status, code, current


def fetch(path): return json.load(urllib.request.urlopen(A.source + path, timeout=60))


STATES = [("todo", "待办", "todo", 1), ("doing", "进行中", "doing", 2), ("review", "评审中", "review", 3), ("done", "完成", "done", 4), ("dropped", "不做", "out", None)]
T = lambda id, label, frm, to, roles, needs: dict(id=id, label=label, **{"from": [frm]}, to=to, roles=roles, needs=needs, counts=id == "return")


def sample():
    kinds = [("study", "调查"), ("design", "设计"), ("code", "实装"), ("unit", "测试")]

    def issue(id, title, states, state="doing"):
        tasks = [dict(id=f"{id}-{n + 1}", kind=dict(id=k, label=l), state=s, category=s, since=None, returned=0, flag=None, holder=None, why_no_holder=None, handed_over_by=None, source="none", estimate_h=1)
                 for n, ((k, l), s) in enumerate(zip(kinds, states))]
        return dict(id=id, type="software", epic=dict(id="mf", label="Micro Focus"), title=title, state=state, category=state, file_state="", not_pushed=False, priority="high", points=60, estimate_h=4, flag=None, delivery=None,
                    came_from=None, notices=[], surface_notices=[], relevant_notices=[], tasks=tasks)

    flow = [T("start", "开始", "todo", "doing", ["runtime-engineer", "java-engineer", "pm"], ["own", "before_done", "free"]), T("put_back", "退回待办", "doing", "todo", ["human", "pm"], ["reason"]),
            T("submit", "提交评审", "doing", "review", ["runtime-engineer"], ["own", "summary"]), T("pass", "通过", "review", "done", ["human"], ["other_user", "free"]),
            T("return", "退回修改", "review", "doing", ["human"], ["other_user", "reason"]), T("reopen", "重新打开", "done", "doing", ["human", "pm"], ["reason"])]
    head = dict(change=1, mode="service", read_at=now(), workflow=1, workflow_fault=None, notices=[])
    workflow = dict(head=head, states=[dict(id=a, label=b, category=c, column=d) for a, b, c, d in STATES], columns=[dict(column=d, label=b, states=[a]) for a, b, c, d in STATES if d],
                    types=[dict(id="software", label="软件开发")], kinds=[dict(id=a, label=b) for a, b in kinds], flags=[dict(id="blocked", label="受阻")], text="",
                    roles=[dict(id="human", label="用户"), dict(id="pm", label="项目经理"), dict(id="runtime-engineer", label="运行时工程师"), dict(id="java-engineer", label="Java 工程师")],
                    workflows=[dict(name="default", label="默认", kinds=[], start="todo", states=[s[0] for s in STATES], transitions=flow)])
    issues = [issue("T0001", "文件名末尾的空格", ["done", "review", "todo", "todo"]), issue("T0002", "索引文件丢更新", ["done", "done", "doing", "todo"]), issue("T0003", "还没有开始", ["todo"] * 4, "todo")]
    issues[0]["surface_notices"] = [
        dict(number=1, task="T0001-2", issue="T0001", state="pending", round=1, user=dict(id="zhang-heng", name="张衡"), commits=["1a2b3c4d5e"], surface="ir.reports",
             files=["crates/cobaltite-ir/src/reports.rs"], codes=["UCA040"], fronts=["run", "java"], dialects=["MF", "IBM"], consumers=["ir", "run", "java", "check"],
             text="- surface: ir.reports | fronts: run, java | dialects: MF, IBM | codes: UCA040", submitted=1798750000, accepted=None),
        dict(number=2, task="T0001-2", issue="T0001", state="superseded", round=1, user=dict(id="lin-shu", name="林书"), commits=[], surface="",
             files=["tools/pm/core/src/a.rs"], codes=[], fronts=[], dialects=[], consumers=[], text="- files: tools/pm/core/src/a.rs | fronts: none | dialects: none", submitted=1798740000, accepted=None),
    ]
    issues[0]["relevant_notices"] = [
        dict(number=3, task="T1447-2", issue="T1447", state="accepted", round=1, user=dict(id="zhang-heng", name="张衡"), commits=["9e041c978a"], surface="grammar.cobol",
             files=["crates/cobaltite-grammars/kg/Cobol.kg"], codes=[], fronts=["check", "graph"], dialects=["MF", "IBM"], consumers=["parser", "semantics"],
             text="- surface: grammar.cobol | fronts: check, graph | dialects: MF, IBM", submitted=1798750000, accepted=1798750100),
    ]
    t = time.localtime()
    day = lambda n: int(time.mktime((t.tm_year, t.tm_mon, t.tm_mday + n, 9, 0, 0, 0, 0, -1)))
    sprints = [dict(id=time.strftime("%Y-%m-%d", time.localtime(day(n))), state=["running", "next"][n], exists=not n, **{"from": day(n), "to": day(n + 1)}, goal=["推送交付 1", None][n], issues=[], hours=0, done=0) for n in range(2)]
    return workflow, issues, sprints


if A.source:
    FLOW, b = fetch("/api/workflow"), fetch("/api/backlog")
    issues, SPRINTS = b["backlog"]["issues"] + b["backlog"]["not_pushed"], b["sprints"]
    while b["backlog"]["after"]:
        b = fetch("/api/backlog?after=" + b["backlog"]["after"])
        issues += b["backlog"]["issues"]
else:
    FLOW, issues, SPRINTS = sample()
ISSUES = {i["id"]: i for i in [i for s in SPRINTS for i in s["issues"]] + issues}
WHERE = {i["id"]: s["id"] for s in SPRINTS for i in s["issues"]} if A.source else {"T0001": SPRINTS[0]["id"], "T0002": SPRINTS[0]["id"]}
USERS = [dict(id="runtime-a", name="运行时工程师甲", role="runtime-engineer", kind="agent", state="free", free=True), dict(id="runtime-b", name="运行时工程师乙", role="runtime-engineer", kind="agent", state="working", task="T0002-1", free=False),
         dict(id="java-a", name="Java 工程师甲", role="java-engineer", kind="agent", state="free", free=True), dict(id="human", name="用户", role=None, kind="human", state="free", free=False)]
for x in [*ISSUES.values(), *SPRINTS, *(t for i in ISSUES.values() for t in i["tasks"])]: x["version"] = 1
FULL, COMMENTS, EVENTS, CHANGE = {}, [], {}, [1]
CATEGORY = {s["id"]: s["category"] for s in FLOW["states"]}
# What the type of the issue asks to be confirmed at a transition; here of the sample alone, a copy brings its own.
CONFIRM = {} if A.source else {("code", "submit"): [dict(id="full-test-green", label="整批测试都绿"), dict(id="output-read", label="输出读过")]}
label = lambda s: next((x["label"] for x in FLOW["states"] if x["id"] == s), s)
over = lambda t: t["category"] in ("done", "out")


def head(): return dict(FLOW["head"], mode="service", change=CHANGE[0], read_at=now(), notices=[], not_pushed=sum(i["not_pushed"] for i in ISSUES.values()))


def transitions(t, i):
    w = next((w for w in FLOW["workflows"] if t["kind"]["id"] in w["kinds"]), None) or next(w for w in FLOW["workflows"] if not w["kinds"])
    before = i["tasks"][:i["tasks"].index(t)]

    def stops(y):
        if "free" in y["needs"] and (t["flag"] or i["flag"]): return "free"
        if "before_done" in y["needs"] and not all(map(over, before)): return "before_done"
        return "later" if "later" in y["needs"] else None

    return [dict(id=y["id"], label=y["label"], to=y["to"], roles=y["roles"], needs=y["needs"], counts=y.get("counts", False), confirm=CONFIRM.get((t["kind"]["id"], y["id"]), []), hint=None, refused=stops(y)) for y in w["transitions"] if t["state"] in y["from"]]


def roll(i):
    c = [t["category"] for t in i["tasks"] if t["category"] != "out"]
    s = "done" if c and all(x == "done" for x in c) else "todo" if all(x == "todo" for x in c) else "doing"
    i.update(state=s, category=s, not_pushed=s == "done")


def text(b, k, what):
    v = (b.get(k) or "").strip()
    if not v: raise Refused(422, "reason_missing", f"{what}不能为空。")
    return v


def as_read(id, x, b, field, what):
    """Refuses a change of what was changed after it was read (7.4)."""
    if b.get("version") is not None and b["version"] != x["version"]:
        raise Refused(409, "version_conflict", f"{id} 的{what}刚才被改过（现在第 {x['version']} 版，您看到的是第 {b['version']} 版）。请看过现在的内容再改。", {"version": x["version"], **({field: x[field]} if field else {})})
    x["version"] += 1


def flag(id, act, b):
    i = find(id)
    x = next((t for t in i["tasks"] if t["id"] == id), None) if "-" in id else i
    if not x: raise Refused(404, "not_found", f"没有任务 {id}。")
    f = None
    if act == "flag":
        why, on = text(b, "why", "原因"), (b.get("for") or "").strip()
        item = on if on.split("-")[0] in ISSUES else None
        f = dict(since=now(), reason=why, of_issue=x is i, **{"for": [dict(item=item, comment=None, user=None, words=None if item else on)] if on else []})
    x["flag"], x["version"] = f, x["version"] + 1
    if x is i:
        for t in i["tasks"]:
            if not over(t) and (not t["flag"] or t["flag"]["of_issue"]): t["flag"] = f
    elif not f and i["flag"]: x["flag"] = i["flag"]
    return dict(id=id)


def find(id):
    if id.split("-")[0] not in ISSUES: raise Refused(404, "not_found", f"没有 {id}。")
    return ISSUES[id.split("-")[0]]


def move(id, b):
    i = find(id)
    t = next((t for t in i["tasks"] if t["id"] == id), None)
    if not t: raise Refused(404, "not_found", f"没有任务 {id}。")
    y = next((y for y in transitions(t, i) if y["id"] == b.get("transition")), None)
    if not y: raise Refused(409, "bad_transition", f"{id} 现在是“{label(t['state'])}”，不能做“{b.get('transition')}”。")
    if y["refused"]: raise Refused(409, "depends_open", f"{id} 现在不能“{y['label']}”。")
    if b.get("version") is not None and b["version"] != t["version"]: as_read(id, t, b, "state", "状态")
    if "reason" in y["needs"]: text(b, "why", "原因")
    if "summary" in y["needs"]: text(b, "what", "要点")
    open_ = [c["label"] for c in y["confirm"] if c["id"] not in (b.get("confirm") or [])]
    if open_: raise Refused(422, "confirm_missing", f"还没有确认：{'、'.join(open_)}。")
    if "own" in y["needs"] and t["category"] == "todo":
        u = next((u for u in USERS if u["id"] == b.get("user")), None)
        if not u: raise Refused(422, "no_user", "要选一个成员。")
        if not u["free"]: raise Refused(409, "user_busy", f"{u['name']} 正在做别的任务。")
        t["holder"], u["free"] = dict(user=u["name"], role=u["role"], role_label="", agent=None, alive=False, seen=None), False
    elif CATEGORY[y["to"]] in ("todo", "done", "out"):
        for u in USERS:
            if t["holder"] and u["name"] == t["holder"]["user"]: u["free"] = True
        t["holder"] = None
    as_read(id, t, b, "state", "状态")
    t.update(state=y["to"], category=CATEGORY[y["to"]], since=now(), returned=t["returned"] + y["counts"])
    EVENTS.setdefault(id, []).append(dict(at=now(), verb=y["id"], by="您", role=None, round=None, text=b.get("why") or b.get("what") or "", cause=None, fault=None))
    if CATEGORY[y["to"]] == "done":
        for n in i.get("surface_notices", []):
            if n["task"] == id and n["state"] == "pending":
                n["state"], n["accepted"] = "accepted", now()
    roll(i)
    return dict(id=id, state=t["state"])


def of_sprint(id, act, b):
    s = next((s for s in SPRINTS if s["id"] == id), None)
    if not s: raise Refused(404, "not_found", f"没有 Sprint {id}。")
    running = next((x for x in SPRINTS if x["state"] == "running" and x["exists"]), None)
    if not act:
        as_read(id, s, b, "goal", "目标")
        s.update(goal=text(b, "goal", "目标"), exists=True)
    elif act in ("choose", "remove"):
        i = find(b.get("issue") or "")
        if running and running["goal"] and running["id"] in (id, WHERE.get(i["id"])): text(b, "why", "原因")
        as_read(i["id"], i, b, None, "Sprint")
        if act == "choose": WHERE[i["id"]] = id; s["exists"] = True
        else: WHERE.pop(i["id"], None)
    elif act == "start":
        if running: raise Refused(409, "bad_transition", f"Sprint {running['id']} 还在进行，先结束它。")
        if id not in WHERE.values(): raise Refused(409, "sprint_scope", "还没有事项。")
        as_read(id, s, b, "goal", "目标")
        s.update(state="running", exists=True)
    else:
        if s is not running: raise Refused(409, "bad_transition", f"Sprint {id} 没有在进行。")
        as_read(id, s, b, "goal", "目标")
        s["state"] = "closed"
        for k in [k for k, v in WHERE.items() if v == id]: WHERE.pop(k); ISSUES[k]["came_from"] = id
    return dict(id=id)


EPICS = [dict(id="mf", label="Micro Focus"), dict(id="java", label="Java")]
CHANGES = {}


def role_row(r):
    return dict(r, at_work=[], agent=dict(type=r["id"], builtin=False, path=f".claude/agents/{r['id']}.md", description="试用：编的角色", tools=None, model=None, skills=[]))


def people():
    """The members of the sample, with what the tasks say of them."""
    l = []
    for u in USERS:
        if not u["role"]: continue
        t = next((t for i in ISSUES.values() for t in i["tasks"] if t["holder"] and t["holder"]["user"] == u["name"]), None)
        u.setdefault("version", 1); active = u.setdefault("active", 1)
        l.append(dict(id=u["id"], name=u["name"], role=next((r for r in FLOW["roles"] if r["id"] == u["role"]), dict(id=u["role"], label=u["role"])), good_at=[e for e in EPICS if e["id"] in u.get("good_at", [])], active=bool(active), version=u["version"],
                      state="retired" if not active else "working" if t else "free", task=t and t["id"], kind=t and t["kind"], since=t["since"] if t else None, sign=None, in_file=u["version"] == 1))
    return l


def of_person(id, act, b):
    text(b, "why", "原因")
    if not id:
        if any(u["id"] == b["id"] for u in USERS): raise Refused(409, "exists", f"编号 {b['id']} 已经有人用了。")
        u = dict(id=b["id"], kind="agent", state="free", free=True, active=1, version=1); USERS.append(u)
    else:
        u = next((u for u in USERS if u["id"] == id and u["role"]), None)
        if not u: raise Refused(404, "not_found", f"没有成员 {id}。")
        as_read(id, u, b, None, "成员")
    if act: u["active"] = int(act == "activate")
    else: u.update(name=b["name"], role=b["role"], good_at=b["good_at"])
    u["version"] = max(2, u["version"])
    CHANGES.setdefault(u["id"], []).insert(0, dict(at=now(), by="human", text={None: "改了条目" if id else "加入名单", "retire": "离开", "activate": "回来"}[act], why=b["why"], commit=None))
    return dict(id=u["id"], version=u["version"])


def change(method, path, b):
    if path.startswith("/api/chat/"): return chat_change(path, b)
    if m := re.fullmatch(r"/api/people(?:/([a-z0-9-]+))?(?:/(retire|activate))?", path): return of_person(m[1], m[2], b)
    if m := re.fullmatch(r"/api/tasks/([TB]\d+-\d+)/move", path): return move(m[1], b)
    if m := re.fullmatch(r"/api/items/([TB]\d+(?:-\d+)?)/(flag|unflag)", path): return flag(m[1], m[2], b)
    if m := re.fullmatch(r"/api/items/([TB]\d+(?:-\d+)?)/comments", path):
        find(m[1])
        COMMENTS.append(dict(number=len(COMMENTS) + 1, at=now(), by=None, of_user=True, item=m[1], text=text(b, "text", "评论")))
        return dict(id=m[1], number=len(COMMENTS))
    if m := re.fullmatch(r"/api/sprints/([\d-]+)(?:/(choose|remove|start|end))?", path): return of_sprint(m[1], m[2], b)
    raise Refused(404, "not_found", f"没有 {method} {path}。")


def read(path):
    if path.startswith("/api/chat/"): return chat_read(path)
    if path == "/api/workflow": return dict(FLOW, head=head())
    if path == "/api/users": return dict(users=[dict(u, role_label=next((r["label"] for r in FLOW["roles"] if r["id"] == u["role"]), None)) for u in USERS])
    if path == "/api/people": return dict(head=head(), people=people(), roles=[role_row(r) for r in FLOW["roles"] if r["id"] != "human"], epics=EPICS)
    if m := re.fullmatch(r"/api/people/([a-z0-9-]+)", path):
        one = next((p for p in people() if p["id"] == m[1]), None)
        if not one: raise Refused(404, "not_found", f"没有成员 {m[1]}。")
        return dict(head=head(), member=one, tasks=[], record=None, changes=CHANGES.get(m[1], []), runs=[])
    if path == "/api/board":
        s = next((s for s in SPRINTS if s["state"] == "running" and s["exists"] and s["id"] in WHERE.values()), None)
        l = [i for i in ISSUES.values() if (WHERE.get(i["id"]) == s["id"] if s else i["state"] != "todo")]
        cards = [dict(i, issue=i["id"], kind=None, column=1, since=None, returned=sum(t["returned"] for t in i["tasks"]), holder=None, why_no_holder=None, source="none") for i in l]
        return dict(head=head(), columns=[dict(c, count=0, more=0, waiting_behind=0) for c in FLOW["columns"]], cards=cards,
                    scope=dict(version=s and s["version"], sprint=s and s["id"], why=None, goal=s and s["goal"], **{"from": s and s["from"], "to": s and s["to"]}, waiting=0 if s else len(ISSUES) - len(l)))
    if path == "/api/backlog":
        of = lambda s: [i for i in ISSUES.values() if WHERE.get(i["id"]) == s]
        return dict(head=head(), sprints=[dict(s, issues=of(s["id"])) for s in SPRINTS if s["state"] != "closed"], backlog=dict(count=sum(not i["not_pushed"] for i in of(None)), after=None, issues=[i for i in of(None) if not i["not_pushed"]], not_pushed=[i for i in of(None) if i["not_pushed"]]))
    if m := re.fullmatch(r"/api/issues/([TB]\d+)", path):
        i = find(m[1])
        if m[1] not in FULL:
            FULL[m[1]] = fetch(path) if A.source else dict(i, labels=[], due=None, pushed=None, long_title=None, worked_h=None, sprint=None, branch=None, worktree=None, links=[], references=[], claims=[], sections=[],
                                                          comments=[], log=[], without_record=False)
        f = FULL[m[1]]
        old = {t["id"]: t for t in f["tasks"]}
        tasks = [dict(t, worked_h=old[t["id"]].get("worked_h"), left_out=None, events=old[t["id"]].get("events", []) + EVENTS.get(t["id"], []), transitions=transitions(t, i)) for t in i["tasks"]]
        return dict(f, flag=i["flag"], version=i["version"], state=i["state"], category=i["category"], not_pushed=i["not_pushed"], head=head(), sprint=WHERE.get(i["id"]), tasks=tasks, comments=f["comments"] + [c for c in COMMENTS if c["item"].split("-")[0] == i["id"]])
    raise Refused(404, "not_found", f"没有 {path.rsplit('/', 1)[-1]}。")


# The chat sample of the trial (DESIGN.md 16.12): in memory, never the real service.
CHAT = dict(messages=[], next=10, read=set(), thread_only={"issue:T0002": True}, cursors={})
def chat_head(): return head()
def chat_channel_of(id):
    parts = id.split(":")
    kind = parts[0]
    title = {"sprint": "Sprint " + (id.split(":", 1)[1][5:] if ":" in id else ""), "issue": id.split(":", 1)[-1] + " Threads" if len(parts) > 1 else id,
             "task": id.split(":", 1)[-1] + " 设计：Threads", "delivery": id.split(":", 1)[-1] + " 交付：Delivery", "direct": "运行时工程师甲 运行时工程师"}[kind] if kind in ("sprint", "issue", "task", "delivery", "direct") else id
    return dict(id=id, kind=kind, title=title, subtitle=None, item=(parts[1] if kind in ("issue", "task", "delivery", "sprint") and len(parts) > 1 else None),
                **{"with": [dict(id="human", label="用户"), dict(id="runtime-a", label="运行时工程师甲")] if kind == "direct" else []},
                state="doing" if kind in ("issue", "task") else ("running" if kind == "sprint" else None), state_label="进行中" if kind in ("issue", "task") else None,
                closed=False, thread_only=id in CHAT["thread_only"], muted=False, unread=0, mentions_unread=0, last=None)
def chat_author(kind, id, name, role=None):
    return dict(kind=kind, id=id, name=name, role=role)
def chat_msg(key, channel, at, author, text, kind="message", source="chat", more=None):
    m = dict(key=key, number=int(key[1:]) if key.startswith("m") else None, entry=int(key[1:]) if key.startswith("e") else None, channel=channel, root=None, at=at,
             author=author, kind=kind, text=text, source=source, file=None, to_label=None, edited=None, withdrawn=None, truncated=False, hidden=0,
             replies=dict(count=0, last_at=None, last_author=None, unread=0, following=False), ask=None, answers=None, option=None, told=False, version=1)
    if more: m.update(more)
    return m
def chat_reset():
    if CHAT["messages"]: return
    t = now() - 600
    CHAT["messages"] = [
        chat_msg("e1", "issue:T0001", t, chat_author("member", "runtime-a", "运行时工程师甲", dict(id="runtime-engineer", label="运行时工程师")), "read the pages", "comment", "entry", dict(replies=dict(count=0, last_at=None, last_author=None, unread=0, following=False))),
        chat_msg("m1", "issue:T0001", t + 30, chat_author("human", "human", "您"), "先做 RM 的部分"),
        chat_msg("m2", "issue:T0001", t + 90, chat_author("member", "runtime-a", "运行时工程师甲", dict(id="runtime-engineer", label="运行时工程师")), "可以加两个钩子吗？", more=dict(ask=dict(options=["批准", "不批准"], recommend="批准", passed_on=True, state="open", answer=None, chosen=None, chosen_text=None))),
        chat_msg("m3", "issue:T0001", t + 120, chat_author("member", "runtime-a", "运行时工程师甲", dict(id="runtime-engineer", label="运行时工程师")), "好的，今晚提交", more=dict(root="m1", replies=dict(count=0, last_at=None, last_author=None, unread=0, following=False))),
        chat_msg("m4", "direct:human:runtime-a", t + 200, chat_author("human", "human", "您"), "私信你好"),
        chat_msg("m5", "direct:human:runtime-a", t + 220, chat_author("member", "runtime-a", "运行时工程师甲", dict(id="runtime-engineer", label="运行时工程师")), "收到"),
    ]
    for m in CHAT["messages"]:
        if m["key"] == "m1":
            m["replies"] = dict(count=1, last_at=t + 120, last_author=chat_author("member", "runtime-a", "运行时工程师甲", dict(id="runtime-engineer", label="运行时工程师")), unread=0, following=False)
chat_reset()
def chat_channels_answer():
    issue = chat_channel_of("issue:T0001")
    issue["unread"] = 0; issue["last"] = dict(key="m2", at=now() - 500, author=chat_author("human", "human", "您"), text="先做 RM 的部分")
    task = chat_channel_of("task:T0001-1")
    direct = chat_channel_of("direct:human:runtime-a")
    direct["last"] = dict(key="m5", at=now() - 300, author=chat_author("human", "human", "您"), text="私信你好")
    total = len(CHAT["messages"]) - len(CHAT["read"])
    return dict(head=chat_head(), me=dict(id="human", label="您"), unread_total=max(0, total), more=False, direct=[direct], sprint=[chat_channel_of("sprint:" + time.strftime("%Y-%m-%d"))], delivery=[],
                issues=[dict(channel=issue, tasks=[task])])
def chat_unread_answer():
    a = chat_channels_answer()
    return dict(head=chat_head(), total=max(0, a["unread_total"]), mentions=0, channels=[dict(id="issue:T0001", unread=a["unread_total"], mentions_unread=0)] if a["unread_total"] else [])
def chat_channel_answer(id):
    chans = chat_channels_answer()
    ch = next((x for x in [*chans["direct"], *chans["sprint"], *chans["delivery"], *(c for it in chans["issues"] for c in [it["channel"], *it["tasks"]])] if x["id"] == id), None) or chat_channel_of(id)
    ch["unread"] = 0
    return dict(head=chat_head(), channel=ch)
def chat_messages_answer(id, after_chat=None, after_entry=None):
    msgs = [m for m in CHAT["messages"] if m["channel"] == id and m["root"] is None and m["answers"] is None]
    if after_chat is not None: msgs = [m for m in msgs if m["number"] and m["number"] > after_chat]
    if after_entry is not None: msgs = [m for m in msgs if m["entry"] and m["entry"] > after_entry]
    cursor = dict(chat=max([m["number"] or 0 for m in CHAT["messages"] if m["channel"] == id] + [0]), entry=1 if id == "issue:T0001" else 0)
    return dict(head=chat_head(), channel=chat_channel_answer(id)["channel"], messages=msgs, cursor=cursor, more=False)
def chat_thread_answer(key):
    root = next((m for m in CHAT["messages"] if m["key"] == key), None)
    if not root: raise Refused(404, "not_found", f"There is no message {key}.")
    replies = [m for m in CHAT["messages"] if m.get("root") == key]
    return dict(head=chat_head(), channel=chat_channel_answer(root["channel"])["channel"], root=root, replies=replies, cursor=dict(chat=10, entry=0))
def chat_read(path, b=None):
    if m := re.fullmatch(r"/api/chat/channels/([^/]+)/messages", path):
        q = dict(x.split("=", 1) for x in (path_q[0] if False else []))
        return chat_messages_answer(m[1])
    if m := re.fullmatch(r"/api/chat/channels/([^/]+)", path): return chat_channel_answer(m[1])
    if m := re.fullmatch(r"/api/chat/messages/([^/]+)", path): return chat_thread_answer(m[1])
    if path == "/api/chat/unread": return chat_unread_answer()
    if path == "/api/chat/channels": return chat_channels_answer()
    if path == "/api/chat/inbox": return dict(head=chat_head(), messages=[], count=0, more=False)
    if path == "/api/chat/outbox": return dict(head=chat_head(), groups=[])
    if path == "/api/chat/unplaced": return dict(head=chat_head(), messages=[])
    raise Refused(404, "not_found", f"没有 {path}。")
def chat_change(path, b):
    if path == "/api/chat/messages":
        text = (b.get("text") or "").strip()
        if not text: raise Refused(400, "bad_request", "The message is empty.")
        if len(text) > 4000: raise Refused(413, "too_long", f"A chat message is at most 4000 characters; this one has {len(text)}.")
        ch = b.get("channel") or ("direct:human:" + (b.get("to") or "runtime-a"))
        if b.get("thread"):
            root = next((m for m in CHAT["messages"] if m["key"] == b["thread"]), None)
            if not root: raise Refused(404, "not_found", f"There is no message {b['thread']}.")
            ch = root["channel"]
        if not b.get("thread") and ch in CHAT["thread_only"]:
            raise Refused(409, "thread_only", f"#{ch} takes replies in threads only: give the thread of a message you answer.")
        num = CHAT["next"]; CHAT["next"] += 1; key = f"m{num}"
        m = chat_msg(key, ch, now(), chat_author("human", "human", "您"), text, more=dict(root=b.get("thread")))
        CHAT["messages"].append(m); CHAT["read"].discard(key)
        if b.get("thread"):
            root = next(x for x in CHAT["messages"] if x["key"] == b["thread"])
            root["replies"]["count"] += 1; root["replies"]["last_at"] = now(); root["replies"]["last_author"] = m["author"]
        return dict(number=num, key=key, channel=ch, **({"thread": b["thread"]} if b.get("thread") else {}), at=now(), change=CHANGE[0] + 1)
    if m := re.fullmatch(r"/api/chat/messages/([^/]+)/decide", path):
        root = next((x for x in CHAT["messages"] if x["key"] == m[1]), None)
        if not root or not root.get("ask"): raise Refused(400, "bad_request", f"{m[1]} is not a question.")
        ask = root["ask"]
        if ask["state"] == "answered": raise Refused(409, "bad_transition", f"{m[1]} is answered: m{CHAT['next']}.")
        opt = b.get("option"); words = (b.get("words") or "").strip()
        if opt is None and not words: raise Refused(400, "bad_request", "Choose an option or write an answer.")
        text = words or ask["options"][opt]
        num = CHAT["next"]; CHAT["next"] += 1; key = f"m{num}"
        d = chat_msg(key, root["channel"], now(), chat_author("human", "human", "您"), text, "decision", more=dict(root=root["key"], answers=root["key"], option=opt, told=True))
        CHAT["messages"].append(d); CHAT["read"].discard(key)
        ask.update(state="answered", answer=key, chosen=opt, chosen_text=text)
        root["replies"]["count"] += 1
        return dict(key=key, number=num, answers=root["key"], change=CHANGE[0] + 1)
    if m := re.fullmatch(r"/api/chat/messages/([^/]+)/edit", path):
        msg = next((x for x in CHAT["messages"] if x["key"] == m[1]), None)
        if not msg or msg["kind"] != "message" or msg["source"] != "chat": raise Refused(400, "bad_request", f"{m[1]} is not a chat message.")
        text = (b.get("text") or "").strip()
        if not text: raise Refused(400, "bad_request", "The message is empty.")
        if len(text) > 4000: raise Refused(413, "too_long", f"A chat message is at most 4000 characters; this one has {len(text)}.")
        if b.get("version") != msg["version"]: raise Refused(409, "version_conflict", f"Chat message {m[1]} was changed (version {msg['version']}, yours {b.get('version')}).")
        msg["text"] = text; msg["edited"] = now(); msg["version"] += 1
        return dict(key=m[1], version=msg["version"], change=CHANGE[0] + 1)
    if m := re.fullmatch(r"/api/chat/messages/([^/]+)/withdraw", path):
        msg = next((x for x in CHAT["messages"] if x["key"] == m[1]), None)
        if not msg or msg["kind"] != "message" or msg["source"] != "chat": raise Refused(400, "bad_request", f"{m[1]} is not a chat message.")
        if b.get("version") != msg["version"]: raise Refused(409, "version_conflict", f"Chat message {m[1]} was changed (version {msg['version']}, yours {b.get('version')}).")
        msg["withdrawn"] = now(); msg["version"] += 1
        return dict(key=m[1], version=msg["version"], change=CHANGE[0] + 1)
    if m := re.fullmatch(r"/api/chat/messages/([^/]+)/give", path):
        msg = next((x for x in CHAT["messages"] if x["key"] == m[1]), None)
        if not msg: raise Refused(404, "not_found", f"There is no message {m[1]}.")
        if b.get("to") == "user" and msg.get("ask"): msg["ask"].update(passed_on=True)
        return dict(key=m[1], to=b.get("to"), change=CHANGE[0] + 1)
    if path == "/api/chat/read":
        ch = b.get("channel")
        marked = 0
        if ch:
            for x in CHAT["messages"]:
                if x["channel"] == ch and x["key"] not in CHAT["read"]:
                    CHAT["read"].add(x["key"]); marked += 1
        return dict(unread=0, marked=marked, **({"channel": ch} if ch else {}), change=CHANGE[0] + 1)
    if m := re.fullmatch(r"/api/chat/channels/([^/]+)/settings", path):
        ch = m[1]
        if "thread_only" in b:
            if b["thread_only"] is None: CHAT["thread_only"].pop(ch, None)
            elif b["thread_only"]: CHAT["thread_only"][ch] = True
            else: CHAT["thread_only"].pop(ch, None)
        return dict(channel=ch, thread_only=ch in CHAT["thread_only"], slow_seconds=0 if b.get("slow_seconds") is None else b.get("slow_seconds"), change=CHANGE[0] + 1)

# The code screen's fixture (DESIGN.md 9.14, case C76): one main checkout and one worktree t0001.
CODE_MAIN = "4ce95ca0f60a612891d089ccd7ae799bed5e26c8"
CODE_WORK = "9a1b2c3d4e5f60718293a4b5c6d7e8f901234567"
CODE_PAYROLL_MAIN = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PAYROLL.\n       PROCEDURE DIVISION.\n       MAIN.\n       DISPLAY \"OLD\".\n       STOP RUN.\n"
CODE_PAYROLL_WORK = "       IDENTIFICATION DIVISION.\n       PROGRAM-ID. PAYROLL.\n       PROCEDURE DIVISION.\n       MAIN.\n       DISPLAY \"HELLO\".\n       STOP RUN.\n"
CODE_FILES = {
    "src/payroll.cbl": CODE_PAYROLL_WORK,
    "src/copybook.cpy": "       01 WS-A PIC X(10) VALUE \"X\".\n",
    "src/notes.md": "# Notes\n\nSome notes.\n",
    "src/masked.cbl": "       DISPLAY \"▇▇▇\".\n",
    "src/cut.cbl": "       DISPLAY \"FIRST\".\n",
}
CODE_TREE = {
    "": [dict(name="src", path="src", kind="dir"), dict(name="README.md", path="README.md", kind="file")],
    "src": [
        dict(name="cut.cbl", path="src/cut.cbl", kind="file"),
        dict(name="masked.cbl", path="src/masked.cbl", kind="file"),
        dict(name="notes.md", path="src/notes.md", kind="file"),
        dict(name="payroll.cbl", path="src/payroll.cbl", kind="file"),
    ],
}
CODE_GRAPH = {
    "path": "src/payroll.cbl", "place": "main", "program": "PAYROLL", "project": "/repo", "more": False, "notice": None,
    "nodes": [
        {"type": "node", "id": "program:PAYROLL", "labels": ["Program"], "properties": {"name": "PAYROLL"}},
        {"type": "node", "id": "paragraph:PAYROLL/MAIN", "labels": ["Paragraph"], "properties": {"name": "MAIN"}},
        {"type": "node", "id": "block:1", "labels": ["BasicBlock"], "properties": {"statements": ["statement:1", "statement:2"]}},
        {"type": "node", "id": "statement:1", "labels": ["Statement"], "properties": {"verb": "MOVE", "text": "MOVE 1 TO A", "line": 5}},
        {"type": "node", "id": "statement:2", "labels": ["Statement"], "properties": {"verb": "DISPLAY", "text": "DISPLAY \"HELLO\"", "line": 6}},
        {"type": "node", "id": "item:A", "labels": ["DataItem"], "properties": {"name": "A", "line": 5}},
        {"type": "node", "id": "definitions:1", "labels": ["Definitions"], "properties": {"item": "item:A"}},
    ],
    "edges": [
        {"type": "relationship", "label": "HAS_BLOCK", "start": {"id": "paragraph:PAYROLL/MAIN"}, "end": {"id": "block:1"}},
        {"type": "relationship", "label": "FLOWS_TO", "start": {"id": "block:1"}, "end": {"id": "block:1"}, "properties": {"case": "next"}},
        {"type": "relationship", "label": "USES", "start": {"id": "statement:1"}, "end": {"id": "item:A"}, "properties": {"access": "write"}},
        {"type": "relationship", "label": "DEFINES_INTO", "start": {"id": "statement:1"}, "end": {"id": "definitions:1"}},
        {"type": "relationship", "label": "REACHES", "start": {"id": "definitions:1"}, "end": {"id": "statement:2"}},
    ],
    "counts": {"nodes": 7, "edges": 5},
}


def code_answer(raw):
    """The reads of the code screen (DESIGN.md 7.9), in memory."""
    parsed = urllib.parse.urlparse(raw)
    path = parsed.path
    q = {k: v[-1] for k, v in urllib.parse.parse_qs(parsed.query).items()}
    if path == "/api/code/places":
        return dict(places=[
            dict(id="main", kind="main", label="main", root="/home/demo/Workspaces/koopa-rs", branch="main", commit=CODE_MAIN, issue=None),
            dict(id="t0001", kind="worktree", label="t0001", root="/home/demo/Workspaces/koopa-rs-t0001", branch="t0001", commit=CODE_WORK, issue="T0001"),
        ])
    if path == "/api/code/tree":
        place = q.get("place", "")
        if place not in ("main", "t0001"): raise Refused(404, "not_found", f"没有这个位置：{place}。")
        d = q.get("dir", "")
        if d not in CODE_TREE: raise Refused(404, "not_found", "没有这个目录。")
        return dict(place=place, dir=d, entries=CODE_TREE[d])
    if path == "/api/code/refs":
        return dict(refs=[
            dict(name="t0001", commit=CODE_WORK, short=CODE_WORK[:10], at=now(), subject="work of t0001"),
            dict(name="main", commit=CODE_MAIN, short=CODE_MAIN[:10], at=now() - 60, subject="initial"),
        ])
    if path == "/api/code/diff":
        frm, to = q.get("from", ""), q.get("to", "")
        side = lambda c: dict(id=c, short=c[:10], at=now(), subject="trial")
        files = [] if frm == to else [
            dict(path="src/payroll.cbl", was=None, change="changed", added=1, deleted=1),
            dict(path="src/cut.cbl", was=None, change="changed", added=10, deleted=2),
        ]
        answer = dict(**{"from": side(frm), "to": side(to)}, files=files, more=False)
        if "path" in q:
            answer["path"] = q["path"]
            if q["path"] == "src/cut.cbl":
                answer["diff"] = "@@ -1 +1 @@\n-       DISPLAY \"OLD\".\n+       DISPLAY \"FIRST\".\n"
                answer["more"] = True
            else:
                answer["diff"] = "@@ -4,2 +4,2 @@\n-       DISPLAY \"OLD\".\n+       DISPLAY \"HELLO\".\n"
        return answer
    if path == "/api/code/graph":
        if q.get("program") != "PAYROLL": raise Refused(400, "bad_request", "cobaltite analyze 失败：no such program")
        return dict(CODE_GRAPH, path=q.get("path", ""), place=q.get("tree", ""), program=q.get("program", ""))
    if path == "/api/file":
        p = q.get("path", "")
        rev = q.get("rev")
        tree = q.get("tree")
        if p not in CODE_FILES: raise Refused(404, "not_found", "没有这个文件。")
        if p == "src/cut.cbl":
            return dict(path=p, where="branch" if rev else ("worktree" if tree == "t0001" else "working"), rev=rev[:10] if rev else None, commit=rev,
                        size=100, lines=2500, **{"from": 1}, to=2000, text=CODE_FILES[p], more=True, binary=False, masked=False, page=None,
                        change=None, note=None)
        text = CODE_FILES[p]
        if p == "src/payroll.cbl" and rev:
            text = CODE_PAYROLL_MAIN if rev == CODE_MAIN else CODE_PAYROLL_WORK
        lines = text.count("\n")
        return dict(path=p, where="branch" if rev else ("worktree" if tree == "t0001" else "working"), rev=rev[:10] if rev else None, commit=rev,
                    size=len(text), lines=lines, **{"from": 1}, to=lines, text=text, more=False, binary=False, masked=(p == "src/masked.cbl"),
                    page=None, change=None, note=None)
    raise Refused(404, "not_found", f"没有 {path}。")

OWN = ("/api/workflow", "/api/users", "/api/people", "/api/board", "/api/backlog", "/api/issues/")
TOLD = '<div style="padding:5px 24px;background:#8a4a00;color:#fff;font-size:13px">试用：这里的改动只在内存里，不写进台账，重新启动就没有了。成员是编的。</div>'
MIME = dict(html="text/html; charset=utf-8", js="text/javascript", css="text/css")


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def send(self, status, body, mime):
        self.send_response(status)
        for k, v in (("Content-Type", mime), ("Content-Length", str(len(body))), ("Cache-Control", "no-cache")): self.send_header(k, v)
        self.end_headers()
        self.wfile.write(body)

    def answer(self, act):
        with LOCK:
            try: status, a = 200, copy.deepcopy(act())
            except Refused as e: status, a = e.status, dict(error=e.code, message=str(e), details=[], change=None, current=e.current)
        self.send(status, json.dumps(a, ensure_ascii=False).encode(), "application/json; charset=utf-8")

    def do_GET(self):
        path = unquote(self.path.split("?")[0])
        if A.source and path.startswith("/api/") and not path.startswith(OWN):
            # Pages on which nothing is written: as the source has them.
            try: a = urllib.request.urlopen(A.source + self.path, timeout=60)
            except urllib.error.HTTPError as e: a = e
            return self.send(a.status, a.read(), "application/json; charset=utf-8")
        if path.startswith("/api/code/") or path == "/api/file":
            return self.answer(lambda: code_answer(self.path))
        if path.startswith("/api/"): return self.answer(lambda: read(path))
        dist = os.path.join(os.path.dirname(HERE), "dist")
        f = os.path.realpath(dist + path)
        if not f.startswith(os.path.realpath(dist) + "/") or not os.path.isfile(f): f = dist + "/index.html"
        body = open(f, "rb").read()
        if f.endswith(".html"): body = body.replace(b'<div id="root">', TOLD.encode() + b'<div id="root">')
        self.send(200, body, MIME.get(f.rsplit(".", 1)[-1], "application/octet-stream"))

    def do_POST(self):
        body = json.loads(self.rfile.read(int(self.headers.get("Content-Length") or 0)) or b"{}")
        key = self.headers.get("Idempotency-Key")

        def act():
            if self.headers.get("X-PM-Request") != "1" or self.headers.get("Origin") != f"http://{self.headers.get('Host')}": raise Refused(401, "no_user", "只有这个页面可以改。")
            if not key or key not in SEEN:
                done = change(self.command, unquote(self.path.split("?")[0]), body)
                CHANGE[0] += 1
                if key: SEEN[key] = done
                return done
            return SEEN[key]

        self.answer(act)

    do_PATCH = do_POST

    def log_message(self, *a): pass


if __name__ == "__main__":
    print(f"http://127.0.0.1:{A.port}/", flush=True)
    ThreadingHTTPServer(("127.0.0.1", A.port), Handler).serve_forever()
