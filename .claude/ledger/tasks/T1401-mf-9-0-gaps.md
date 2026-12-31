---
id: T1401
title: "Micro Focus 9.0: what a valid program of this release meets here - refused, misread or told as not known at this release"
short: "Micro Focus 9.0：清点这一版的合法程序在这里会被拒绝或算错的地方"
state: running
priority: high
size: M
estimate_h: 3
actual_min: 34
progress: 100
updated: 2027-01-01 06:57
owner: task-investigator
depends: []
after: []
claims: []
kind: study
batch: -
phases: [study]
---

## Brief

- Release 9.0 (`MF:VC-9.0`, level 22) is the first target of Micro Focus work, before 2.3 (user 2027-01-01). What a program written for 2.3 U2 does differently at 9.0 is a second list of the result.
- From the pages of 9.0 (reference/micro-focus, release notes 2.3 to 9.0, "what's new", directives, reserved words): each language feature, directive and default which is new or changed between 2.3 U2 and 9.0; for each: run, compiled, Java, check today (tried with the binary, `--dialect MF:VC-9.0`), and the message.
- Result: a table in studies/T1401.md, sorted by consequence (wrong result, valid code refused, message untrue), with a proposal of tasks and their hours; what open tasks answer already.

## Log

- 2027-01-01 06:23 task-investigator: started; read brief, ledger rules, reference/README.md
- 2027-01-01 06:25 task-investigator: addition from the PM: 9.0 comes before 2.3; second list, what a program of 2.3 U2 does differently at 9.0 and whether the two dialects show it
- 2027-01-01 06:27 task-investigator: with main's binary (built 12-31 21:52) no program runs at MF:VC-9.0 without --rules: releases/MF.toml has no `checked` for VC-3.0 to VC-10.0; the six storage pages of 9.0 have the text of 11.0. Read: What's New 3.0 to 9.0 (amc VC90, in ~/.cobaltite/scratch-moved/T1401/pages), Significant Changes 3.0 to 9.0 (cumulative changes 12.0 PDF). Next: directive pages 2.3 U2 against 9.0, then trials
- 2027-01-01 06:37 task-investigator: about 110 small programs tried at VC-2.3-U2 and VC-9.0 --rules MF with main's binary (gen.py, run1.log in the scratch folder). Detached worktree koopa-rs-t1401 of batch310 at e438ac095a with a throwaway patch (9.0 storage marked as checked; three_ways runs the programs of the tests for MF at one release): in the pool, to see what else depends on the release
- 2027-01-01 06:57 task-investigator: corpus of the tests, 31,830 MF programs: 9.0 against 12.0 no other result, 129 refused by one of the two; 9.0 against 2.3 U2 62 other results, 562 refused by one. 31 programs at 9.0 without --rules, with the line in releases/MF.toml as a trial: compiled = run in all, Java = run but for functions of T0726 and __native. Worktree koopa-rs-t1401 and its folders in the pool removed, patch kept in the scratch folder. Study written, progress 100 (both lists, tasks, decisions)

## Time

- 2027-01-01 06:23 → 2027-01-01 06:57 task-investigator (34 min)

## Result

- studies/T1401.md: list 1 (what valid programs of 9.0 meet), list 2 (from 2.3 U2 to 9.0, and whether the two dialects show it), assumptions, tasks with hours, decisions D1 to D4.
- Commits: none. No document of the repository changed.
- First task: 9.0 has no `checked` in crates/cobaltite-rules/releases/MF.toml, so nothing runs without `--rules MF`.

## Notes for others

- Not in `reference/`: What's New 3.0 to 9.0 of amc `VC90` (seven pages) and two pictures of DECLARE; copies in ~/.cobaltite/scratch-moved/T1401/pages. To be added with README and SHA256SUMS by the first task.
- amc.rocketsoftware.co.jp sends its certificate without the intermediate one, so curl fails; with the intermediate certificate of DigiCert added (bundle.pem in the scratch folder) it verifies. Wayback answered 429 today; Playwright did not start.
- throwaway.patch lets `results_of_run` run the MF programs of the tests at any one release (`T1401=VC-9.0`), 75 to 130 s: worth a real option, as almost all tests use `MF` alone, which is 12.0.
