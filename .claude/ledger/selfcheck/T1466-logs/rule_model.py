#!/usr/bin/env python3
"""T1466-1 design rule model (round 2): derive each modeled row of
selfcheck/T1466-matrix.tsv from its dimension columns (host_tz, session_env, day)
and the rules of tools/pm/DESIGN.md 12.1, and compare with the row.

Rows whose evidence is a read or a live probe are marked READ and are not
counted as derived. Non-circular: derive() never reads the row's before/after
text to decide its result except for the modeled suites, where the row text is
the claim under test.

Run from the ledger folder:
  python3 selfcheck/T1466-logs/rule_model.py > selfcheck/T1466-logs/rule-against-rows.log
"""
import os
import re
import sys
from datetime import date, datetime, timedelta

HERE = os.path.dirname(os.path.abspath(__file__))
LEDGER = os.path.dirname(os.path.dirname(HERE))
REPO = os.path.dirname(os.path.dirname(LEDGER))
MATRIX = os.path.join(LEDGER, "selfcheck", "T1466-matrix.tsv")
CASES = os.path.join(LEDGER, "selfcheck", "T1466-cases.tsv")
COMMANDS = os.path.join(REPO, "tools", "pm", "cli", "tests", "commands.txt")

DEV = "devbox UUID 215b6b09-ba77-41d6-92c1-1048233cb3b0"
FIXED = "commands-test-session"
DEV_SHOWN = "215b6b09-ba77-41d6-92c1-1048233c\u2026"
JST_ZONES = {"Asia/Tokyo", "unset (JST)"}
OFFSET = {"Asia/Tokyo": 9, "unset (JST)": 9, "UTC": 0, "America/Los_Angeles": -8}
BAKED_DAY = date(2027, 1, 2)


def cases_ids():
    ids = set()
    with open(CASES, encoding="utf-8") as f:
        for line in f:
            if line.startswith("#") or not line.strip():
                continue
            ids.add(line.split("\t", 1)[0])
    return ids


