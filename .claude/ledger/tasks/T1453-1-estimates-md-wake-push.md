---
id: T1453
title: "每日两次站会 + 每批推送后 1 小时内 estimates.md 回顾（含 wake 等 push 行）"
state: doing
priority:
size: S
estimate_h: 2
actual_min: 21
depends: []
claims: [.claude/ledger/estimates.md, .claude/skills/daily-scrum, .claude/skills/schedule, .claude/skills/task-flow]
progress: 40
kind: tool
phases: [design, code, test]
updated: 2027-01-02 12:21
started: 2027-01-02 09:26
commits: [579baebe3b, b760c149d48e909c0ace2f0bc212dd1c6a24056b, c2a4c66ec]
---

## Brief

KPT 2027-01-01 Try 3 (owner 沈砚/PM): 每日两次站会（13:35、20:35）必开，且每批交付推送后 1 小时内把 estimates.md 回顾写好（含 wake 的等 push 行）；把两条写进 .claude/skills/schedule 与 daily-scrum、task-flow 的 section（推送后必做的步骤），并让 wake 显示等 push 的条目为到期提醒；checkpoint: sprint 01-02 有 13:35/20:35 两条站会记录、每批推送后 1 小时内有 estimates 回顾、给用户的报告 2/2 以当前交付+两个时间开头；review 2027-01-03 by the coach.

## Result

Design on main: b760c149d (round 1) + 579baebe3b (round 2, fixes the return of yan-ming).

Rules (the design is the text in the claimed files):
- .claude/skills/daily-scrum/SKILL.md: mandatory two stand-ups per sprint (13:35 and 20:35, not moved/skipped/merged; missed one in Problem and held late); exact headings `## Daily Scrum 13:35` / `## Daily Scrum 20:35`; line 8 reports at the two scrum events, KPT and each delivery push (stale 30-minute report removed); step 5 (line 21) first line per skill schedule: before the last test is green, current delivery + two times (`当前交付 B###：<状态，剩余什么>；<最早时间>–<最晚时间>`; no open delivery: `当前交付：无；下一批 <B###> <最早>–<最晚>`); after it, pushed commit (`当前交付 B###：已推送 <commit>`) or next delivery. Check sentence (line 28) reworded to the same rule (all three forms, scoped before/after green), closing "标题缺失或首行不符，记 Problem".
- .claude/skills/schedule/SKILL.md: "After a batch: within 1 h of the push (mandatory)" — every push gets History rows + `## Retrospective of batch <N> (<YYYY-MM-DD HH:MM>)` + recomputed factor/throughput tables in .claude/ledger/estimates.md; push time = `pushed` in `pm delivery show B###`, retro time = commit time of the estimates.md change; each push own retro; check 2027-01-03. "Every report to the user: current delivery and two times" section. Wake: summary line `through, not pushed N` with N > 0 is a due reminder (and its `! ...` warning above 5), push at once, retro within 1 h after push; row added to Wake table.
- .claude/skills/task-flow/SKILL.md: "After the push: mandatory steps within 1 h (2027-01-02)" under End; push-report bullet (line 38) names the pushed-commit form after green and two times before it; check line 40.
- .claude/ledger/estimates.md: Retrospectives section carries the mandatory 1 h rule, pushed/commit time, each push, check 2027-01-03.
- .claude/ledger/crons.md rows 8-9 (round 2): cron minutes moved to `35 13 * * *` / `35 20 * * *` (fire 13:35/20:35), labels 13:35/20:35, prompts write exact headings `## Daily Scrum 13:35` / `## Daily Scrum 20:35`; note states the crons fire at the exact mandatory stand-up times; old ~13:50/~20:50 and `20 13`/`20 20` gone.
- tools/pm/DESIGN.md:543-544 and :3015-3016 (round 2): estimates.md split from past records — kept by hand, retrospective appended within 1 h after each delivery push; ec2.md/pool-*.md/resume-*.md and board.md remain past records.

No wake code change: tools/pm shows `through, not pushed N` (tools/pm/cli/src/show.rs:545) and the >5 warning (tools/pm/core/src/wake.rs:74-79); schedule maps it as due reminder (tools/pm code unchanged). Old .claude/ledger/wake.py has no waiting-push line and is retired by T1430 (reviewer note 5).

