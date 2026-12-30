---
id: T1172
title: MF: GENERATE D1 OF R1 does not parse
short: MF：GENERATE 用报表名限定被拒
state: running
priority: high
size: S
estimate_h: 1
actual_min: 125
owner: grammar-engineer
worktree: ../koopa-rs-t1172-report-names
branch: t1172-report-names
depends: []
claims: []
progress: 100
batch: 300
commits: [b51b47eed, afa560d4f, 68328731d]
updated: 2026-12-30 10:16
---

## Brief

One rule: a detail group named in GENERATE can be qualified by its report-name (HRLHLHRWRI17). `GENERATE D1 OF R1` is a parse error today (found by T1132). Look whether the same holds for the other names of the Report Writer (USE BEFORE REPORTING, SUM ... UPON, SUPPRESS) by their pages: each that does is a row, not a new rule.

## Log
- 2026-12-30 07:41 grammar-engineer: started; study and points read; cobc 3.2 measured (S OF FT taken, also in SUM; ambiguous beside FT/S of WORKING-STORAGE); more cases found: see Cases
- 2026-12-30 07:47 grammar-engineer: started a cargo check in the pool too early (machines belong to the full test until 08:25), stopped it after about 30 s; nothing of it ran on the machine but the unpacking of the sources
- 2026-12-30 07:53 grammar-engineer: code, 38 rows with programs, guide, compatibility, design, tests of grammar, options, graph, flow trace written; not compiled yet
- 2026-12-30 09:11 grammar-engineer: rows green, suites, golden full, 13 dropped conditions, precheck ok; self-check whole
- 2026-12-30 10:11 grammar-engineer: return of the three reviews done in 68328731d: points 1 to 8; REPORT-100 to 124

## Cases

Rows REPORT-029 to 069 in `design/cases/reports.tsv` of the worktree (the study's 029 to 040, and 041 to 069 of my own look as an attacker). The range given was 029 to 040; no other task has REPORT ids in row-ids.md, so I went on from 041: the PM enters 041 to 069.

What study and points missed, each with a row: a printed item without SUM never is a second meaning of `V OF D1` (048, runs on main); an item FT/S of WORKING-STORAGE beside the counter (049, ran on main, now ambiguous by HRLHLHCLANU045F001, as cobc says); IBM takes no group as qualifier (RW-128-S: 050, 051); SUM of a qualified counter (052, 053); GnuCOBOL takes the group in SUM (061) but not in a statement (067); two USE for two reports, and one twice (054, 056); USE of a counter (057); unnamed group with a named line (058); a contained program (064); `::` (065); one copybook for two reports (063); SELF after OF is no name (grammar test); FLT-055 put the names into the record since the parser refused them: now a real program; `--rules IBM` over MF.

## Time
- 2026-12-30 07:41 → 07:55 grammar-engineer (14 min)
- 2026-12-30 08:25 → 09:11 grammar-engineer (47 min)
- 2026-12-30 09:13 → 10:16 grammar-engineer (64 min)

## Result
Commits b51b47eed, afa560d4f, 68328731d on t1172-report-names (base e9ce3a176). Logs: selfcheck/T1172-logs/ (tests.log is of 68328731d).
Rows: REPORT-029 to 069 and 100 to 124: 91 with 001 to 028 in table_cases; 040 in graph_cases, 063 and 068 in file_cases. 068 and 120 are defects of Java.
Suites: 151 binaries ok, golden full 971 files, 0 differ, on the code of 68328731d; precheck ok on the commit.

## Notes for others
- Merge with T1173 (a0193e60b): both change `design/cases/reports.tsv` (REPORT-068: take that of T1173) and `design/reports.md` (Known limits: drop my line on REPORT-068). In `names_of_two_reports_as_the_guide_tells_hrlhlhrwri17` of file_cases.rs the pinned Java total 0 becomes 100.
- Java, IBM, also before: `CONTROL IS S` with a sum counter gives a program which javac refuses (REPORT-120, defect).
- Wrong result in Java, also on main: an RD with SUM in a copybook has the total 0 (REPORT-068). `is_before` in crates/cobaltite-java/src/reports.rs:262 wants the file of the statement. Program: selfcheck/T1172-logs/java-copybook/one.cbl.
- row-ids.md: REPORT 100 to 124 are taken by this task (070 to 079 are those of T1173).
