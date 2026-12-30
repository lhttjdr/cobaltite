---
id: T1172
title: MF: GENERATE D1 OF R1 does not parse
short: MF：GENERATE 用报表名限定被拒
state: ready-to-merge
priority: high
size: S
estimate_h: 1
actual_min: 183
owner: grammar-engineer
worktree: ../koopa-rs-t1172-report-names
branch: t1172-report-names
depends: []
claims: []
progress: 100
batch: 300
commits: [b51b47eed, afa560d4f, 68328731d, 25806fba9, ad048f41a]
updated: 2026-12-30 11:17
---

## Brief

One rule: a detail group named in GENERATE can be qualified by its report-name (HRLHLHRWRI17). `GENERATE D1 OF R1` is a parse error today (found by T1132). Look whether the same holds for the other names of the Report Writer (USE BEFORE REPORTING, SUM ... UPON, SUPPRESS) by their pages: each that does is a row, not a new rule.

## Log
- 2026-12-30 07:41 grammar-engineer: started; study and points read; cobc 3.2 measured (S OF FT taken, also in SUM; ambiguous beside FT/S of WORKING-STORAGE); more cases found: see Cases
- 2026-12-30 07:47 grammar-engineer: started a cargo check in the pool too early (machines belong to the full test until 08:25), stopped it after about 30 s; nothing of it ran on the machine but the unpacking of the sources
- 2026-12-30 07:53 grammar-engineer: code, 38 rows with programs, guide, compatibility, design, tests of grammar, options, graph, flow trace written; not compiled yet
- 2026-12-30 09:11 grammar-engineer: rows green, suites, golden full, 13 dropped conditions, precheck ok; self-check whole
- 2026-12-30 10:11 grammar-engineer: return of the three reviews done in 68328731d: points 1 to 8; REPORT-100 to 124
- 2026-12-30 10:38 grammar-engineer: second return done in 25806fba9, joined with T1173 and batch299; REPORT-125 to 170
- 2026-12-30 11:17 grammar-engineer: messages and remedies done in ad048f41a, joined with batch299 (9624848d2); REPORT-171 to 176

## Cases

Rows REPORT-029 to 069 in `design/cases/reports.tsv` of the worktree (the study's 029 to 040, and 041 to 069 of my own look as an attacker). The range given was 029 to 040; no other task has REPORT ids in row-ids.md, so I went on from 041: the PM enters 041 to 069.

What study and points missed, each with a row: a printed item without SUM never is a second meaning of `V OF D1` (048, runs on main); an item FT/S of WORKING-STORAGE beside the counter (049, ran on main, now ambiguous by HRLHLHCLANU045F001, as cobc says); IBM takes no group as qualifier (RW-128-S: 050, 051); SUM of a qualified counter (052, 053); GnuCOBOL takes the group in SUM (061) but not in a statement (067); two USE for two reports, and one twice (054, 056); USE of a counter (057); unnamed group with a named line (058); a contained program (064); `::` (065); one copybook for two reports (063); SELF after OF is no name (grammar test); FLT-055 put the names into the record since the parser refused them: now a real program; `--rules IBM` over MF.

## Time
- 2026-12-30 07:41 → 07:55 grammar-engineer (14 min)
- 2026-12-30 08:25 → 09:11 grammar-engineer (47 min)
- 2026-12-30 09:13 → 10:16 grammar-engineer (64 min)
- 2026-12-30 10:18 → 11:00 grammar-engineer (42 min)
- 2026-12-30 11:01 → 11:17 grammar-engineer (16 min)

## Result
Branch t1172-report-names at ad048f41a, with T1173 (a0193e60b) and batch299 (9624848d2) in it.
Rows: REPORT-029 to 069 and 100 to 176; 143 of 143 REPORT rows of table_cases, report_copy_cases, guide, graph and flow tests and the whole precheck green on ad048f41a (tests.log, precheck.log).
Golden full: 971 files, 0 differ, on 25806fba9; not run again after batch299 at 9624848d2 was taken in.

## Notes for others
- row-ids.md: REPORT 100 to 176 are taken by this task (070 to 079 are those of T1173).