Verification (round 2, fresh logs):
- selfcheck/T1453-matrix.tsv: 36 rows (added dimensions C1 check sentence x valid first-line forms, D1 diff scope, T1 corrected told places; rows TS-33..TS-36 added; TS-15, TS-18, TS-24, TS-29, TS-32 rewritten).
- rule-against-rows.log: 36/36 MODEL PASS, 0 failing (TS-18/TS-33 model the check sentence via kpt_verdict: old wording faults a compliant push report, new accepts two times, pushed commit and no-delivery+next; TS-32 real diff-scope check over the T1453 commits; TS-34 schedule:49/task-flow:40/estimates.md:147 hold).
- control.log: 42/42 CONTROL PASS (C1-C5 unchanged; added C6 check-sentence forms vs KPT verdict, C7 diff-scope guard, C8 cron minutes).
- told2.log: post-edit grep (old labels/cron lines exit 1; remaining "Past records" rows only ec2/pool/resume/board; 30-min report only pm-methods:98).
- today.log baseline before edit: sprint 2027-01-01 has only `## Daily Scrum 20:50`, estimates.md stops at batch 310 and lacks 311/313, B310 pushed 11:58, B311 17:11, B313 07:49, wake through, not pushed 13 + warning. No product code, no COBOL/run/compiled/Java/check/lint/graph change, no build.

Public surface: none
- reason: process rules in .claude/skills, .claude/ledger/estimates.md, .claude/ledger/crons.md and tools/pm/DESIGN.md text only; no code, message, UCA code, docs or design/interfaces.tsv surface changed.

Affected: none — no program, command or product result changes; PM process rules only.

Open:
- selfcheck/T1453-points.md absent (reviewer point 4: recorded, not a fault); no P# points to answer.
- .claude/skills/pm-methods/SKILL.md:98 still says "report every 30" (outside the task; PM cleanup note).

---

### Code step T1453-2 (author lin-zhou, 2027-01-02): verification on main tip 06146f5d77
Text-only; no product code, no build. Design commits b760c149d + 579baebe3b carry the rule text and are unmodified (git diff 579baebe3b..HEAD empty for all six files, worktree clean).

Verified on main (present and mutually consistent):
- .claude/skills/daily-scrum/SKILL.md: lines 3/8/9 mandatory two stand-ups per sprint at 13:35 and 20:35 (not moved/skipped/merged; missed one in Problem and held late); line 19 exact headings `## Daily Scrum 13:35` / `## Daily Scrum 20:35`; step 5 (line 21) first line per skill schedule (two times before last test green, pushed commit after green, no delivery + next); check sentence (line 28) names all three forms scoped before/after green and closes "标题缺失或首行不符，记 Problem"; stale 30-minute report absent (line 8 matches workflow.md).
- .claude/skills/schedule/SKILL.md: line 33 "After a batch: within 1 h of the push (mandatory)"; lines 37-39 History rows + `## Retrospective of batch <N> (<YYYY-MM-DD HH:MM>)` + recomputed factor/throughput tables, pushed time = `pushed` in `pm delivery show B###`, retro time = commit time of estimates.md change, each push own retrospective, check 2027-01-03; lines 43-49 "Every report to the user: current delivery and two times" first-line rule; line 55 and Wake table row 59: `through, not pushed N` with N>0 is a due reminder (with its `! ...` warning above 5): push at once, retro within 1 h after push.
- .claude/skills/task-flow/SKILL.md: line 35 "After the push: mandatory steps within 1 h (2027-01-02)"; line 37 retro step; line 38 push-report bullet names the pushed-commit form after green and two times before it; line 39 wake due reminder; line 40 check 2027-01-03.
- .claude/ledger/estimates.md: line 145 `## Retrospectives`, line 147 mandatory 1 h rule (pushed vs commit time, each push, check 2027-01-03).
- .claude/ledger/crons.md rows 8-9: `35 13 * * *` and `35 20 * * *`, labels 13:35/20:35, prompts write exact headings `## Daily Scrum 13:35` / `## Daily Scrum 20:35`; alignment note states the crons fire at the exact mandatory stand-up times; old `20 13`/`20 20` and ~13:50/~20:50 gone.
- tools/pm/DESIGN.md:543-544 and :3015-3016: estimates.md split from past records — kept by hand, retrospective appended within 1 h after each delivery push; ec2.md/pool-*.md/resume-*.md and board.md remain past records.

Regression rerun on main 06146f5d77, fresh raw logs selfcheck/T1453-logs/code-rule-model.log and selfcheck/T1453-logs/code-controls.log:
- rule_model.py over selfcheck/T1453-matrix.tsv: 36/36 MODEL PASS, 0 failing, RESULT PASS (exit 0).
- controls.py: 42/42 CONTROL PASS, 0 failing, RESULT PASS (exit 0).

