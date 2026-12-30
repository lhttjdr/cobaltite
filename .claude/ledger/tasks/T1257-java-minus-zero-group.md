---
id: T1257
title: "Java, Micro Focus: a zero with a minus sign from the VALUE of its group loses the sign"
short: "Java：组的初值带负零时丢掉负号"
state: review
priority: high
size: S
estimate_h: 3
depends: [T0614]
claims: []
batch: 304
branch: t1257-code
worktree: koopa-rs-t1257-code
actual_min: 70
progress: 70
commits: [e4c661a90, 99ec5466e, 0fe593559]
updated: 2026-12-30 22:47
---

## Brief

On main with plain --dialect MF: Java shows '    0' where run stops at UAR022 (row HIT-199, defect). Which readers of such bytes in Java do the same (MOVE, DISPLAY, compare, by group, REDEFINES, file)?

## Time

- 2026-12-30 22:47 → (open) java-engineer
- 2026-12-30 18:12 → 18:39 task-investigator (T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 18:40 → 2026-12-30 19:26 feasibility-checker (from the first trial; check and design of T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 19:29 → 2026-12-30 20:00 feasibility-checker (round 2 of T1257, T1258, T1227 in one session)
- 2026-12-30 20:03 → 2026-12-30 21:13 java-engineer (70 min, code of T1257, then T1258, in one session)

## Log

- 2026-12-30 18:39: study: two roots. assigned.rs:122 (field by its value loses the sign; also `000000+` for `000000-` without an edited item) and areas.rs:301 (group with an unused REDEFINES in it loses a VALUE that is no number, MF, IBM, GC). Not cured by 302/303. 1 h, one slice with T1258. Decision D1. studies/T1257.md, selfcheck/T1257-points.md, T1257-matrix.tsv.
- 2026-12-30 19:24: study passed (section 9). Design: design/shared-storage.md "Java: which numbers need the bytes of their VALUE", SHS-141 to 145, HIT-200 to 204; programs selfcheck/T1257-programs.txt, results of today selfcheck/T1257-logs. Two commits, the lost data first. For the code: the lines `told` and `control` of selfcheck/T1257-design.tsv.
- 2026-12-30 20:00: round 2: P12 to P14: third case, a redefinition longer than the first description (SHS-146 to 150), found and bounded by 747 programs x 3 dialects, no fourth; three commits for the code, 1.5 h.
- 2026-12-30 20:44: code, cases, tables, design, guide (en, zh, ja) written; three commits e4c661a90, 99ec5466e, 0fe593559 on edba63e37, the lost data first. Nothing of the new code has run. Here: docs tests ok (design_cases 5, docs_contents 3, manual_pages 3), precheck commit and text ok, all 55 new cases by `run` of the binary of main as they have it but the two which have to differ (selfcheck/T1257-logs/cases-by-run.log). Two points for the review: the exception for spaces asks for the value of run.data-without-value (DEFAULTBYTE"0" at level 01: page and run X"00", Java of main spaces), and holds for level 77 too.
- 2026-12-30 21:13: compiled in the pool on 61760c673, no warning: runtime, java, cli with their tests (selfcheck/T1257-logs/compile.log). Handed over to the review by reading; no test has run.
- 2026-12-30 21:20: PAUSED in the correction of review round 1 (P15 to P17, B1; T1258 P18). Studied, nothing changed yet: worktree clean at 0258b820a (the join is in), no pool run under way, tests never run.
  - P15, P16, areas.rs declare_area: take the storage behind `end` always; then, for a record of data (no parent, no file, not reached), put `first_value.byte(|b| b)` there if the rule is one byte. Not over a VALUE of the longer description: GC+MF, GC+RM and RM take one (tried: run has zz, Java of main spaces), so leave out `all_occurrences(i, 0)` of each item with a VALUE whose record has the same `first_of`.
  - Test behind_the_first_description: DEFAULTBYTE 0, 64 (X"4040") and 65, level 77, GC+MF by with_rules and Rules::load(["GC","GC+MF"]), and GC+MF with VALUE zz behind, as run. RM is not translated (SIGN"EBCDIC"), GC+ACU refuses DISPLAY. SHS-150, design/shared-storage.md and the guide say it by the value of the rule.
  - P17: the guide (en, zh, ja) names who is affected for each of the three cases. B1: HIT-204 cites Enterprise COBOL 6.4 Language Reference p. 240 and Programming Guide p. 53 (zone C positive, D negative; read).
  - Then: controls.patch and T1257-code.tsv to the new condition, one commit for each task, compile and `selfcheck/T1257-logs/pool.sh tests`, submit both. Scratch: ~/.cobaltite/scratch-1230/T1257 (its scripts still name the old folder in /tmp).

- 2026-12-30 23:04: correction after code review round 1 in fd3a8495b: default byte of the rule (DEFAULTBYTE 0/64/65, GC+MF) behind a record of data, bytes of a VALUE in the same storage stay, guide names who is affected for the three cases (en, zh, ja), HIT-204 cites Enterprise COBOL 6.4 Language Reference p. 240 and Programming Guide p. 53; T1258 in c346b8d95. Pool tests started; controls.patch and T1257-code.tsv updated; matrices got the missing dimensions (value of run.data-without-value for T1257, RECORD CONTAINS range for T1258).

## Result

The base edba63e37 has isAlphanumeric twice in CobolSql.java, so no Java program of this branch compiles: 88eeb9a61 of t1227-calls takes one out. Before the run: `git -C /home/demo/Workspaces/koopa-rs-t1257-code cherry-pick 88eeb9a61`, or join the branches. pool.sh says so and does not start before.

Run, for T1257 and T1258 together, once the code review has passed:

```
/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1257-logs/pool.sh tests
/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1257-logs/pool.sh controls
/home/demo/Workspaces/koopa-rs/.claude/ledger/selfcheck/T1257-logs/pool.sh precheck
```

- `tests`: call_cases (shared_storage_cases), hitachi_cases, file_cases, the guides in data_cases and arithmetic_cases, all of cobaltite-runtime and cobaltite-java. Log: selfcheck/T1257-logs/tests.log, copied to T1258-logs.
- `controls`: one build of a copy (~/.cobaltite/scratch-moved/T1257) with controls.patch, 14 conditions behind MUT; each has to be red, but MUT=13 (RELEASE), which FILES-1313 decides: green means that the condition only says what holds anyway. Log: controls.log.
- `precheck` against edba63e37. Log: precheck.log.
- Both branches of this batch add blocks to docs/using/other-results.md: arithmetic_cases.rs::the_guide_on_other_results takes them by position. A merge has to keep the `_` of each.

Affected: only programs translated to Java again; docs/using/other-results.md, "The first value of a group in Java", old and new.
