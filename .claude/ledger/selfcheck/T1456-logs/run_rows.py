#!/usr/bin/env python3
"""Runs the cases of T1456 against the rule model and every row of selfcheck/T1456-matrix.tsv, and records the
today probes (the installed pm binary read-only, and read-only queries of the live database), writing
selfcheck/T1456-logs/rule-against-rows.log. No token is read or printed; nothing is changed."""

import json
import os
import sqlite3
import subprocess
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rule_model  # noqa: E402
import gen_matrix  # noqa: E402

LOG = os.path.join(HERE, "rule-against-rows.log")
PM = os.path.expanduser("~/.cobaltite/pm/bin/pm")
DB = os.path.expanduser("~/.cobaltite/pm/pm.db")


def run(cmd, timeout=30):
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    return p.returncode, p.stdout, p.stderr


def today_wake():
    out = []
    rc, so, se = run([PM, "wake", "--all", "--json"])
    out.append(f"-- pm wake --all --json (read-only, no token): rc={rc}")
    if rc != 0:
        out.append((so + se)[:800])
        return out, None
    wake = json.loads(so)
    lines = wake["lines"]
    counts = {}
    for l in lines:
        counts[l["kind"]] = counts.get(l["kind"], 0) + 1
    out.append(f"lines={len(lines)} kinds={dict(sorted(counts.items()))}")
    new_kinds = [k for k in ("STALE-BLOCK", "PUSH-WAIT", "TODO-HIGH") if k in counts]
    out.append(f"new kinds present today: {new_kinds or 'none'}")
    for want in ("T0918", "T1139", "T1454-1", "T1406", "B315", "T1320", "T1395"):
        hit = [l for l in lines if l["item"] == want]
        if hit:
            for l in hit:
                out.append(f"  {l['kind']} {l['item']} [{l['key']}]: {l['text']}")
        else:
            out.append(f"  {want}: no wake line today")
    rc2, so2, se2 = run([PM, "wake"])
    out.append(f"-- pm wake (default cut): rc={rc2}")
    tail = (so2 + se2).splitlines()
    out.append(f"printed {len(tail)} lines; last: {tail[-1] if tail else ''}")
    return out, wake


def today_db():
    out = []
    now = int(time.time())
    db = sqlite3.connect(f"file:{DB}?mode=ro", uri=True)
    db.row_factory = sqlite3.Row
    out.append(f"-- read-only queries at {time.strftime('%F %T', time.localtime(now))} (unix {now})")

    def q(label, sql, params=()):
        rows = db.execute(sql, params).fetchall()
        out.append(f"-- {label}: {len(rows)} rows")
        for r in rows[:12]:
            out.append("  " + " | ".join(str(r[k]) for k in r.keys()))

    q("tasks in review with no open reviewer assignment",
      "SELECT t.item, t.key FROM task t JOIN item i ON i.id=t.item WHERE i.state='review' "
      "AND NOT EXISTS (SELECT 1 FROM assignment a WHERE a.task=t.item AND a.duty='reviewer' AND a.until IS NULL)")
    q("returned tasks with open author assignment",
      "SELECT i.id, i.field_versions, (SELECT a.user FROM assignment a WHERE a.task=i.id AND a.duty='author' AND a.until IS NULL) AS author "
      "FROM item i WHERE i.kind='task' AND i.state='returned'")
    q("blocked issues with a waits_for target not open (all targets done/merge-queue/dropped)",
      "SELECT l.\"from\" AS issue, l.\"to\" AS target, j.state FROM issue_link l JOIN item j ON j.id=l.\"to\" "
      "WHERE l.kind='waits_for' AND l.until IS NULL AND l.\"from\" IN (SELECT id FROM item WHERE kind='issue' AND state='blocked') "
      "ORDER BY l.\"from\", l.\"to\"")
    q("merge-queue joined issues, join change time",
      "SELECT k.item, substr(k.joined_commit,1,10) AS jcommit, (SELECT c.at FROM change c WHERE c.seq=json_extract(i.field_versions,'$.\"joined_commit\"[1]')) AS joined_at "
      "FROM issue k JOIN item i ON i.id=k.item WHERE i.state='merge-queue' AND k.joined_commit IS NOT NULL ORDER BY k.item")
    q("open deliveries and stop_at",
      "SELECT d.item, d.stop_at, datetime(d.stop_at,'unixepoch','localtime') AS stop_local FROM delivery d JOIN item i ON i.id=d.item WHERE i.state='open'")
    q("high priority todo issues (all)",
      "SELECT count(*) AS n FROM item i JOIN issue k ON k.item=i.id WHERE i.state='todo' AND k.priority='high'")
    q("high priority todo with no open waits_for target and no open child",
      "SELECT i.id FROM item i JOIN issue k ON k.item=i.id WHERE i.state='todo' AND k.priority='high' "
      "AND NOT EXISTS (SELECT 1 FROM issue_link l JOIN item j ON j.id=l.\"to\" WHERE l.\"from\"=i.id AND l.kind='waits_for' AND l.until IS NULL "
      "AND NOT (j.kind='issue' AND j.state IN ('done','dropped','merge-queue') OR j.kind='delivery' AND j.state IN ('pushed','given_up'))) "
      "AND NOT EXISTS (SELECT 1 FROM item c WHERE c.parent=i.id AND c.kind='issue' AND c.state NOT IN ('done','dropped')) ORDER BY i.id")
    q("T1373 history (blocked then stale unblock)",
      "SELECT seq, datetime(at,'unixepoch','localtime') AS at, verb, substr(coalesce(reason,''),1,80) AS reason FROM change WHERE item='T1373' ORDER BY seq")
    q("live flags with no target, newest first",
      "SELECT item, substr(reason,1,40) AS reason, since, until FROM flag ORDER BY number DESC LIMIT 8")
    db.close()
    return out


