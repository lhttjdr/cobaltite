---
id: T1401
title: "Micro Focus 9.0: what a valid program of this release meets here - refused, misread or told as not known at this release"
short: "Micro Focus 9.0：清点这一版的合法程序在这里会被拒绝或算错的地方"
state: running
priority: high
size: M
estimate_h: 3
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

## Time

- 2027-01-01 06:23 → (open) task-investigator

## Result

## Notes for others
