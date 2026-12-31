---
id: T1316
title: Java refuses a program which includes the same member twice; wrong or empty copy of INCLUDE text in run --json
short: Java：同一成员 INCLUDE 两次被误拒；run 的位置缺 copy
state: doing
priority: high
size: S
estimate_h: 3
owner: -
worktree: /home/demo/Workspaces/koopa-rs-t1316
branch: t1316
depends: []
claims: []
progress: 0
batch: -
---

## Brief

studies/T1306.md section 9 (A8): with a member with a statement taken in twice by EXEC SQL INCLUDE, cobaltite java refuses a valid program ('two statements at the same place of the source'), run prints both; run --json gives an empty or wrong copy for text of an INCLUDE, against docs/using/json.md; compiled not tried. One shared function for the chain of copies, with slice 1 of T1306 (graph).

## Log

- 2026-12-31 19:01 internal-designer: study is that of T1306 (section 9, A8). Design 5eaca8d4a3: design/copied-text.md, CPT-001 to 035, with the `copy` of the graph. 150 programs x settings before and after: only the nine kinds of program which Java refused change. Compiled programs were right already and print no chain.
- 2026-12-31 19:25 internal-designer: return of 19:08 answered, e638ea4a70. The rule of coverage records asks all four lists and the conditions; a second copy of it in cobaltite-native was found by running (a compiled program onto an old file), so one function for both. Search of what is read back: table in the design. Flow trace run.
- Found: Java took the WRONG BRANCH without a word where one WHEN comes in twice by INCLUDE in two EVALUATE (K7, K10): cured by this slice (CPT-041, 042). By REPLACE it stays wrong (K11, CPT-043): belongs to the task of CPT-020, as a wrong result, not a refusal.

## Time

- 2026-12-31 18:13 → 2026-12-31 19:01 internal-designer
- 2026-12-31 19:08 → 2026-12-31 19:25 internal-designer (with T1306)
- 2026-12-31 19:31 → (open) runtime-engineer (code)

## Result
Design: 5eaca8d4a3 on t1306.

## Notes for others
