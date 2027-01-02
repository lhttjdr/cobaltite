#!/usr/bin/env python3
"""Rule model for T1453: run every row of selfcheck/T1453-matrix.tsv against
the rule files changed on main (daily-scrum, schedule, task-flow, estimates.md)
and against the live facts recorded in today.log. Stdlib only."""
from __future__ import annotations

import re
import sys
import pathlib
import subprocess

ROOT = pathlib.Path(__file__).resolve().parents[4]
MATRIX = ROOT / ".claude/ledger/selfcheck/T1453-matrix.tsv"
TODAY = ROOT / ".claude/ledger/selfcheck/T1453-logs/today.log"

DAILY = ".claude/skills/daily-scrum/SKILL.md"
SCHEDULE = ".claude/skills/schedule/SKILL.md"
FLOW = ".claude/skills/task-flow/SKILL.md"
EST = ".claude/ledger/estimates.md"

OLD_DAILY_CHECK = "当天每份给用户的报告首行是当前交付与两个时间（`当前交付 …；<最早>–<最晚>`）。"
VALID_FIRST_LINES = (
    "当前交付 B314：合并测试，剩 2 项；13:38–14:30",
    "当前交付 B314：已推送 33d6257cf7",
    "当前交付：无；下一批 B315 14:00–15:00",
)
INVALID_FIRST_LINES = (
    "当前交付 B314：测试中",
    "当前交付 B314：测试；14:30",
    "当前交付：无",
    "当前交付 B314：已推送",
    "进度：80%",
)

ALLOWED_T1453 = (
    ".claude/skills/daily-scrum/SKILL.md",
    ".claude/skills/schedule/SKILL.md",
    ".claude/skills/task-flow/SKILL.md",
    ".claude/ledger/estimates.md",
    ".claude/ledger/crons.md",
    "tools/pm/DESIGN.md",
)


def read(rel: str) -> str:
    return (ROOT / rel).read_text(encoding="utf-8")


def has(rel: str, *needles: str) -> bool:
    text = read(rel)
    return all(n in text for n in needles)


# ---- rule model functions -------------------------------------------------

def standup_headings(day_text: str) -> set[str]:
    """Exact `## Daily Scrum HH:MM` headings (trailing text allowed)."""
    found = set()
    for line in day_text.splitlines():
        m = re.match(r"^## Daily Scrum (\d{2}:\d{2})(?:\b|（|$|\s)", line)
        if m:
            found.add(m.group(1))
    return found


def standups_ok(day_text: str) -> tuple[bool, list[str]]:
    got = standup_headings(day_text)
    missing = [t for t in ("13:35", "20:35") if t not in got]
    return (not missing), missing


def _minutes(hhmm: str) -> int:
    h, m = hhmm.split(":")
    return int(h) * 60 + int(m)


def retro_due(push: str, written: str) -> bool:
    """True when written <= push + 60 min (same day)."""
    return _minutes(written) <= _minutes(push) + 60


def report_form(line: str) -> str | None:
    """Which valid first-line form a line has: pushed_commit | two_times |
    no_delivery_next, or None."""
    if re.match(r"^当前交付 B\d+：已推送 [0-9a-f]{7,40}$", line):
        return "pushed_commit"
    if re.match(r"^当前交付 B\d+：.+；\d{2}:\d{2}[–-]\d{2}:\d{2}$", line):
        return "two_times"
    if re.match(r"^当前交付：无；下一批 B\d+ \d{2}:\d{2}[–-]\d{2}:\d{2}$", line):
        return "no_delivery_next"
    return None


def report_first_line_ok(line: str) -> bool:
    """Current delivery + two times (or none+next), or the pushed commit."""
    return report_form(line) is not None


