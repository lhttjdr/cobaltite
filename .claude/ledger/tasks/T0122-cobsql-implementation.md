---
id: T0122
title: "MF COBSQL: implement the approved plan (PREPROCESS(cobsql) runs the Pro*COBOL path)"
owner: procobol-engineer
state: running
priority: high
size: L
estimate_h: 4
actual_min: 0
progress: 0
started: 2026-12-22 03:43
finished:
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0122-cobsql
branch: t0122-cobsql
depends: [T0070, T0123]
claims:
  - crates/cobaltite-parser/** (directive) and the options code it needs
  - crates/cobaltite-interp/tests/sql/** or a cobsql test file
  - docs/{,zh/,ja/}compatibility.md: #cobsql-of-micro-focus
evidence: []
commits: []
updated: 2026-12-22 03:43
---

## Brief

Implement the plan approved after review in docs/todo.md (COBSQL paragraph, T0070 branch 029442b7f): tests cobsql_end_markers, cobsql_without_endp, cobsql_short_names, cobsql_type_chooses_oracle, cobsql_last_type_counts, cobsql_sybase_informix_refused, cobsql_options_reach_pro_cobol, cobsql_options_which_do_nothing, cobsql_cstop (refused until rollback proven on every path), cobsql_comp_to_comp5 (waits for COMP5 decisions), cobsql_refused_programs, cobsql_dir — each naming its page. Split if over 4 h. Done = tests naming page IDs where code changes; docs en/zh/ja; commit with trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; never red. Report in the format of .claude/rules/handoffs.md.

## Time
- 2026-12-22 03:43 → (open) procobol-engineer

## Log

- 2026-12-22 00:48 pm: created

## Result

## Notes for others
- 2026-12-22 PM: dispatched from T0123 tip a72a10080 (ready-to-merge, not yet in main).
