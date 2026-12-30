---
id: T1213
title: "check, lint and analyze read debugging lines as comments even WITH DEBUGGING MODE (MF, IBM, GC)"
short: "check/lint/流程图：WITH DEBUGGING MODE 时调试行被当注释"
state: running
priority: high
size: S
estimate_h: 2
depends: []
claims: []
progress: 30
batch: 303
updated: 2026-12-30 15:03
branch: t1213-debugging
worktree: koopa-rs-t1213-debugging
---

## Brief

OLC-082. A valid program gets 'problem: X is not defined', and the graph lacks those lines. The parser takes them as text only with its option executing. Found by T1196. Decide: how COPY, D lines in copybooks, $SET and the compile option change it.

## Time

- 2026-12-30 14:20 → 14:48 task-investigator (both tasks in one session)
- 2026-12-30 15:03 → 16:07 feasibility-checker as internal-designer (with a pause by the usage limit)
- 2026-12-30 16:23 → 16:48 feasibility-checker as internal-designer, round 2 (both tasks in one session)
- 2026-12-30 16:51 → 16:59 feasibility-checker as internal-designer, round 3 (both tasks)
- 2026-12-30 17:07 → (open) parser-engineer (code)

## Log

- 2026-12-30 14:48: study in studies/T1213.md, 96 lines of table, 20 points; check, lint and graph read D lines as comments because only `executing` sets the source stage; valid files of two programs are refused by run too (MF, IBM); web not searched (EXEC SQL, slice 3). Hand-over: decisions D1 to D5 of the study.
- 2026-12-30 15:02: feasibility-checker: study passed for slice 1; the clause ends with the program that has it, ir/debugging.rs:97 is a second place; Db2 has a page for D lines in SQL; section 9 of the study.
- 2026-12-30 16:07: design of slices 1 and 2 handed in, 658b13786 in t1213-debugging: design/debugging-lines.md, 55 rows DBL; programs with expected results in selfcheck/T1213-programs.txt; docs tests green. New beside the study: COPY and REPLACE in column 8 of a D line are refused today; RM/COBOL runs D lines of a second program.
- 2026-12-30 16:48: design round 2 handed in: missing dimension "what COPY and REPLACE change or hold in pseudo-text"; end of the clause by the name of its program; causes W1 to W4; 81 rows; 36fbd7932; docs tests green.
- 2026-12-30 16:59: design round 3: units of the owner's name are counted, forms of the name, W4 by kind; DBL-041 to 046; 907218f74; docs tests green.
- 2026-12-30 17:07: P29 (DBL-047) and the web search in docs/evidence/micro-focus.md; 83f15aaea; docs tests green. Design finished, for the coder.
