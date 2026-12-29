---
id: T1074
title: Graph and check: CALL of a literal with a prefix (c"SUB", X"..", Z"..") has no program name
short: 图：带前缀字面量的 CALL 没有程序名
state: blocked
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1074-call-prefix
branch: t1074-call-prefix-literal
depends: [T0965]
claims: [crates/cobaltite-semantics/src/calls.rs]
progress: 70
batch: 295
---

## Brief

calls::unquoted does not know the prefixes C, X, Z: run calls the program, the graph and check do not tell its name. Tell it, or say unknown. Rows and tests; the X"91" kind of library numbers must stay as it is.

## Cases

GRF-079 to 086 (graph), LIB-149 (check). Expected names from the pages; `run` of 2026-12-29 00:53 as second witness: z"SUB", X"535542", an item with VALUE z"SUB" or MOVE X"535542" and a constant with z"SUB" all call SUB. That build has no control literals.

## Log

- 10:40 Code, tests, rows and docs written; only rustfmt's syntax check, never compiled. Waits for a machine.

## Time

- 2026-12-29 10:34 → 10:40 runtime-engineer

## Result

Not committed, as not tested: worktree on 0657ed1d4, copy in `~/.cobaltite/patches/batch295/t1074.patch`.

- calls.rs: `name_in`, `characters_in`, `written_name`; also for ENTRY, and for items and constants which hold such a literal. FORMAT stays 23.
- To run: `-p cobaltite-semantics -p cobaltite-graph -p cobaltite-lint`; `-p cobaltite-cli --test graph_cases --test graph --test calls --test library_routines --test check_for --test lint`; `-p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`; check; commit; precheck 0657ed1d4.
- Affected: no program runs otherwise. Graph: more CALLS and PASSES, less `call-target`; X"535542" with CHARSET"EBCDIC" is now unknown. check: CAL003 and the remarks on arguments for these CALLs, no CAL001.

## Notes for others

- `run`: PROGRAM-ID z"SUB" and ENTRY z"E1" are found by no CALL (the null stays in the name, or the prefix does); PROGRAM-ID c"SUB" keeps its prefix too (`written_name` in ir/lower.rs).
- Prototype checks (prototypes.rs, called_as.rs) use `unquoted`: by reading, a CALL of z"SUB" is not compared with its prototype.
- backend/index.rs (language server) does not know ENTRY c"E1".