Files edited in this code step: none (no factual fix needed; .claude/skills/schedule and T1452's set not touched). Only two untracked log files added under .claude/ledger/selfcheck/T1453-logs/.

Tests: python3 .claude/ledger/selfcheck/T1453-logs/rule_model.py -> 36/36; python3 .claude/ledger/selfcheck/T1453-logs/controls.py -> 42/42; no build.
Docs: none beyond design commits already on main.
Affected: none — no program, command or product result changes; PM process rules only.

Public surface: none
- reason: process-rule text verification only; no code, message, code list or docs surface changed.

Open:
- selfcheck/T1453-points.md absent (recorded by design; no P# points to answer).
- .claude/skills/pm-methods/SKILL.md:98 still says "report every 30" (outside claims; PM cleanup note).

---

### Test step T1453-3 (author lin-zhou, 2027-01-02): verification on main tip bd5b54527c
Text-only process rules; no product code, no cargo tests or build (no COBOL/run/compiled/Java/check/lint/graph change). The six designed files are unchanged since 579baebe3b (git diff 579baebe3b..HEAD empty; worktree clean for them).

Regression rerun on the current tree (raw logs .claude/ledger/selfcheck/T1453-logs/test-rule-model.log, test-controls.log):
- rule_model.py over selfcheck/T1453-matrix.tsv: 36/36 MODEL PASS, 0 failing, RESULT PASS (exit 0) — rows TS-01..TS-36.
- controls.py: 42/42 CONTROL PASS, 0 failing, RESULT PASS (exit 0) — C1..C8.

KPT 2027-01-01 Try 3 checkpoint, state at 2027-01-02 12:16 JST (raw logs test-checkpoint.log, test-live.log):
- Rules and mechanisms live on main: daily-scrum mandatory 13:35/20:35 (headings `## Daily Scrum 13:35`/`20:35`, missed one in Problem + held late) and first-line report rule; schedule/task-flow/estimates.md retrospective within 1 h after each delivery push (pushed vs estimates.md commit time, each push own retro, check 2027-01-03); crons.md rows 8-9 `35 13 * * *`/`35 20 * * *` fire 13:35/20:35; wake output shows `through, not pushed 13` with the `! 13 issues are through and not pushed` warning, mapped as due reminder by schedule:55,59. pm-methods:98 is fixed on main 06146f5d77 ("reports to the user at each Daily Scrum, the KPT and each delivery push (workflow.md)") — earlier open note closed.
- Sprint 2027-01-02 (09:00 to 01-03 09:00) at 12:16: `.claude/ledger/sprints/2027-01-02.md` not yet written (first stand-up 13:35 and second 20:35 due later today) — two stand-up records 0/2 pending the scheduled times; no push in sprint 01-02 yet (B313 01-02 07:49, before the 09:00 sprint start; B314 open, hard stop 13:38; B315 does not exist; B311 01-01 17:11) — retro-within-1h 0/0 pushes so far, estimates.md ends at batch 310 (01-01 11:57); 311+313 not yet recorded (no retrospective yet; pre-rule; KPT window 0/2); no report to the user yet in sprint 01-02 — 2/2 first-line reports due at 13:35 and 20:35. The timed checkpoint is a live observation over the rest of sprint 01-02, reviewed 2027-01-03 by the coach.

Tests: python3 -I .claude/ledger/selfcheck/T1453-logs/rule_model.py -> 36/36 MODEL PASS; controls.py -> 42/42 CONTROL PASS; no cargo tests (text-only).
Docs: none beyond design commits b760c149d + 579baebe3b already on main.
Affected: none — no program, command or product result changes; PM process rules only.

Public surface: none
- reason: process-rule text verification only; no code, message, code list or docs surface changed.

Open:
- none for text (all designed lines verified on main; pm-methods:98 fixed by PM; selfcheck/T1453-points.md absent recorded, no P# points to answer).
- Timed checkpoint items (13:35/20:35 stand-up records, per-push estimates.md retrospective within 1 h, 2/2 first-line reports) remain open for observation in the rest of sprint 01-02 and the 2027-01-03 coach review.

## Where it stands

Done: Result v5 fixes checkpoint sentence (no push in sprint 01-02 yet, B313 01-02 07:49 before 09:00 sprint start; estimates.md ends at batch 310 2027-01-01 11:57, 311+313 not yet recorded); test-checkpoint.log regenerated without head -7 cut (all 9 headings + real file end); on main bd5b54527c text-only.
Not done: none for text; no cargo tests/build (text-only).
Next: commit ledger files on main, pm submit T1453-2 for review round 2.
Blocked: none.

## Log

- 2027-01-02 12:00 zhang-heng: b760c149d design on main: daily-scrum mandatory 13:35/20:35 + first line; schedule/task-flow/estimates.md 1 h retro after every push; wake through-not-pushed due reminder; matrix 32, model 32/32, controls 26/26
- 2027-01-02 12:00 zhang-heng: Submitted: b760c149d design: rules in daily-scrum/schedule/task-flow/estimates.md; matrix 32 rows; rule-against-rows 32/32; controls 26/26; submit --try clean
- 2027-01-02 12:08 zhang-heng: 579baebe3b round-1 fixes: daily-scrum:28/:21 check+step5 match schedule first-line rule (modeled TS-18/TS-33), task-flow:38 pushed-commit form; crons.md 35 13/35 20 13:35/20:35; DESIGN.md:543-544/:3015-3016 estimates.md within 1 h; matrix 36, model 36/36, controls 42/42
- 2027-01-02 12:09 zhang-heng: Submitted: 579baebe3b round-2 fixes: daily-scrum check sentence + task-flow push bullet match schedule first-line rule (TS-18/33 modeled, old wording faulted); crons.md 35 13/35 20 13:35/20:35 + note; DESIGN.md:543-544/:3015-3016 estimates.md within 1 h; matrix 36, rule-against-rows 36/36, controls 42/42, told2.log
- 2027-01-02 12:10 yan-ming: Round 2 review 579baebe3b: all 3 round-1 points hold (daily-scrum:21/:28 + task-flow:38 match schedule:49 first-line rule, TS-18/TS-33 kpt_verdict; crons.md rows 8-9 35 13/35 20 fire 13:35/20:35 + alignment note; DESIGN.md:543-544 and :3015-3016 split estimates.md). Re-ran rule_model.py 36/36 and controls.py 42/42; told2.log clean; stale 30-min sentence in daily-scrum:8 removed. Outside the task note: crons.md KPT row `20 8` fires 08:20 but is labelled ~08:35 (pre-existing, not T1453). Passing.
- 2027-01-02 12:12 lin-zhou: code verify on main 06146f5d77: all 6 files match design (diff 579baebe3b..HEAD empty); rule_model 36/36 + controls 42/42 PASS (code-rule-model.log/code-controls.log); no edit needed
- 2027-01-02 12:13 lin-zhou: Submitted: code verification on main 06146f5d77: all 6 designed files present/consistent (diff 579baebe3b..HEAD empty, no edit); rule_model.py 36/36 MODEL PASS, controls.py 42/42 CONTROL PASS; logs selfcheck/T1453-logs/code-rule-model.log + code-controls.log; selfcheck/T1453-code.tsv written; Result v3
- 2027-01-02 12:14 meng-zhen: Review round 1 on main 06146f5d77: six files present/consistent (daily-scrum:8,9,19,21,28; schedule:33,37-49,55,59; task-flow:35-40; estimates.md:145-147; crons.md rows 8-9 + note; DESIGN.md:543-544,3015-3016), diff 579baebe3b..HEAD empty; rule_model.py 36/36, controls.py 42/42 PASS; wake.rs/show.rs citations valid; no stale 30-min/13:50/20:50/20 13 lines
- 2027-01-02 12:16 lin-zhou: test verify on main bd5b54527c: rule_model 36/36 + controls 42/42 PASS (test-rule-model.log/test-controls.log); checkpoint 01-02 12:16 logged (rules/crons/wake live, pm-methods:98 fixed; stand-ups 0/2, pushes 0 today, reports 0/0 due 13:35/20:35); committed c2a4c66ec
- 2027-01-02 12:16 lin-zhou: Submitted: c2a4c66ec; rule_model.py 36/36 MODEL PASS, controls.py 42/42 CONTROL PASS; logs selfcheck/T1453-logs/test-rule-model.log, test-controls.log, test-checkpoint.log, test-live.log; Result v4 T1453-3 section
- 2027-01-02 12:21 lin-zhou: Round 2 fix: Result v5 corrects checkpoint sentence (no push in sprint 01-02 yet, B313 01-02 07:49 before 09:00 start; estimates.md ends at batch 310 01-01 11:57, 311+313 not yet recorded); test-checkpoint.log regenerated with all 9 headings and real file end

## Time

- 2027-01-02 11:53 → 2027-01-02 12:00 zhang-heng (7 min)
- 2027-01-02 12:01 → 2027-01-02 12:02 yan-ming (2 min)
- 2027-01-02 12:03 → 2027-01-02 12:09 zhang-heng (6 min)
- 2027-01-02 12:09 → 2027-01-02 12:10 yan-ming (1 min)
- 2027-01-02 12:12 → 2027-01-02 12:13 lin-zhou (1 min)
- 2027-01-02 12:13 → 2027-01-02 12:14 meng-zhen (1 min)
- 2027-01-02 12:15 → 2027-01-02 12:16 lin-zhou (2 min)
- 2027-01-02 12:17 → 2027-01-02 12:18 he-zhi (1 min)