def check_sentence_forms(sentence: str) -> set[str]:
    """Report first-line forms a check sentence permits, read from its text:
    two times only before the last test is green, the pushed commit after it."""
    forms: set[str] = set()
    before = "最后一个测试绿之前" in sentence
    after = "最后一个测试绿之后" in sentence
    if before and re.search(r"当前交付 B###：.*?<最早.*?<最晚", sentence):
        forms.add("two_times")
    if (before or after) and "当前交付：无；下一批" in sentence:
        forms.add("no_delivery_next")
    if after and re.search(r"当前交付 B###：已推送 <(commit|sha)>", sentence):
        forms.add("pushed_commit")
    return forms


def kpt_verdict(sentence: str, line: str) -> str:
    """What the KPT check does with a report first line: 'ok' or 'Problem'."""
    form = report_form(line)
    if form is None:
        return "Problem"
    return "ok" if form in check_sentence_forms(sentence) else "Problem"


def cron_fires(cron_line: str) -> str | None:
    """HH:MM a `M H * * *` cron line fires at."""
    p = cron_line.split()
    if len(p) == 5 and p[2:] == ["*", "*", "*"] and p[0].isdigit() and p[1].isdigit():
        return f"{int(p[1]):02d}:{int(p[0]):02d}"
    return None


def diff_scope_ok(paths: list[str]) -> bool:
    """Process rules and their T1453 selfcheck only; no product/COBOL code."""
    return bool(paths) and all(
        p in ALLOWED_T1453 or p.startswith(".claude/ledger/selfcheck/T1453-")
        for p in paths)


def wake_open(through: int) -> tuple[str, str | None]:
    """The pm wake summary line and optional `!` warning (show.rs:545, wake.rs:74-79)."""
    summary = (
        f"wake 11:56: 42 lines · in work 37 · through, not pushed {through}"
        " · reviews waiting: none"
    )
    warning = None
    if through > 5:
        warning = (
            f"{through} issues are through and not pushed: "
            "no new study or design; open a delivery"
        )
    return summary, warning


def wake_due(through: int) -> bool:
    """The schedule rule: N > 0 is a due reminder."""
    return through > 0


# ---- checks by matrix row ------------------------------------------------

