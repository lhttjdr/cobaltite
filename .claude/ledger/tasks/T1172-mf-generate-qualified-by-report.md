---
id: T1172
title: MF: GENERATE D1 OF R1 does not parse
short: MF：GENERATE 用报表名限定被拒
state: running
priority: high
size: S
estimate_h: 1
owner: grammar-engineer
worktree: ../koopa-rs-t1172-report-names
branch: t1172-report-names
depends: []
claims: []
progress: 55
batch: 299
---

## Brief

One rule: a detail group named in GENERATE can be qualified by its report-name (HRLHLHRWRI17). `GENERATE D1 OF R1` is a parse error today (found by T1132). Look whether the same holds for the other names of the Report Writer (USE BEFORE REPORTING, SUM ... UPON, SUPPRESS) by their pages: each that does is a row, not a new rule.

## Log
- 2026-12-30 07:41 grammar-engineer: started; study and points read; cobc 3.2 measured (S OF FT taken, also in SUM; ambiguous beside FT/S of WORKING-STORAGE); more cases found: see Cases
- 2026-12-30 07:47 grammar-engineer: started a cargo check in the pool too early (machines belong to the full test until 08:25), stopped it after about 30 s; nothing of it ran on the machine but the unpacking of the sources
- 2026-12-30 07:53 grammar-engineer: code, 38 rows with programs, guide, compatibility, design, tests of grammar, options, graph, flow trace written; not compiled yet

## Cases

Rows REPORT-029 to 067 in `design/cases/reports.tsv` of the worktree (the study's 029 to 040, and 041 to 067 of my own look as an attacker). The range given was 029 to 040; no other task has REPORT ids in row-ids.md, so I went on from 041: the PM enters 041 to 067.

What study and points missed, each with a row: a printed item without SUM never is a second meaning of `V OF D1` (048, runs on main); an item FT/S of WORKING-STORAGE beside the counter (049, ran on main, now ambiguous by HRLHLHCLANU045F001, as cobc says); IBM takes no group as qualifier (RW-128-S: 050, 051); SUM of a qualified counter (052, 053); GnuCOBOL takes the group in SUM (061) but not in a statement (067); two USE for two reports, and one twice (054, 056); USE of a counter (057); unnamed group with a named line (058); a contained program (064); `::` (065); one copybook for two reports (063); SELF after OF is no name (grammar test); FLT-055 put the names into the record since the parser refused them: now a real program; `--rules IBM` over MF.

## Time
- 2026-12-30 07:41 → (open) grammar-engineer

## Result

## Notes for others
