---
id: T1087
title: CALL does not find PROGRAM-ID z"SUB", PROGRAM-ID c"SUB" or ENTRY z"E1"
short: MF：带前缀字面量的程序名找不到
state: running
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1087-program-id
branch: t1087-program-id-literal
depends: [T1074]
claims: [crates/cobaltite-ir, crates/cobaltite-interp]
progress: 65
batch: 295
---

## Brief

Found in T1074 (its notes): run, compiled and Java; also CALL of z"SUB" is not compared with its prototype, and the language server index does not know ENTRY c"E1". Page first, rows, tests.

## Cases

HRLHLHPDFX02 (PROGRAM-ID can be a literal, whose content follows the rules of a program-name), HRLHLHPDF902 (ENTRY: the same rules), HRLHLHCLANU014F001 (Z and X, odd digits), 8kfo6_Dgq24rHRNIhKKfRg (C). Rows CALLS-378 to 388 in design/cases/calls.tsv, GRF-087 and GRF-088.

## Log

- 2026-12-29 11:21: code, tests, rows and docs written on the uncommitted diff of T1074 (when that is committed: `git reset --mixed <tip>`, so that only this task is left). Never compiled.
  - `calls::name_with_prefix` (semantics) gives the name; `Program::name` has it (build.rs), so graph, index and prototypes too. The run: `name_with_prefix` in ir/entries.rs. ENTRY is without the null.
  - New refusals: a control character in the name (`c"SUB\n"`), a literal without a character of a name (`x"00"`).
  - prototypes.rs and called_as.rs use `name_in`; the graph reads an odd number of hexadecimal digits by the rule of the dialect.
  - cobc 3.2 generates the function SUB for PROGRAM-ID Z"SUB" (CALLS-388).
- To run: `-p cobaltite-interp --test entries --test micro_focus_prototypes`, `-p cobaltite-semantics`, `-p cobaltite-backend`, `-p cobaltite-cli --test call_cases --test graph_cases --test library_routines`, `-p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`, three_ways full, precheck 0657ed1d4.

Also (from the review of T1074): prototypes.rs and called_as.rs still use `unquoted`, so a CALL of z"SUB" is not compared with its prototype; and the odd number of digits of an MF hexadecimal name (valid, HRLHLHCLANU014F001) is unknown to the graph: name it in docs/ai/graph-export/README.md or read it.

## Time

- 2026-12-29 11:15 → 2026-12-29 11:21 runtime-engineer (code only)

## Result

## Notes for others

- PROGRAM-ID N"..." (national or DBCS literal) keeps its prefix in the name, so that no CALL finds it; not in this task. Read in the code, not run.
- `ENTRY "A" & "B"`: the graph takes the text between the outer quotes as the name (`unquoted` in calls.rs), while the run joins the literals. Read in the code, not run.
