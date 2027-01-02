#!/usr/bin/env python3
"""Write selfcheck/T1453-matrix.tsv for T1453 (process rules: two stand-ups,
estimates.md retrospective within 1 h after each push, wake due reminder,
report first line = current delivery + two times, verification 2027-01-03)."""
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[4]
OUT = ROOT / ".claude/ledger/selfcheck/T1453-matrix.tsv"

HEADER = [
    "# dimensions (round 2 adds C1 check sentences measured against the valid first-line forms, D1 diff scope, and T1 corrected told places): rule (S1 stand-up 13:35, S2 stand-up 20:35, E1 estimates.md retrospective <=1 h after each push, W1 wake through-not-pushed line as due reminder, F1 report first line = current delivery + two times, C1 check sentence agrees with the valid first-line forms, V1 verification checklist + review date 2027-01-03, T1 told places crons.md/DESIGN.md corrected, D1 diff scope) | trigger/state | where (file:section; other places reading the same rule) | way (model on the files at this commit / read today / live probe today) | answer (row id)",
    "rule\ttrigger_state\twhere\tway\tanswer",
]

ROWS = [
    ("TS-01", "S1,S2", "normal sprint day: both stand-ups held, 13:35 and 20:35, two headings in sprints/<date>.md",
     "daily-scrum: mandatory paragraph, step 3, check line", "model on files + live probe sprints/2027-01-01.md (today only 20:50)", "TS-01"),
    ("TS-02", "S1,S2", "missed stand-up: not skipped, merged or moved; written in Problem and held late",
     "daily-scrum: mandatory paragraph", "model on files", "TS-02"),
    ("TS-03", "S1,S2", "exact heading form `## Daily Scrum 13:35` / `## Daily Scrum 20:35`",
     "daily-scrum step 3; live probe sprints/2027-01-01.md has `## Daily Scrum 20:50`", "model + live probe", "TS-03"),
    ("TS-04", "E1", "every delivery push: estimates.md retrospective within 60 min of pushed time",
     "schedule After a batch; task-flow After a push; estimates.md Retrospectives", "model + live probe B310/B311/B313 (311 and 313 missing in estimates.md today)", "TS-04"),
    ("TS-05", "E1", "two pushes in one day or within 1 h: each push its own retrospective within 1 h of its own pushed time",
     "schedule After a batch (every push)", "model + live probe B308 06:30, B309 07:50, B310 11:58, B311 17:11, B313 07:49", "TS-05"),
    ("TS-06", "E1", "push near a stand-up (13:35/20:35): stand-up time fixed; retro clock runs from push",
     "daily-scrum fixed times + schedule After a batch", "model", "TS-06"),
    ("TS-07", "W1", "through, not pushed > 0 (today 13): wake summary line and >5 warning shown; counts as due reminder to push, then retro within 1 h after push",
     "schedule Wake table; tools/pm/cli/src/show.rs:545; tools/pm/core/src/wake.rs:51-53,74-79; live pm wake today", "model + read + live probe", "TS-07"),
    ("TS-08", "W1", "through, not pushed 1..5: summary line shows N; `!` warning only above 5; any N>0 counts as due reminder",
     "schedule Wake table; wake.rs:74 (`self.through > 5`); show.rs:545 (always)", "read + model", "TS-08"),
    ("TS-09", "W1", "through, not pushed = 0: line shows 0, no reminder, no action",
     "show.rs:545; schedule Wake table", "model", "TS-09"),
    ("TS-10", "W1", "through, not pushed > 5: warning words `N issues are through and not pushed: no new study or design; open a delivery`",
     "wake.rs:74-79; schedule Wake row names it", "model + live probe", "TS-10"),
    ("TS-11", "W1", "no separate PUSH wake kind/line; wake summary line is the reminder; tools/pm unchanged (outside claims); old .claude/ledger/wake.py line never written, retired by T1430 (note in design/Result)",
     "wake.rs:213-217 KINDS 29 (no push); show.rs:545", "read + model", "TS-11"),
    ("TS-12", "E1", "batch task without actual time: History row records n/a or not summed; retro still written",
     "estimates.md Retrospectives; existing examples lines 141-143", "model + read", "TS-12"),
    ("TS-13", "E1", "factor and throughput tables recomputed in the retrospective",
     "estimates.md Retrospectives; tables lines 17-67", "model", "TS-13"),
    ("TS-14", "F1", "stand-up report first line: `当前交付 B###：<状态，剩余什么>；<最早>–<最晚>` (two times until last test green)",
     "daily-scrum step 5; schedule Every report to the user; task-flow After a push", "model", "TS-14"),
    ("TS-15", "F1", "stand-up, progress and push reports follow the first-line rule; the push report uses the pushed-commit form after green (task-flow bullet, daily-scrum step 5)",
     "schedule Every report to the user; task-flow After a push; progress skill not claimed", "model", "TS-15"),
    ("TS-16", "F1", "no open delivery between pushes: `当前交付：无；下一批 <B###> <最早>–<最晚>`",
     "schedule Every report to the user", "model", "TS-16"),
    ("TS-17", "F1", "after the current delivery is pushed: report names the next delivery in the same form (or none)",
     "schedule Every report to the user", "model", "TS-17"),
    ("TS-18", "V1,C1", "verification: checklist sentence in all four files matches the valid first-line forms (two times before green, pushed commit after, no delivery + next); review date 2027-01-03; KPT compares pushed time, retrospective commit time, headings, report first lines; old wording faults a compliant push report",
     "daily-scrum, schedule, task-flow, estimates.md", "model (check sentences modeled, not only the date)", "TS-18"),
    ("TS-19", "V1", "push time is `pushed` of `pm delivery show B###`; retrospective time is the commit time of the estimates.md change",
     "schedule After a batch; estimates.md rule; live delivery show probe", "model + live probe", "TS-19"),
    ("TS-20", "E1", "valid look-alike: day with no push has no estimates retrospective due; stand-ups still twice",
     "schedule After a batch (after every push); daily-scrum", "model", "TS-20"),
    ("TS-21", "E1", "valid look-alike: push at 21:00 after the 20:35 stand-up -> retro by 22:00, not folded into the scrum",
     "schedule After a batch; daily-scrum fixed times", "model", "TS-21"),
    ("TS-22", "E1,W1", "valid look-alike: push at 13:00 before the 13:35 stand-up -> retro by 14:00 and the 13:35 stand-up still held",
     "schedule After a batch; daily-scrum", "model", "TS-22"),
    ("TS-23", "F1", "first line before the last test green carries two times; after the green test it names the pushed commit or the next delivery",
     "schedule Every report to the user", "model", "TS-23"),
    ("TS-24", "told,T1", "told place corrected in this change: `.claude/ledger/crons.md` labels now 13:35/20:35; old ~13:50/~20:50 gone; cron-time alignment stated (PM widened claim)",
     ".claude/ledger/crons.md rows 8-9 and note", "model + read after edit", "TS-24"),
    ("TS-25", "told", "other place: ec2-round Close step 2 writes estimates.md history/factors/retro without a deadline; consistent, outside claims",
     ".claude/skills/ec2-round/SKILL.md:38", "read today", "TS-25"),
    ("TS-26", "told", "other place: progress skill has the expected-time range but no first-line format; covered by schedule rule, outside claims",
     ".claude/skills/progress/SKILL.md:11", "read today", "TS-26"),
    ("TS-27", "told", "other place: workflow.md reports at Scrum events and delivery pushes; consistent, outside claims",
     ".claude/rules/workflow.md:6", "read today", "TS-27"),
    ("TS-28", "told", "other place: daily-kpt checks yesterday's Try and reads estimates.md factors; the 2027-01-03 check uses it; consistent, outside claims",
     ".claude/skills/daily-kpt/SKILL.md:10-19", "read today", "TS-28"),
    ("TS-29", "told,T1", "told place corrected in this change: tools/pm/DESIGN.md:543 and :3014 split estimates.md from past records; both say retrospective appended within 1 h after each delivery push; old rows gone (PM widened claim)",
     "tools/pm/DESIGN.md:543 and :3014", "model + read after edit", "TS-29"),
    ("TS-30", "told", "other place: ledger README says estimates.md is PM only; consistent",
     ".claude/ledger/README.md:15", "read today", "TS-30"),
    ("TS-31", "today", "baseline on main before edits: none of the four files has the mandatory/1 h/first-line rules; sprint 2027-01-01 has only 20:50; estimates.md stops at batch 310 and lacks 311/313; wake shows through, not pushed 13 and the >5 warning",
     "claimed files + sprints/2027-01-01.md + estimates.md + pm wake + pm delivery show", "live probe today (today.log)", "TS-31"),
    ("TS-32", "D1", "no COBOL/product behaviour changed: T1453 commits (Design: T1453 / Fix T1453-1) touch only process rules (daily-scrum, schedule, task-flow, estimates.md, crons.md, tools/pm/DESIGN.md) and T1453 selfcheck; run/compiled/Java/check/lint/graph/dialect tests do not apply",
     "git diff of the T1453 commits", "model (git)", "TS-32"),
    ("TS-33", "F1,C1", "daily-scrum check sentence and step 5 name all three valid first-line forms (two times before last test green, pushed commit after green, no delivery + next); KPT accepts a compliant push report `当前交付 B314：已推送 33d6257cf7`, rejects one/no time and bare none; old unconditional two-times wording faults the push report",
     "daily-scrum:28 check sentence and step 5 (line 21); schedule:49 rule", "model (check sentence forms + kpt_verdict)", "TS-33"),
    ("TS-34", "F1,C1", "task-flow push-report bullet names pushed commit after green and two times before it; schedule:49, task-flow:40, estimates.md:147 check sentences match the rule they measure",
     "task-flow:38 bullet, :40 check; schedule:49; estimates.md:147", "model", "TS-34"),
    ("TS-35", "S1,S2,T1", "crons.md stand-up crons fire at 13:35 and 20:35 (`35 13` / `35 20`), labels 13:35/20:35, prompts write exact headings `## Daily Scrum 13:35` / `## Daily Scrum 20:35`; old `20 13` / `20 20` (13:20/20:20) would not match",
     ".claude/ledger/crons.md rows 8-9 and alignment note", "model (cron_fires) + read", "TS-35"),
    ("TS-36", "D1", "model soundness: diff scope guard accepts process rules + T1453 selfcheck and rejects product code and empty set; the previous vacuous TS-32 predicate replaced",
     "rule_model.py diff_scope_ok + git", "model", "TS-36"),
]


def main() -> None:
    lines = list(HEADER)
    for row in ROWS:
        lines.append("\t".join(row))
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"wrote {OUT} rows {len(ROWS)} lines {len(lines)}")


if __name__ == "__main__":
    main()
