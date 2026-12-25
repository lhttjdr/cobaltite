---
id: T0138
title: IBM MQ calls: parameter lists and directions from the 9.4.x pages, MQOD ObjectName
owner: runtime-engineer
priority: 2
size: M
estimate_h: 0.8
actual_min: 17
progress: 100
started: 2026-12-22 02:17
finished: 2026-12-22 02:34
state: merged
worktree: ../koopa-rs-t0138-mq-call-parameters
branch: t0138-mq-call-parameters
depends: [T0137]
claims: [crates/**/mq*.rs (MQ call table and its tests), docs/{,zh/,ja/}compatibility.md MQ rows]
evidence: [IBM MQ 9.4.x Function calls q101640_ (children q101690_ … q101930_), MQOD q098100_ q098105_, docs/evidence.md#ibm-mq-calls (T0137, 8c20dbdfa)]
commits: [b5ddb39c5]
updated: 2026-12-22 02:34
---
## Brief

Goal: the MQ call table (the one T0114 added; 12 calls had no parameter list) gets every call's parameters in order with in / out / in-out, from docs/evidence.md#ibm-mq-calls (branch t0137-mq-pages, 8c20dbdfa). MQOD-OBJECTNAME PIC X(48) at offset 12 (derived from the COBOL declaration; input, input/output only when MQOPEN names a model queue, q098105_).

- Worktree: `git worktree add ../koopa-rs-t0138-mq-call-parameters -b t0138-mq-call-parameters 8c20dbdfa`.
- Extracts of the pages: reference/ibm-mq/mq-9.4-*.md (main checkout, not committed).
- Ruled out: MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT, MQSUBRQ, MQCB_FUNCTION and MQMD/MQPMO/MQGMO/MQCNO/MQSD were not read: leave them as they are (refused/unknown), do not guess.
- Done: one test per call naming its page ID, one for MQOD ObjectName (q098105_); compatibility rows in en/zh/ja if support changes; `cargo check --locked --tests` 0 new warnings and the related tests green on EC2 (start approved for this round; register in ec2.md); manual_pages passes; committed, not red.

## Time
- 2026-12-22 02:17 → 02:34 runtime-engineer (17 min)

## Log
- 2026-12-22 02:17 runtime-engineer: started; creating worktree from 8c20dbdfa
- 2026-12-22 02:22 runtime-engineer: PM note: T0137 review passed, no corrections; also update todo.md and graph-export (en/zh/ja) and MQOD wording in evidence.md
- 2026-12-22 02:24 runtime-engineer: crates/cobaltite-graph/src/mq.rs: 18 calls (MQBACK, MQCMIT, MQINQ, MQSET added) with 9.4.x pages and parameters from evidence.md#ibm-mq-calls; MQOD_OBJECT_NAME field (offset 12, 48, input, MQOPEN model queue q098105_); one test per call + not-read calls (q101640_) + MQOD; FORMAT 10 -> 11 (graph output of MQOPEN etc. changes; T0114 format 10 may already be merged)
- 2026-12-22 02:27 runtime-engineer: EC2: cargo test -p cobaltite-graph mq 20/20; COBALTITE_WRITE_GRAPH=1 -p cobaltite-cli --test graph mq_calls 1/1; golden mq/expected.jsonl regenerated, diff reviewed (MQOPEN USES read/write/update with mq_parameters; HCONN no longer defined by MQOPEN)
- 2026-12-22 02:30 runtime-engineer: docs graph-export en/zh/ja (table of 18, format 11), todo.md item narrowed, evidence MQOD wording neutral (en/zh/ja); compatibility.md has no MQ call rows (only copybook row 501): unchanged. Progress 70% = code+tests+docs done, final test run and commit left

- 2026-12-22 02:32 runtime-engineer: crates/cobaltite-graph `mod mq` made `pub` (Field/MQOD_OBJECT_NAME were dead code: 2 warnings). EC2: -p cobaltite-graph 20/20, -p cobaltite-cli --test graph 27/27 (2 ignored: ArcadeDB), manual_pages 2/2, cargo check --workspace --tests 0 warnings
- 2026-12-22 02:34 runtime-engineer: committed b5ddb39c5 in t0138-mq-call-parameters; ec2.md line removed (box left up, others in use)
- 2026-12-22 02:50 reviewer: review b5ddb39c5 PASS, no bugs. 18 rows equal evidence.md#ibm-mq-calls (name, order, direction); golden USES/REACHES diff follows (MQOPEN reads HCONN so the #2 HCONN reaches are gone, HOBJ write reaches #3/#4, outputs end no earlier write); the 7 unread calls give call() None, tested; each test names its page; format 11 in en/zh/ja. Notes: depends on T0137 (8c20dbdfa not in main), merge together; graph-export.md lines 1-3 likely a trivial conflict with main's new intro lines (en/zh/ja); pub mod mq only silences dead_code of the unused MQOD_OBJECT_NAME (non-blocking); parameter() lacks the is_transaction check of of_program (pre-existing). 5 min

## Result
- Commit b5ddb39c5 (branch t0138-mq-call-parameters, on 8c20dbdfa = T0137 on T0114).
- crates/cobaltite-graph/src/mq.rs: 18 calls with 9.4.x pages and parameters (MQBACK, MQCMIT, MQINQ, MQSET new); one test per call naming its page; mq_calls_not_read_unknown_q101640; mqod_object_name_q098105 (MQOD_OBJECT_NAME: offset 12, length 48, input, input/output on MQOPEN of a model queue). Dropped the obsolete empty-parameter checks in of_program/unknowns.
- FORMAT 10 -> 11 (lib.rs; manifest test), since MQOPEN and the other calls now give USES/REACHES their page directions; graph/mq/expected.jsonl regenerated and reviewed; mq_calls test renamed mq_calls_q023750_q101740_q101870 and checks MQOPEN directions.
- Paths outside claims, at the PM request or needed by the change: apps/cobaltite-cli/tests/graph.rs and graph/mq/expected.jsonl, crates/cobaltite-graph/src/lib.rs (FORMAT, pub mod mq), docs/{,zh/,ja/}graph-export.md, docs/todo.md, docs/{,zh/,ja/}evidence.md (MQOD wording, neutral on versions).
- compatibility.md: no MQ call rows exist (only the copybook row): unchanged.
- Tests (EC2): cobaltite-graph 20/20, cobaltite-cli --test graph 27/27 + 2 ignored (ArcadeDB), cobaltite-rules manual_pages 2/2, cargo check --locked --workspace --tests 0 warnings.
- Open: MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT, MQSUBRQ (pages not read); MQOD fields not yet told apart in the data flow.

## Notes for others

- 2026-12-22 03:50 pm: review passed; ready. Merge with T0137 (8c20dbdfa) in the same batch; graph-export.md lines 1-3: keep main intro/Related lines and format 11.

- 2026-12-22 06:10 pm: merged in batch 191 (main 9dee63d7e).
