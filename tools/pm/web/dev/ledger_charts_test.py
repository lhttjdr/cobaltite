"""python3 ledger_charts_test.py: what the charts say of a small ledger with a history."""
import os, subprocess, sys, tempfile, unittest
from unittest import mock
sys.dont_write_bytecode = True
import ledger_charts as c


class Charts(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory(); self.addCleanup(folder.cleanup)
        self.top = folder.name; os.mkdir(self.top + "/tasks"); self.git("init", "-q", "-b", "main")
        c.KEPT.clear(); c.ANSWER.clear()

    def git(self, *words, **more): subprocess.run(["git", "-C", self.top, "-c", "user.name=t", "-c", "user.email=t@example.com", *words], check=True, env={**os.environ, **more})

    def file(self, id, state, hours="", progress=0, priority="high"):
        with open(f"{self.top}/tasks/{id}-a.md", "w") as f: f.write(f"---\nid: {id}\nstate: {state}   # x\npriority: {priority}\nestimate_h: {hours}\nprogress: {progress}\n---\nstate: of the text\n")

    def commit(self, at):
        self.git("add", "-A"); self.git("commit", "-qm", "a", GIT_COMMITTER_DATE=at, GIT_AUTHOR_DATE=at)

    def test_left_is_what_was_added_less_what_is_over(self):
        self.file("T0001", "todo", 4); self.file("T0002", "doing", 2, 50); self.file("T0003", "planned", "", 0, "low")
        self.commit("2026-12-23T10:05:00+09:00")
        self.file("T0009", "todo", 99); self.commit("2026-12-23T11:05:00+09:00")  # not the last one of its hour
        os.remove(self.top + "/tasks/T0009-a.md")
        self.file("T0001", "todo", 6, 50); self.file("T0002", "merged", 2, 100); self.file("T0004", "todo", 3)
        self.commit("2026-12-23T11:50:00+09:00")
        self.file("T0001", "dropped", 6, 50); self.file("T0003", "blocked", 5, 0, "low"); self.file("T0005", "merge-queue", 1, 90, "low")  # not committed
        b = c.burn(self.top)
        self.assertEqual(len(b["points"]), 3)
        count = [tuple(p["all"]["count"].values()) for p in b["points"]]
        self.assertEqual(count, [(3, 0, 0, 0), (3, 1, 1, 0), (3, 2, 1, 1)])
        # 4 -> 6 is 2 more, of which half of 6 is done; the hour which was left of T0002; 3 new. Then 3 are left out, 5 were not known, 1 is new.
        self.assertEqual([tuple(p["all"]["hours"].values()) for p in b["points"]], [(5, 0, 0, 0), (6, 5, 4, 0), (8.1, 11, 4.9, 3)])
        self.assertEqual([p["high"]["count"]["left"] for p in b["points"]], [2, 2, 1])
        self.assertEqual(b["points"][-1]["all"]["states"], dict(todo=2, doing=0, review=0, ready=1, done=1, dropped=1))
        self.assertEqual(b["without_estimate"], dict(all=0, high=0))
        self.assertEqual(b["sprint"]["issues"], 0)

    def test_the_sprint_begins_at_nine_with_what_was_chosen_for_it(self):
        t = lambda state, hours, left, sprint="2027-01-04": (state, hours, left, True, sprint)
        at = lambda day, hour: int(c.time.mktime((2027, 1, day, hour, 0, 0, 0, 0, -1)))
        now = [at(4, 12)]
        real = c.time.localtime, c.time.strftime
        with mock.patch.object(c.time, "localtime", lambda s=None: real[0](now[0] if s is None else s)), mock.patch.object(c.time, "strftime", lambda f, s=None: real[1](f, s or real[0](now[0]))):
            before = {"a": t("todo", 4, 1, ""), "b": t("todo", 2, 1, "306"), "c": t("todo", 9, 1, "")}
            points = [(at(4, 7), {}), (at(4, 8), before), (at(4, 10), {**before, "a": t("todo", 4, 1), "b": t("todo", 2, 1)}), (at(4, 12), {**before, "a": t("done", 4, 0), "b": t("doing", 2, .5), "c": t("todo", None, 1)})]
            s = c.sprint(self.top, points)
            self.assertEqual((s["id"], s["begin"], s["end"], s["issues"], s["without_estimate"], s["goal"]), ("2027-01-04", at(4, 9), at(5, 9), 3, 1, None))
            self.assertEqual([(p["at"], p["count"], p["hours"]) for p in s["points"]], [(at(4, 9), 2, 6), (at(4, 10), 2, 6), (at(4, 12), 2, 1)])
            os.mkdir(self.top + "/sprints")
            for text in ("---\ngoal: \"推送 309\"\n---\n", "# Sprint\n\n## 目标\n\n推送 309\n"):
                with open(self.top + "/sprints/2027-01-04.md", "w") as f: f.write(text)
                self.assertEqual(c.goal(self.top, "2027-01-04"), "推送 309")
            now[0] = at(5, 8)
            self.assertEqual(c.sprint(self.top, points)["id"], "2027-01-04", "it goes on until nine")

    def test_how_long_an_issue_stands_and_what_the_finished_ones_took(self):
        t = lambda state: (state, 1, 1, False, "")
        h = 3600
        done = {f"d{n}": t("done") for n in range(1, 7)}
        points = [(0, {"a": t("blocked"), "b": t("todo"), "c": t("todo"), **{i: t("todo") for i in done}}), (h, {"a": t("blocked"), "b": t("doing"), "c": t("todo"), **{i: t("doing") for i in done}}),
                  *((n * h + h, {"a": t("blocked"), "b": t("blocked"), "c": t("todo"), **{i: t("done" if int(i[1:]) <= n else "doing") for i in done}}) for n in range(1, 7))]
        issue = lambda state, flag=None: dict(title="x", state=state, flag=flag, tasks=[dict(id="c-1", kind=dict(label="设计"), state="doing", since=2 * h, holder=None)] if state == "doing" else [])
        data = dict(issues=dict(a=issue("todo", dict(reason="等手册", **{"for": [dict(item="T0002"), dict(item=None)]})), b=issue("doing", dict(reason=None, **{"for": []})), c=issue("doing")), extra={i: dict(T=dict(design=dict(events=[dict(at=2 * h)] if i == "c" else []))) for i in "abc"})
        with mock.patch.object(c, "history", lambda _: points): a = c.ages(self.top, data)
        self.assertEqual(a["took"], dict(count=6, median=3.5, most=6.0))
        found = {i["id"]: (i["state"], i["since"] // h, i["at_least"], i["reason"], i["waits"]) for i in a["items"]}
        # The file of c still says todo, and the gates have a line of it.
        self.assertEqual(found, dict(a=("blocked", 0, True, "等手册", ["T0002"]), b=("blocked", 2, False, None, []), c=("doing", 2, False, None, [])))

    def test_estimates_need_both_figures(self):
        def file(id, state, hours, more): self.file(id, state, hours); open(f"{self.top}/tasks/{id}-a.md", "r+").write(f"---\nid: {id}\nstate: {state}\nestimate_h: {hours}\n{more}---\n")
        file("T0001", "merged", 2, "owner: java-engineer (Java)\nsize: S\nactual_min: 90   # x\n"); file("T0002", "done", 2, "actual_min: 0\n"); file("T0003", "done", "", "actual_min: 30\n"); file("T0004", "dropped", 1, "actual_min: 60\n")
        self.commit("2026-12-23T10:05:00+09:00")
        e = c.estimates(self.top, dict(issues=dict(T0001=dict(title="文件名"))), {"java-engineer": "Java 工程师"})
        self.assertEqual([(i["id"], i["title"], i["role"]["label"], i["size"], i["estimate"], i["worked"]) for i in e["items"]], [("T0001", "文件名", "Java 工程师", "S", 2, 1.5)])
        self.assertEqual((e["finished"], e["without_estimate"], e["without_hours"]), (3, 1, 1))

    def test_load(self):
        now = c.time.time(); h = 3600; ready = ("ready", 1, 1, False, "")
        task = lambda n, kind, state, who=None, since=None: dict(id=f"T{n}", kind=dict(id=kind, label=kind), state=state, since=since, holder=dict(role=who) if who else None)
        issue = lambda tasks, flag=None: dict(title="x", type="software", priority="high", flag=flag, tasks=tasks)
        issues = dict(a=issue([task(1, "design", "review", None, now - 2 * h), task(2, "code", "todo")]), b=issue([task(3, "design", "done"), task(4, "code", "doing", "java-engineer", now)]), c=issue([task(5, "design", "done"), task(6, "code", "todo")]), d=issue([task(7, "design", "todo")], dict(reason="等您回答", since=now - 3 * h)))
        event = lambda verb, at: dict(verb=verb, at=now - at * h)
        T = lambda *e: dict(T=dict(design=dict(events=list(e)), code=dict(events=[])))
        data = dict(issues=issues, open=set(issues), extra=dict(a=T(event("submit", 30), event("return", 23), event("submit", 2)), b=T(event("submit", 40), event("pass", 39)), c=T(), d=T()))
        steps = [dict(key="design", label="设计", author=["internal-designer"], reviewer=["design-reviewer"]), dict(key="code", label="实装", author=["runtime-engineer", "java-engineer"], reviewer=["rules-reviewer"])]
        points = [(now - 5 * h, dict(p=ready, q=ready)), (now - 4 * h, dict(p=("done", 1, 0, False, ""), q=ready)), (now, dict(q=ready))]
        for id, owner in (("c", "java-engineer (x)"),):
            with open(f"{self.top}/tasks/T1-a.md", "w") as f: f.write(f"---\nid: {id}\nowner: {owner}\n---\n")
        with mock.patch.object(c, "history", lambda _: points): l = c.load(self.top, data, dict(software=dict(step=steps)), {"internal-designer": "设计师", "design-reviewer": "设计审查员", "java-engineer": "Java 工程师"}, [(now - 2 * h, now - h), (now - h, None)])
        self.assertEqual([(r["label"], [t["id"] for t in r["at_work"]], r["write"], r["write_high"], [t["id"] for t in r["review"]]) for r in l["roles"]], [("设计审查员", [], 0, 0, ["T1"]), ("Java 工程师", ["T4"], 1, 1, [])])
        # One of the two reviews of a began before the day; p waited an hour for its push and q waits for 5.
        self.assertEqual({s["id"]: (round(s["hours"]), s["now"]) for s in l["stations"]}, {"push": (6, 1), "review:design-reviewer": (3, 1), "user": (3, 1), "machine": (2, 1)})

    def head(self, id, more):
        with open(f"{self.top}/tasks/{id}-a.md", "w") as f: f.write(f"---\nid: {id}\n{more}---\n")

    def test_the_critical_path(self):
        t = lambda hours, left=1, high=True: ("todo", hours, left, high, "")
        now = dict(T0001=t(2), T0002=t(4, .5), T0003=t(1, 1, False), T0004=t(9, 1, False), T0005=t(None))
        for id, more in dict(T0001="depends: [T0003, T0099]\n", T0002="depends: []\nafter: [T0001]\n", T0003="depends: []\n", T0004="depends: []\n", T0005="depends: [T0003]\n").items(): self.head(id, more)
        data = dict(issues={id: dict(title=id, state="todo", flag=None) for id in now})
        with mock.patch.object(c, "history", lambda _: [(0, now)]):
            p = c.path(self.top, data)
            # T0004 is neither high nor waited for.
            self.assertEqual([(i["id"], i["begin"], i["end"], i["slack"], i["level"], i["waits"], i["after"]) for i in p["items"]],
                             [("T0003", 0, 1, 0, 0, [], []), ("T0001", 1, 3, 0, 1, ["T0003"], []), ("T0002", 3, 5, 0, 2, [], ["T0001"]), ("T0005", 1, 1, 4, 1, ["T0003"], [])])
            self.assertEqual((p["hours"], p["left"], [i["critical"] for i in p["items"]], [i["without_estimate"] for i in p["items"]]), (5, 5, [True, True, True, False], [False, False, False, True]))
            self.head("T0003", "depends: [T0002]\n")
            p = c.path(self.top, data)
            self.assertEqual((p["items"], p["hours"], sorted(p["circle"])), ([], None, ["T0001", "T0002", "T0003"]))

    def test_the_tree_of_the_work(self):
        with open(self.top + "/wbs.md", "w") as f:
            f.write("# WBS (PL, 2026-12-31 14:06)\n\n## 2. x\n\n| T0009 | x |\n\n## 3. The tree\n\n### D. Execution\n\n#### D.3 Files & record I/O\n\n| WP | x |\n| T0001 | a |\n| T0002 | b |\n\n## 4. y\n\n| T0003 | c |\n")
        t = lambda state, hours: (state, hours, .5, False, "")
        now = dict(T0001=t("todo", 4), T0002=t("done", 1), T0003=t("todo", None))
        issue = dict(title="x", type="software", state="todo", flag=None, tasks=[dict(id="x-1", kind=dict(label="调查"), state="todo")])
        data = dict(issues=dict(T0001=issue, T0003=issue), open={"T0001", "T0003"}, extra=dict(T0001=dict(parent=None), T0003=dict(parent="T0001")))
        with mock.patch.object(c, "history", lambda _: [(0, now)]): w = c.wbs(self.top, data)
        self.assertEqual([(g["id"], g["title"], g["parent"], g["listed"], g["finished"]) for g in w["groups"]], [("D", "Execution", None, 0, 0), ("D.3", "Files & record I/O", "D", 2, 1)])
        self.assertEqual([(i["id"], i["group"], i["parent"], i["left"]) for i in w["items"]], [("T0001", "D.3", None, 2), ("T0003", None, "T0001", None)])
        self.assertEqual(w["made"], c.time.mktime((2026, 12, 31, 14, 6, 0, 0, 0, -1)))
        os.remove(self.top + "/wbs.md")
        with mock.patch.object(c, "history", lambda _: [(0, now)]): w = c.wbs(self.top, data)
        self.assertEqual((w["made"], w["groups"], [i["group"] for i in w["items"]]), (None, [], [None, None]))

    def test_returns(self):
        lines = ["2026-12-30 10:00	T0001	submit	design	x	s", "2026-12-30 10:05	T0001	return	design	x	1) row missing; the guide", "2026-12-30 10:10	T0001	pass	design	x	ok", "2026-12-30 11:00	T0002	pass	design	x	ok",
                 "2026-12-31 11:00	T0002	return	test	x	strange", "2026-12-31 12:00	T0002	pass	unit	x	ok"]
        with open(self.top + "/gates.tsv", "w") as f: f.write("time	task	verb	gate	who	what	back to\n" + "\n".join(lines) + "\n")
        data = dict(issues=dict(T0001=dict(title="文件名", tasks=[dict(id="T0001-2", kind=dict(id="design"))])))
        r = c.returns(self.top, data, dict(software=dict(step=[dict(key="design", label="设计"), dict(key="unit", label="测试")])))
        self.assertEqual([tuple(k.values()) for k in r["kinds"]], [("design", "设计", 2, 1, 1), ("unit", "测试", 1, 0, 1)])
        self.assertEqual([tuple(d.values()) for d in r["days"]], [("2026-12-30", 2, 1, 1), ("2026-12-31", 1, 0, 1)])
        self.assertEqual([(i["issue"], i["task"], i["kind"], i["causes"]) for i in r["items"]], [("T0002", None, "unit", []), ("T0001", "T0001-2", "design", ["case", "docs"])])
        self.assertEqual((r["unnamed"], {x["id"]: x["count"] for x in r["causes"] if x["count"]}), (1, dict(case=1, docs=1)))

    def test_another_priority_is_added_or_goes_and_what_is_opened_again_is_new(self):
        self.file("T0001", "todo", 4, 0, "low"); self.file("T0002", "merged", 2, 100); self.commit("2026-12-23T10:05:00+09:00")
        self.file("T0001", "todo", 4); self.file("T0002", "todo", 2); self.commit("2026-12-23T11:05:00+09:00")
        self.file("T0001", "todo", 4, 0, "low")
        self.assertEqual([tuple(p["high"]["count"].values()) for p in c.burn(self.top)["points"]], [(0, 0, 0, 0), (2, 2, 0, 0), (1, 1, 0, 0)])


if __name__ == "__main__": unittest.main()
