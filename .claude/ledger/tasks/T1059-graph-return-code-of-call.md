---
id: T1059
title: Data flow - a CALL sets RETURN-CODE
short: 数据流：CALL 设置 RETURN-CODE
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t1059-t1031
branch: t1059-t1031
depends: [T1021]
claims: [crates/cobaltite-semantics (data flow), crates/cobaltite-graph]
progress: 75
batch: 295
---

## Brief

From T1021 (row MLT-067 in tasks/T1021-*.md): the data flow of a CALL does not say that RETURN-CODE is set, neither for library routines nor for programs. Rule per dialect with its page, unknown where the program is not known, graph and lint tests.

## Log

- 2026-12-29 11:47 pm: written, joined into the data flow tree of T0880 (agent aee1f359a2476d442).

- 2026-12-29 11:44 runtime-engineer: code, cases, tests, docs (3 languages) and design written in koopa-rs-t1059-t1031, uncommitted, one worktree with T1031; nothing compiled or tested; waits for a machine. On it: also regenerate the fixtures tests/graph/*/expected.jsonl

## Time

- 2026-12-29 11:11 → 11:17 runtime-engineer: pages, measurements and design
- 2026-12-29 11:37 → 11:43 runtime-engineer

## Result

The graph has RETURN-CODE as a DataItem with `special_register`, where a program names it: a CALL without RETURNING writes it in every dialect (pages in the head of crates/cobaltite-semantics/src/return_code.rs), not the logic routines of Micro Focus and a call convention with bit 2; `return-code` in `unknown` for routines whose page is not executed, SQLLIB, OpenTP1, DL/I, MQ. `check`, `lint`, run and flow-trace are untouched. Open: the other special registers; PROGRAM-STATUS of NetCOBOL, the same register (Language Reference V11.1, 2.3.12), is no name which the model knows; LE services of IBM are taken as any CALL.

## Cases

DFL-585 to 601 of design/cases/dataflow.tsv, MLT-067, and the test return_code_of_a_call_3021_3_602_50 (Fujitsu, Hitachi).

## Notes for others