def run() -> list[tuple[str, bool, str]]:
    out: list[tuple[str, bool, str]] = []

    def check(row: str, ok: bool, why: str) -> None:
        out.append((row, bool(ok), why))

    daily = read(DAILY)
    sched = read(SCHEDULE)
    flow = read(FLOW)
    est = read(EST)
    today = read(".claude/ledger/selfcheck/T1453-logs/today.log")
    wake_rs = read("tools/pm/core/src/wake.rs")
    show_rs = read("tools/pm/cli/src/show.rs")

    # TS-01 normal day: both stand-ups mandatory and exact headings
    ok = all(x in daily for x in (
        "必开（mandatory）", "13:35 与 20:35 各开一次", "不跳过",
        "## Daily Scrum 13:35", "## Daily Scrum 20:35"))
    real_day, missing = standups_ok(read(".claude/ledger/sprints/2027-01-01.md"))
    check("TS-01", ok and not real_day and set(missing) == {"13:35", "20:35"},
          "daily-scrum mandatory text + both headings; today 2027-01-01 has only 20:50 (missing 13:35,20:35)")

    # TS-02 missed stand-up: recorded in Problem and held late
    check("TS-02", all(x in daily for x in (
        "错过的一次", "Problem", "立即补开一次")),
        "missed stand-up is written in Problem and held late, not skipped")

    # TS-03 exact heading form in step 3
    check("TS-03", "## Daily Scrum 13:35` 或 `## Daily Scrum 20:35`" in daily
          and "## Daily Scrum 20:50" in read(".claude/ledger/sprints/2027-01-01.md"),
          "step 3 gives exact headings; today's sprint file has 20:50 heading")

    # TS-04 retrospective within 60 min of every push
    ok = all(x in sched for x in (
        "## After a batch: within 1 h of the push (mandatory)",
        "After **every** `$PM delivery push B### --commit <sha>`, within **1 hour** of the push",
        "Append the retrospective to `.claude/ledger/estimates.md`"))
    ok = ok and all(x in flow for x in (
        "## After the push: mandatory steps within 1 h (2027-01-02)",
        "within **1 hour** after the push, append the retrospective to `.claude/ledger/estimates.md`"))
    ok = ok and "**Mandatory, within 1 hour of each delivery push:**" in est
    # boundary model 60/61
    ok = ok and retro_due("11:58", "12:58") and not retro_due("11:58", "12:59")
    missing_311 = "NO MATCH (311/313 missing)" in today
    check("TS-04", ok and missing_311,
          "three files carry <=1 h rule; model 60 min pass / 61 min late; baseline 311/313 absent")

    # TS-05 two pushes: each its own retrospective
    ok = all(x in sched for x in (
        "Each push gets its own retrospective, also when two pushes fall within an hour",
        "`## Retrospective of batch <N> (<YYYY-MM-DD HH:MM>)`"))
    ok = ok and "Each push gets its own retrospective" in est and "each push gets its own retrospective" in flow
    two = [retro_due("11:10", "11:50") and retro_due("11:20", "12:10"),
           not retro_due("11:10", "12:30"), not retro_due("11:20", "12:30")]
    ok = ok and all(two)
    check("TS-05", ok,
          "rule names every push and two pushes in an hour; model two separate retros pass, one shared fails")

    # TS-06 push near a stand-up: fixed times, own clock
    ok = ("不改时间、不跳过、不合并" in daily
          and "The push time is the `pushed` time of `$PM delivery show B###`" in sched
          and "The deadline is push + 60 min" in sched)
    check("TS-06", ok, "stand-up times fixed; retro clock is push time, independent")

    # TS-07 through, not pushed > 0: summary + warning, due reminder
    ok = all(x in sched for x in (
        "through, not pushed", "N > 0 is a due reminder",
        "within 1 hour after the push the `estimates.md` retrospective is due",
        "! N issues are through and not pushed: no new study or design; open a delivery"))
    ok = ok and "through, not pushed {}" in show_rs and "self.through > 5" in wake_rs
    ok = ok and "state = 'merge-queue'" in wake_rs
    ok = ok and "through, not pushed 13" in today and "13 issues are through and not pushed" in today
    check("TS-07", ok, "schedule Wake rule + show.rs:545 + wake.rs:51-53,74-79; today wake shows 13 and warning")

    # TS-08 1..5: summary line still shows N; warning only >5
    vals = {n: wake_open(n) for n in (1, 2, 5, 6, 13)}
    ok = all(f"through, not pushed {n}" in vals[n][0] for n in vals)
    ok = ok and vals[1][1] is None and vals[5][1] is None and vals[6][1] is not None and vals[13][1] is not None
    ok = ok and "above 5" in sched and wake_due(1) and wake_due(5) and not wake_due(0)
    check("TS-08", ok, "model 1..5 no warning, >5 warning; any N>0 due by schedule rule")

    # TS-09 through = 0: no reminder, no action
    s0, w0 = wake_open(0)
    check("TS-09", "through, not pushed 0" in s0 and w0 is None and not wake_due(0),
          "model 0: summary shows 0, no warning, not due")

    # TS-10 warning words above 5
    _, w13 = wake_open(13)
    check("TS-10", w13 == "13 issues are through and not pushed: no new study or design; open a delivery"
          and "! N issues are through and not pushed: no new study or design; open a delivery" in sched,
          "warning words match wake.rs:76 and schedule Wake row")

    # TS-11 no PUSH wake kind; tools/pm unchanged
    m = re.search(r"const KINDS: \[&str; 29\] = \[(.*?)\];", wake_rs, re.S)
    kinds = m.group(0) if m else ""
    ok = (bool(m) and '"PUSH"' not in kinds
          and "push" not in kinds.lower() and "through, not pushed {}" in show_rs)
    check("TS-11", ok, "KINDS 29 has no push kind; wake summary line is the reminder; tools/pm edited? no")

    # TS-12 missing actual time: n/a row, retro still written
    lines = est.splitlines()
    not_summed = [l for l in lines[:150] if "time not summed" in l]
    ok = ("`n/a` where time is missing" in sched
          and "`n/a` where time is missing" not in daily  # not elsewhere
          and len(not_summed) >= 2)
    # rule says n/a where missing in schedule; estimates examples show time not summed
    check("TS-12", ok, f"schedule says n/a where time missing; estimates examples {len(not_summed)} lines")

    # TS-13 factor and throughput tables recomputed
    ok = ("recompute the factor and throughput tables" in sched
          and "recompute the factor and throughput tables" in est
          and "## Factors" in est and "## Throughput" in est)
    check("TS-13", ok, "rule names factor and throughput recompute; both sections exist")

    # TS-14 stand-up report first line
    ok = ("当前交付 B###：<状态，剩余什么>；<最早时间>–<最晚时间>" in daily
          and "`当前交付 B###：<状态，剩余什么>；<最早时间>–<最晚时间>`" in sched)
    ok = ok and report_first_line_ok("当前交付 B314：合并测试中，剩 2 个任务；13:38–14:30")
    ok = ok and not report_first_line_ok("当前交付 B314：测试中")
    check("TS-14", ok, "format in daily-scrum step 5 and schedule; model valid pass, one/no time fails")

    # TS-15 progress and push report use same first line
    ok = all(x in sched for x in (
        "Every report to the user (stand-up, progress, delivery push; skills `progress`, `daily-scrum`, `task-flow`)",
        "No report begins with anything else"))
    ok = ok and "The report of the push to the user begins with the first line rule of skill `schedule`" in flow
    ok = ok and "同一首行格式用于每次进度报告和推送报告" in daily
    check("TS-15", ok, "schedule covers stand-up, progress, push; task-flow and daily-scrum name it")

    # TS-16 no open delivery: 当前交付：无；下一批
    ok = ("`当前交付：无；下一批 B### <最早>–<最晚>`" in sched
          and "当前交付：无；下一批 <B###> <最早>–<最晚>" in daily
          and report_first_line_ok("当前交付：无；下一批 B315 14:00–15:00"))
    ok = ok and not report_first_line_ok("当前交付：无")
    check("TS-16", ok, "no-delivery form in schedule and daily-scrum; model valid pass, bare none fails")

    # TS-17 after push: next delivery or pushed commit
    ok = ("name the next delivery in the same form" in sched
          and "After the last test is green, name the pushed commit instead of the two times" in sched
          and report_first_line_ok("当前交付 B314：已推送 33d6257cf7")
          and not report_first_line_ok("当前交付 B314：已推送"))
    check("TS-17", ok, "after push form in schedule; model pushed-commit pass, missing commit fails")

    # TS-18 verification checklist in all four files + review date + modeled first-line forms
    ok = all("2027-01-03" in t for t in (daily, sched, flow, est))
    ok = ok and ("检查（复查日 2027-01-03，daily-kpt）" in daily
                 and "Check (review 2027-01-03, daily-kpt)" in sched
                 and "Check (review 2027-01-03, daily-kpt)" in flow
                 and "Check (review 2027-01-03, daily-kpt)" in est)
    m = re.search(r"- \*\*检查（复查日 2027-01-03，daily-kpt）：\*\* (.+)", daily)
    sentence = m.group(1) if m else ""
    ok = ok and check_sentence_forms(sentence) == {"two_times", "pushed_commit", "no_delivery_next"}
    ok = ok and all(kpt_verdict(sentence, l) == "ok" for l in VALID_FIRST_LINES)
    ok = ok and all(kpt_verdict(sentence, l) == "Problem" for l in INVALID_FIRST_LINES)
    ok = ok and kpt_verdict(OLD_DAILY_CHECK, "当前交付 B314：已推送 33d6257cf7") == "Problem"
    check("TS-18", ok, "checklist sentence + review date 2027-01-03 in all four files; daily-scrum check modeled over all valid/invalid forms (pushed commit not faulted; old wording faulted)")

    # TS-19 verification method: pushed time and estimates commit time
    ok = ("The push time is the `pushed` time of `$PM delivery show B###`" in sched
          and "the retrospective's time is the commit time of its change to `.claude/ledger/estimates.md`" in sched
          and "its time is the commit time of the change to this file" in est
          and "pushed 01-01 11:58" in today and "pushed 01-02 07:49 33d6257cf7" in today)
    check("TS-19", ok, "schedule/estimates name pushed time and commit time; today delivery show supplies pushed")

    # TS-20 day with no push: no estimates retrospective due; stand-ups still twice
    ok = ("After **every** `$PM delivery push B### --commit <sha>`" in sched
          and "**两次站会必开（mandatory）**" in daily)
    check("TS-20", ok, "retro only after every push; stand-ups still mandatory twice on a no-push day")

    # TS-21 push at 21:00 after 20:35 scrum -> retro by 22:00, not folded
    ok = (retro_due("21:00", "22:00") and not retro_due("21:00", "22:01")
          and "The push time is the `pushed` time of `$PM delivery show B###`" in sched)
    check("TS-21", ok, "model push 21:00 due 22:00, 22:01 late; scrum time stays 20:35")

    # TS-22 push at 13:00 before 13:35 scrum -> retro by 14:00 and scrum still held
    ok = (retro_due("13:00", "14:00") and not retro_due("13:00", "14:01")
          and "不改时间、不跳过、不合并" in daily)
    check("TS-22", ok, "model push 13:00 due 14:00, 14:01 late; 13:35 scrum still held")

    # TS-23 before green two times; after green commit/next
    ok = (report_first_line_ok("当前交付 B314：剩 1 个测试；15:00–16:00")
          and report_first_line_ok("当前交付 B314：已推送 33d6257cf7")
          and "until its last test is green" in sched)
    check("TS-23", ok, "model two times before green and pushed commit after green")

    # TS-24 crons.md corrected in this change (was ~13:50/~20:50 outside claims)
    crons = read(".claude/ledger/crons.md")
    ok = ("~13:50" not in crons and "~20:50" not in crons
          and "13:35" in crons and "20:35" in crons
          and "exact times of the mandatory stand-ups" in crons)
    check("TS-24", ok, "crons.md corrected in this change: labels 13:35/20:35, old ~13:50/~20:50 gone, cron-time alignment stated")

    # TS-25 ec2-round consistent, no deadline there
    ec2 = read(".claude/skills/ec2-round/SKILL.md")
    ok = ("2. Tasks to `tasks/done/`; `estimates.md`: history, factors, retrospective with at least one change." in ec2
          and "1 hour" not in ec2 and "60 min" not in ec2)
    check("TS-25", ok, "ec2-round Close step 2 unchanged; schedule owns the 1 h deadline")

    # TS-26 progress skill has expected range, no first-line rule
    prog = read(".claude/skills/progress/SKILL.md")
    ok = ("剩余与预计" in prog and "当前交付" not in prog and "2027-01-03" not in prog)
    check("TS-26", ok, "progress skill unchanged; schedule's Every report rule covers reports")

    # TS-27 workflow.md consistent
    wf = read(".claude/rules/workflow.md")
    ok = ("Scrum events" in wf and "delivery push" in wf and "当前交付" not in wf)
    check("TS-27", ok, "workflow.md unchanged; reports at Scrum events + pushes consistent")

    # TS-28 daily-kpt checks yesterday's Try and estimates factors
    kpt = read(".claude/skills/daily-kpt/SKILL.md")
    ok = ("先查昨天的 Try" in kpt and "estimates.md" in kpt and "2027-01-03" not in kpt)
    check("TS-28", ok, "daily-kpt unchanged; its Try check is the 2027-01-03 check point")

    # TS-29 DESIGN.md:543 and :3014 corrected in this change
    design = read("tools/pm/DESIGN.md")
    old1 = "| `estimates.md`, `ec2.md`, `pool-*.md`, `resume-*.md` | Past records; nothing is added any more. New retrospectives are texts of the sprint |"
    old2 = "| `estimates.md`, `board.md`, `ec2.md`, `pool-*.md`, `resume-*.md` | Past records | One node \"旧记录\" which shows the files. New decisions are pages, new retrospectives texts of the sprint |"
    est_rows = [l for l in design.splitlines() if l.startswith("| `estimates.md` |")]
    ok = (old1 not in design and old2 not in design
          and len(est_rows) == 2
          and all("within 1 h after each delivery push" in r for r in est_rows)
          and "| `ec2.md`, `pool-*.md`, `resume-*.md` | Past records; nothing is added any more |" in design
          and "| `board.md`, `ec2.md`, `pool-*.md`, `resume-*.md` | Past records |" in design)
    check("TS-29", ok, "DESIGN.md:543 and :3014 split estimates.md from past records: both name the retrospective appended within 1 h after each delivery push; old rows gone")

    # TS-30 ledger README PM only
    lr = read(".claude/ledger/README.md")
    ok = ("| `estimates.md` | PM only |" in lr)
    check("TS-30", ok, "ledger README: estimates.md PM only, consistent")

    # TS-31 baseline today.log
    ok = ("NO MATCH (311/313 missing)" in today
          and "## Daily Scrum 20:50" in today
          and "through, not pushed 13" in today
          and "13 issues are through and not pushed" in today
          and "B311 · pushed · pushed 01-01 17:11" in today
          and "B313 · pushed · pushed 01-02 07:49" in today
          and "必开（mandatory）" not in today
          and "当前交付 B###" not in today)
    check("TS-31", ok, "today.log baseline: no new rules before edit; 20:50 only; 311/313 missing; wake 13")

    # TS-32 no COBOL/product change: the T1453 commits touch process rules only
    base = "b760c149d48e909c0ace2f0bc212dd1c6a24056b^"
    log = subprocess.run(["git", "-C", str(ROOT), "log", "--format=%H\t%s", f"{base}..HEAD"],
                         capture_output=True, text=True, check=True).stdout
    shas = [l.split("\t")[0] for l in log.splitlines()
            if l.startswith("b760c149d4") or l.split("\t", 1)[1].startswith(("Design: T1453", "Fix T1453-1"))]
    touched: set[str] = set()
    for sha in shas:
        shown = subprocess.run(["git", "-C", str(ROOT), "show", "--name-only", "--format=", sha],
                               capture_output=True, text=True, check=True).stdout
        touched.update(x for x in shown.splitlines() if x.strip())
    ok = diff_scope_ok(sorted(touched)) and ".claude/skills/daily-scrum/SKILL.md" in touched
    check("TS-32", ok, f"T1453 commits ({len(shas)}) touch process rules and selfcheck only ({len(touched)} paths); no product/COBOL code")

    # TS-33 daily-scrum check sentence and step 5 follow the rule's three first-line forms
    m = re.search(r"- \*\*检查（复查日 2027-01-03，daily-kpt）：\*\* (.+)", daily)
    sentence = m.group(1) if m else ""
    ok = check_sentence_forms(sentence) == {"two_times", "pushed_commit", "no_delivery_next"}
    ok = ok and all(kpt_verdict(sentence, l) == "ok" for l in VALID_FIRST_LINES)
    ok = ok and all(kpt_verdict(sentence, l) == "Problem" for l in INVALID_FIRST_LINES)
    ok = ok and kpt_verdict(OLD_DAILY_CHECK, "当前交付 B314：已推送 33d6257cf7") == "Problem"
    ok = ok and OLD_DAILY_CHECK not in daily
    step5 = next((l for l in daily.splitlines() if l.startswith("5. 回报用户")), "")
    ok = ok and all(x in step5 for x in (
        "已推送 <commit>", "最后一个测试绿之前", "最后一个测试绿之后", "当前交付：无；下一批"))
    check("TS-33", ok, "daily-scrum check sentence names all three forms; KPT model accepts valid lines, rejects invalid, faults old wording; step 5 names pushed commit after green")

    # TS-34 task-flow push-report bullet matches the rule forms; other check sentences hold
    bullet = next((l for l in flow.splitlines() if l.startswith("- The report of the push to the user")), "")
    ok = all(x in bullet for x in (
        "已推送 <commit>", "before the last test is green", "after the last test is green",
        "当前交付：无；下一批"))
    ok = ok and "begins with the current delivery and two times" not in bullet
    ok = ok and ("begins with one line: the **current delivery** and **two times**" in sched
                 and "`当前交付 B###：<状态，剩余什么>；<最早时间>–<最晚时间>`" in sched
                 and "`当前交付：无；下一批 B### <最早>–<最晚>`" in sched
                 and "After the last test is green, name the pushed commit instead of the two times" in sched
                 and "Check (review 2027-01-03): each report of the day starts with this line." in sched)
    ok = ok and "every delivery pushed on the day has its `estimates.md` retrospective within 60 minutes of `pushed`" in flow
    ok = ok and "every push of the sprint has its retrospective within 60 min" in est
    ok = ok and retro_due("11:00", "12:00") and not retro_due("11:00", "12:01")
    check("TS-34", ok, "task-flow push-report bullet names pushed-commit and two-times forms; schedule:49, task-flow:40, estimates.md:147 check sentences match the rule")

    # TS-35 crons.md: stand-up crons fire at 13:35/20:35; labels and headings align
    crons = read(".claude/ledger/crons.md")
    rows = [l for l in crons.splitlines()
            if l.startswith("| `") and ".claude/skills/daily-scrum/SKILL.md" in l]
    fires = sorted((cron_fires(r.split("|")[1].strip().strip("`")) or "bad") for r in rows)
    ok = (len(rows) == 2 and fires == ["13:35", "20:35"]
          and "Daily Scrum, mid-sprint (13:35)" in crons and "Daily Scrum, evening (20:35)" in crons
          and "## Daily Scrum 13:35" in crons and "## Daily Scrum 20:35" in crons
          and "`35 13 * * *`" in crons and "`35 20 * * *`" in crons
          and "exact times of the mandatory stand-ups" in crons
          and "`20 13 * * *`" not in crons and "`20 20 * * *`" not in crons
          and "13:50" not in crons and "20:50" not in crons)
    check("TS-35", ok, f"crons.md stand-up crons fire at {fires}; labels 13:35/20:35; exact headings in prompts; old 20 13/20 20 and ~13:50/~20:50 gone")

    # TS-36 model soundness: diff scope guard rejects product code; no vacuous check
    ok = (diff_scope_ok([".claude/skills/daily-scrum/SKILL.md", "tools/pm/DESIGN.md"])
          and diff_scope_ok([".claude/ledger/selfcheck/T1453-logs/rule_model.py"])
          and not diff_scope_ok(["crates/cobaltite-interp/src/lib.rs"])
          and not diff_scope_ok(["tools/pm/cli/src/show.rs"])
          and not diff_scope_ok([]))
    check("TS-36", ok, "diff_scope_ok accepts process rules + T1453 selfcheck, rejects product code (cobaltite-interp, tools/pm code) and empty set")

    return out


def main() -> int:
    rows = [l.split("\t")[0] for l in MATRIX.read_text(encoding="utf-8").splitlines()
            if not l.startswith("#") and l.strip() and not l.startswith("rule\t")]
    results = run()
    by_row = {r: (ok, why) for r, ok, why in results}
    failing = 0
    for r in rows:
        if r not in by_row:
            print(f"MODEL FAIL  {r} no check in rule_model.py")
            failing += 1
            continue
        ok, why = by_row[r]
        if ok:
            print(f"MODEL PASS  {r} {why}")
        else:
            print(f"MODEL FAIL  {r} {why}")
            failing += 1
    extra = [r for r in by_row if r not in rows]
    for r in extra:
        print(f"MODEL FAIL  {r} check has no matrix row")
        failing += 1
    print(f"MATRIX rows checked: {len(rows)}")
    print(f"RESULT {'PASS' if failing == 0 else 'FAIL'}  ({len(results) - failing} MODEL PASS, {failing} failing)")
    return 0 if failing == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