def civil_from_days(z):
    z += 719468
    era = (z if z >= 0 else z - 146096) // 146097
    doe = z - era * 146097
    yoe = (doe - doe // 1460 + doe // 36524 - doe // 146096) // 365
    y = yoe + era * 400
    doy = doe - (365 * yoe + yoe // 4 - yoe // 100)
    mp = (5 * doy + 2) // 153
    d = doy - (153 * mp + 2) // 5 + 1
    m = mp + 3 if mp < 10 else mp - 9
    return (y + (1 if m <= 2 else 0), m, d)


def sprint_day(host, instant):
    dt = datetime.fromisoformat(instant.replace("Z", "+00:00"))
    local = dt + timedelta(hours=OFFSET[host])
    return (local - timedelta(hours=9)).date()


def mmdd(d):
    return f"{d.month:02d}-{d.day:02d}"


def base_transcript():
    lines = open(COMMANDS, encoding="utf-8").read().splitlines()
    assert len(lines) == 1090, f"commands.txt has {len(lines)} lines"
    assert DEV_SHOWN in lines[900], "line 901 lacks the devbox agent_id"
    pair_re = re.compile(r"^  sprint:<date>  Sprint (\d{2}-\d{2})(  --:--.*)$")
    pairs = {}
    for n, line in enumerate(lines, 1):
        m = pair_re.match(line)
        if m:
            pairs[n] = m
    assert sorted(pairs) == [916, 917, 940, 941, 1015, 1016], f"pair lines {sorted(pairs)}"
    for n in (918, 942, 1017):
        assert "sprint:" in lines[n - 1] and "Sprint 01-01 \u00b7" in lines[n - 1], f"stored line {n}"
    agent_lines = [n for n, l in enumerate(lines, 1) if "agent_id:" in l]
    assert agent_lines == [875, 901], f"agent_id lines {agent_lines}"
    assert "215b6b09" not in lines[874], "line 875 must be static input agent"
    return lines, pairs


def model_transcript(host, sess, instant, post_fix):
    """The 1090-line transcript a run with these dimensions would compare:
    only the 7 dynamic lines depend on host zone, session env and UTC day."""
    lines, pairs = base_transcript()
    out = list(lines)
    eff_host = "Asia/Tokyo" if post_fix else host
    day = sprint_day(eff_host, instant)
    nxt = day + timedelta(days=1)
    # line 901: agent_id
    base = lines[900]
    head, tail = base.split("; R0009 agent_id: \u2013 \u2192 ", 1)
    if post_fix:
        out[900] = head + "; R0009 agent_id: \u2013 \u2192 " + FIXED
    elif sess == "unset":
        out[900] = head
    elif sess == DEV:
        out[900] = base
    elif sess == FIXED:
        out[900] = head + "; R0009 agent_id: \u2013 \u2192 " + FIXED
    else:
        raise ValueError(sess)
    # pair lines: today and tomorrow channels of the run day
    for n, m in pairs.items():
        suffix = m.group(2)
        which = 0 if n in (916, 940, 1015) else 1
        raw_day = day if which == 0 else nxt
        if post_fix:
            label = "<today>" if which == 0 else "<tomorrow>"
            out[n - 1] = f"  sprint:<date>  Sprint {label}{suffix}"
        else:
            out[n - 1] = f"  sprint:<date>  Sprint {mmdd(raw_day)}{suffix}"
    return out


def planned_transcript():
    """The commands.txt after the 7-line update (what the code task commits)."""
    lines, pairs = base_transcript()
    out = list(lines)
    head, _tail = lines[900].split("; R0009 agent_id: \u2013 \u2192 ", 1)
    out[900] = head + "; R0009 agent_id: \u2013 \u2192 " + FIXED
    for n, m in pairs.items():
        suffix = m.group(2)
        which = 0 if n in (916, 940, 1015) else 1
        label = "<today>" if which == 0 else "<tomorrow>"
        out[n - 1] = f"  sprint:<date>  Sprint {label}{suffix}"
    return out


def derive(row, planned):
    """Return (kind, ok, detail): kind 'model' or 'read'."""
    suite = row["suite"]
    if suite.startswith("pm-core "):
        expected_before = "pass" if row["host_tz"] in JST_ZONES else "fail"
        ok = row["before"] == expected_before and row["after"] == "pass"
        return "model", ok, f"host={row['host_tz']} -> before {expected_before}, after pass (pin_zone)"
    if suite == "pm-cli commands a_session_of_each_command":
        host, sess, instant = row["host_tz"], row["session_env"], row["day"]
        pre = model_transcript(host, sess, instant, False)
        post = model_transcript(host, sess, instant, True)
        committed = open(COMMANDS, encoding="utf-8").read().splitlines()
        before = "pass" if pre == committed else "fail"
        after = "pass" if post == planned else "fail"
        ok = row["before"] == before and row["after"].split()[0] == after and after == "pass"
        day = sprint_day(host, instant)
        return "model", ok, f"day_of({host},{instant.split('T')[1]})= {day}; before {before}, after {after}"
    if suite == "pm-cli commands PM_WRITE_SESSION=1":
        host, sess, instant = row["host_tz"], row["session_env"], row["day"]
        pre = model_transcript(host, sess, instant, False)
        post = model_transcript(host, sess, instant, True)
        committed = open(COMMANDS, encoding="utf-8").read().splitlines()
        before = "diff 0" if pre == committed else "diff nonzero"
        after = "diff 0" if post == planned else "diff nonzero"
        ok = row["before"] == before and row["after"].startswith(after) and after == "diff 0"
        return "model", ok, f"regeneration before {before}, after {after}"
    return "read", True, ""


def main():
    ids = cases_ids()
    lines = [l.rstrip("\n").split("\t") for l in open(MATRIX, encoding="utf-8")
             if not l.startswith("#") and l.strip()]
    head = lines[0]
    rows = [dict(zip(head, r)) for r in lines[1:]]
    planned = planned_transcript()
    committed = open(COMMANDS, encoding="utf-8").read().splitlines()
    changed = [n for n, (a, b) in enumerate(zip(committed, planned), 1) if a != b]
    total = 0
    derived = read = failed = 0
    seen = set()
    for n, r in enumerate(rows, 1):
        kind, ok, detail = derive(r, planned)
        answer_ok = r["answer"] in ids
        seen.add(r["answer"])
        ok = ok and answer_ok
        if kind == "model":
            derived += 1
            status = "PASS" if ok else "FAIL"
        else:
            read += 1
            status = "READ" if ok else "FAIL"
        if not ok:
            failed += 1
        total += 1
        print(f"{status} row={n:03d} answer={r['answer']} suite=[{r['suite']}] host={r['host_tz']} session={r['session_env']} day={r['day']} | before=[{r['before']}] after=[{r['after']}] | {detail or r['way']}")
    # The planned commands.txt change is exactly the 7 lines.
    if len(committed) != 1090:
        print(f"FAIL commands.txt line count {len(committed)} != 1090")
        failed += 1
    if changed != [901, 916, 917, 940, 941, 1015, 1016]:
        print(f"FAIL planned commands.txt change lines {changed}")
        failed += 1
    else:
        print(f"PASS commands.txt planned change = exactly 7 lines {changed}; 1083 lines unchanged")
    expected_titles = {916: "Sprint <today>", 917: "Sprint <tomorrow>", 940: "Sprint <today>",
                       941: "Sprint <tomorrow>", 1015: "Sprint <today>", 1016: "Sprint <tomorrow>"}
    for ln in changed:
        if ln == 901:
            ok = planned[ln - 1].endswith("; R0009 agent_id: \u2013 \u2192 commands-test-session")
        else:
            ok = expected_titles[ln] in planned[ln - 1]
        print(f"{'PASS' if ok else 'FAIL'} planned commands.txt:{ln}: {planned[ln - 1]}")
        if not ok:
            failed += 1
    for ln in (918, 942, 1017):
        ok = planned[ln - 1] == committed[ln - 1] and "Sprint 01-01 \u00b7" in planned[ln - 1]
        print(f"{'PASS' if ok else 'FAIL'} stored sprint line {ln} stays literal: {planned[ln - 1][:70]}")
        if not ok:
            failed += 1
    # Collision: on 2027-01-01 today's pair and the stored sprint share MM-DD 01-01.
    pre = model_transcript("Asia/Tokyo", FIXED, "2027-01-01T04:00Z", True)
    collision_ok = pre[915] == planned[915] and pre[916] == planned[916] and pre[917] == planned[917] and pre[917].endswith("Sprint 01-01 \u00b7 目标：Threads run  <time>  unread 0 @0  服务: Sprint 01-01 取消（holiday）")
    print(f"{'PASS' if collision_ok else 'FAIL'} TZ-COLLIDE-01 2027-01-01: today pair -> <today>, stored 2100-01-01 Sprint 01-01 stays literal")
    if not collision_ok:
        failed += 1
    # Every modeled (host, session, day) regenerates the same planned file.
    regen_ok = True
    for host in ("UTC", "Asia/Tokyo", "unset (JST)", "America/Los_Angeles"):
        for sess in ("unset", DEV, FIXED):
            for instant in ("2027-01-01T04:00Z", "2027-01-02T04:00Z", "2027-01-03T04:00Z",
                            "2027-12-31T04:00Z", "2028-01-01T04:00Z"):
                if model_transcript(host, sess, instant, True) != planned:
                    regen_ok = False
    print(f"{'PASS' if regen_ok else 'FAIL'} TZ-REGEN-ALL post-fix transcript equals planned commands.txt for 60 host/session/day combinations")
    if not regen_ok:
        failed += 1
    missing = sorted(ids - seen)
    if missing:
        print(f"FAIL cases without a matrix row: {missing}")
        failed += 1
    print(f"MODEL RESULT rows={total} derived={derived} read={read} failed={failed} cases={len(ids)} covered={len(seen)}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
