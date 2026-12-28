---
id: T0899
title: Audit of finished work - Conditions and control flow: IF, EVALUATE, PERFORM, 88, GO TO, sections
short: 补查：控制流程
after: [T0867]
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0899-audit-control-flow
branch: t0899-audit-control-flow
depends: []
claims: [design/cases/control-flow.tsv]
size: M
estimate_h: 2
actual_min: 6
progress: 15
updated: 2026-12-29 02:01
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: abbreviated conditions, class and sign conditions, 88 with THRU and SET, EVALUATE in all forms, PERFORM THRU, VARYING AFTER, overlapping and recursive ranges, EXIT PERFORM, ALTER, falling through, NEXT SENTENCE.

## Cases

## Time
- 2026-12-29 01:28 → 01:34 grammar-engineer (6 min; stopped for the return of T0867)
- 2026-12-29 02:02 → (open) grammar-engineer

## Log
- 2026-12-29 02:01 grammar-engineer: 138 rows with programs and expected output drafted from the pages (ED 2.1), nothing run: ~/.cobaltite/patches/batch291/t0899-draft/rows.py. Left: write control_cases.txt, control-flow.tsv and the test control_cases.rs (as call_cases.rs of T0869), run on i-062e733718aeab4a7, design page, defects. Nothing in the worktree yet.

## Result
