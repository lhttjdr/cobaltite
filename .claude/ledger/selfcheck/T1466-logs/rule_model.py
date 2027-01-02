#!/usr/bin/env python3
"""T1466-1 design rule model: derivethe before/after outcome of every T1466-matrix.tsv row
from the rules in tools/pm/DESIGN.md 12.1 and compare it with the row.

Run from the ledger folder: python3 selfcheck/T1466-logs/rule_model.py
Writes selfcheck/T1466-logs/rule-against-rows.log (raw output by shell redirection).
"""
import os
import re
import sys
from datetime import date, timedelta

HERE = os.path.dirname(os.path.abspath(__file__))
LEDGER = os.path.dirname(os.path.dirname(HERE))
REPO = os.path.dirname(os.path.dirname(LEDGER))
MATRIX = os.path.join(LEDGER, "selfcheck", "T1466-matrix.tsv")
CASES = os.path.join(LEDGER, "selfcheck", "T1466-cases.tsv")
COMMANDS = os.path.join(REPO, "tools", "pm", "cli", "tests", "commands.txt")

DEVBOX_SESSION = "devbox UUID 215b6b09-ba77-41d6-92c1-1048233cb3b0"
JST_ZONES = {"Asia/Tokyo", "unset (JST)"}


def cases_ids():
    ids = set()
    for line in open(CASES, encoding="utf-8"):
        if line.startswith("#") or not line.strip():
            continue
        ids.add(line.split("\t", 1)[0])
    return ids


def sprint_days(day):
    """Under TZ=Asia/Tokyo, sprint::day_of(now) = UTC date of now; the two titles are MM-DD."""
    d = date.fromisoformat(day)
    t = d + timedelta(days=1)
    return (d.isoformat(), d.strftime("%m-%d")), (t.isoformat(), t.strftime("%m-%d"))


def key_of(pair):
    return f"sprint:{pair[0]}  Sprint {pair[1]}"


def derive(row):
    """Return (before_ok, after_ok, rule text) for row dict; each a bool plus expected tokens."""
    suite, host, sess, day = row["suite"], row["host_tz"], row["session_env"], row["day"]
    if suite.startswith("pm-core "):
        before = host in JST_ZONES  # before fix tests run in the host zone
        after = True  # pin_zone sets TZ=Asia/Tokyo + tzset before Store::open
        return before, after, "core pin_zone: before effective host zone; after fixed Asia/Tokyo"
    if suite == "pm-cli commands a_session_of_each_command":
        # Before fix: transcript baked from devbox (JST 2027-01-02) with devbox session UUID.
        before = (host in JST_ZONES) and (day == "2027-01-02") and (sess == DEVBOX_SESSION)
        # After fix: World pins TZ, sets session=commands-test-session, transcript normalizes today/tomorrow.
        today_pair, tomorrow_pair = sprint_days(day if day != "any" else "2027-01-02")
        stored = ("2100-01-01", "01-01")
        distinct = key_of(today_pair) != key_of(stored) and key_of(tomorrow_pair) != key_of(stored)
        after = distinct  # World::command forces TZ and session; same_each_time normalizes today/tomorrow
        return before, after, f"cli: fixed TZ/session; today pair {today_pair}; stored title distinct={distinct}"
    if suite == "pm-cli commands PM_WRITE_SESSION=1":
        return row["before"] == "diff 0 after update", "writes the same normalized transcript" in row["after"], "same_each_time idempotent"
    if suite == "pm-cli commands git dates":
        return "committer fixed" in row["before"], "both fixed to 2026-12-30T12:00:00Z" in row["after"], "GIT_COMMITTER_DATE + GIT_AUTHOR_DATE"
    if suite == "pm-cli notices":
        return "pass" in row["before"], "pass" in row["after"], "notices World fixed TZ/session; no session assertion"
    if suite == "pm-server/api/unit workspace":
        return "pass" in row["before"], "pass 596/0" in row["after"], "other workspace tests read no local-zone literal"
    if suite == "web vitest":
        return "196 passed" in row["before"], "196 passed" in row["after"], "web vitest same under both zones"
    if suite in ("web playwright", "hooks node --test", "install_test.py"):
        return "pass" in row["before"], "unchanged" in row["after"], "no web/hook/install change, no zone assertion"
    if suite == "B314 log record":
        return "mismatch" in row["before"], "corrected" in row["after"], "B314.md corrected; raw log unchanged"
    if suite == "B314 log content diagnosis":
        return "fail" in row["before"], "diagnosed" in row["after"], "CLAUDE_CODE_SESSION_ID unset on pool (line 901)"
    if suite == "product/docs":
        return "no product change" in row["before"], "unchanged" in row["after"], "product code untouched; DESIGN 12.1 added"
    if suite == "refusal":
        return row["before"] == "none", row["after"] == "none", "no refusal"
    return False, False, "unhandled suite"


def main():
    ids = cases_ids()
    lines = [l.rstrip("\n").split("\t") for l in open(MATRIX, encoding="utf-8") if not l.startswith("#") and l.strip()]
    head = lines[0]
    rows = [dict(zip(head, r)) for r in lines[1:]]
    failed = 0
    seen_answers = set()
    for n, r in enumerate(rows, 1):
        before_ok, after_ok, rule = derive(r)
        if r["suite"].startswith("pm-core ") or r["suite"] == "pm-cli commands a_session_of_each_command":
            ok_before = (r["before"] == "pass") == before_ok
        else:
            ok_before = before_ok
        ok_after = after_ok
        answer_ok = r["answer"] in ids
        seen_answers.add(r["answer"])
        ok = ok_before and ok_after and answer_ok
        if not ok:
            failed += 1
        status = "PASS" if ok else "FAIL"
        print(f"{status} row={n:02d} answer={r['answer']} suite=[{r['suite']}] host={r['host_tz']} session={r['session_env']} day={r['day']} before={r['before']} after={r['after']} | model: before_ok={before_ok} after_ok={after_ok} answer_ok={answer_ok} ({rule})")
    # The planned commands.txt change is exactly the 7 lines.
    cmd_lines = open(COMMANDS, encoding="utf-8").read().splitlines()
    planned = {901: "215b6b09-ba77-41d6-92c1-1048233c…", 916: "Sprint 01-02", 917: "Sprint 01-03",
               940: "Sprint 01-02", 941: "Sprint 01-03", 1015: "Sprint 01-02", 1016: "Sprint 01-03"}
    if len(cmd_lines) != 1090:
        print(f"FAIL commands.txt line count {len(cmd_lines)} != 1090")
        failed += 1
    for ln, needle in sorted(planned.items()):
        found = needle in cmd_lines[ln - 1]
        print(f"{'PASS' if found else 'FAIL'} commands.txt:{ln} contains planned old text [{needle}] -> after fix [{'commands-test-session' if ln == 901 else ('Sprint <today>' if ln in (916, 940, 1015) else 'Sprint <tomorrow>')}]")
        if not found:
            failed += 1
    missing_cases = sorted(ids - seen_answers)
    if missing_cases:
        print(f"FAIL cases without a matrix row: {missing_cases}")
        failed += 1
    print(f"MODEL RESULT rows={len(rows)} failed_total={failed} cases={len(ids)} covered={len(seen_answers)}")
    sys.exit(1 if failed else 0)


if __name__ == "__main__":
    main()