def check_matrix():
    path = os.path.join(gen_matrix.LEDGER, "selfcheck/T1456-matrix.tsv")
    rows = []
    with open(path, encoding="utf8") as f:
        for line in f:
            if line.startswith("#") or line.startswith("case\t") or not line.strip():
                continue
            rows.append(line.rstrip("\n").split("\t"))
    cases = {cid: (fn() == exp, desc) for cid, desc, fn, exp in rule_model.CASES}
    lines = []
    bad = 0
    passed = 0
    for r in rows:
        answer = r[-1]
        if answer.startswith("WF-"):
            ok, desc = cases.get(answer, (False, "unknown case"))
            if answer in [m[0] for m in gen_matrix.META]:
                passed += 1 if ok else 0
                if not ok:
                    bad += 1
                lines.append(f"{'PASS' if ok else 'FAIL'} matrix {r[0]} {r[1]} | {r[2]} | {r[3]} | {r[4]} -> {answer} {desc}")
            else:
                lines.append(f"READ matrix row -> {answer}")
        else:
            lines.append(f"READ matrix {r[1]} | {r[2]} | {r[3]} | {r[4]} -> {answer[:100]}")
    return rows, lines, passed, bad


def main():
    out = ["# T1456-1 rule against rows (tools/pm/DESIGN.md 6.1a, the wake watchdog)",
           f"# model cases: {len(rule_model.CASES)} (selfcheck/T1456-cases.tsv); design read back: {gen_matrix.LEDGER}",
           "# 1. today probes of the installed pm binary (read-only, no token) and the live database"]
    wake_lines, _ = today_wake()
    out.extend(wake_lines)
    out.extend(today_db())
    out.append(f"# 2. rule model against every case (WF-001..WF-{len(rule_model.CASES):03d})")
    bad = 0
    for cid, desc, fn, exp in rule_model.CASES:
        got = fn()
        ok = got == exp
        if not ok:
            bad += 1
        out.append(f"{'PASS' if ok else 'FAIL'} {cid} {desc}" + ("" if ok else f"\n   exp={exp}\n   got={got}"))
    out.append(f"model_cases={len(rule_model.CASES)} passed={len(rule_model.CASES) - bad} failed={bad}")
    out.append("# 3. matrix rows against the model")
    rows, mlines, passed, mbad = check_matrix()
    out.extend(mlines)
    out.append(f"matrix_rows={len(rows)} wf_rows={passed + mbad} passed={passed} failed={mbad}")
    with open(LOG, "w", encoding="utf8") as f:
        f.write("\n".join(out) + "\n")
    print(f"cases={len(rule_model.CASES)} failed={bad}; matrix_rows={len(rows)} failed={mbad}; log={LOG}")
    return 1 if bad or mbad else 0


if __name__ == "__main__":
    sys.exit(main())
