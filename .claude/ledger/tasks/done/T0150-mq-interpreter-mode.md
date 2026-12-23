---
id: T0150
title: "IBM MQ: Rust client (feature mq) and interpreter mode \"ibm-mq\" for CALL 'MQ...'"
owner: runtime-engineer
priority: 2
size: L
estimate_h: 2.5
actual_min: 52
progress: 100
state: merged
worktree: ../koopa-rs-t0150-mq-client
branch: t0150-mq-client
depends: [T0140, T0149]
claims: [MQ client crate/module behind feature mq, interpreter CALL 'MQ*' dispatch, docs communication.md MQ running, compatibility MQ rows]
evidence: [T0140 07ac14c65 tools/mq-qm.sh; T0138 mq.rs call table; T0149 structures]
commits: [0b228a243, 1bd1efc56, bbaa24e49]
started: 2026-12-23 14:17
finished: 2026-12-23 15:17
updated: 2026-12-23 15:17
---
## Brief

Parts B+C of T0140's split: a Rust MQ client behind feature mq (C client 9.4.5.1 fetched by tools/mq-qm.sh), and interpreter mode "ibm-mq" running CALL 'MQCONN'… against the queue manager, using the structure layouts from T0149 and the parameter table of T0138. Refuse what the pages do not settle (MQENC_NATIVE mapping per T0149). Tests against the real queue manager on EC2 (tools/mq-test.sh), skipping without it.

## Time

- 2026-12-23 14:17 → 14:53 runtime-engineer (36 min)
- 2026-12-23 14:55 → 14:57 runtime-engineer (2 min)
- 2026-12-23 15:03 → 15:17 runtime-engineer (14 min)

## Log

- 2026-12-23 14:17 runtime-engineer: started; read brief, T0138/T0140/T0149 Results, ledger README.
- 2026-12-23 14:53 runtime-engineer: (written earlier without a taken time) cobaltite-description mq.rs ([mq] mode "ibm-mq", call table 25 rows, MQMD/MQOD/MQPMO/MQGMO layouts, execute(), C client via dlopen behind feature mq), interp mq.rs (CALL dispatch, pre-run refusal of refused calls), native refuses [mq]; tests/mq.rs 9/9 (8/8 with feature) on EC2, check 0 warnings. progress 45% (code + unit tests; CLI tests, real QM, docs left).
- 2026-12-23 14:53 runtime-engineer: real QM (tools/mq-test.sh, COBALTITE_MQ_KEEP=1, container removed after): first run showed Hconn 2113929222 does not fit S9(9) by picture -> MQLONG parameters now read/written as their 4 bytes (binary items of 4 bytes only, refused otherwise, before the call). mq_mode 7/7 incl. 3 QM tests, mq_queue_manager 8/8, description tests/mq 9/9 (8/8 with mq), interp described+dli 28/28, manual_pages 3/3, cargo check --workspace --tests and -p cobaltite-cli --features mq --tests: 0 warnings. Commit 0b228a243. progress 100% (brief: client, mode, refusals, tests, docs).

- 2026-12-23 14:55 runtime-engineer: PM: update docs/todo.md (T0042 done) and test MQCONNX, MQPUT1, MQSET, MQCMIT, MQBACK against the real QM.

- 2026-12-23 14:57 runtime-engineer: commit 1bd1efc56: QM test for MQCONNX/MQPUT1/MQBACK/MQCMIT/MQSET (CBL.MQX2.QUEUE, SET added to app authrec); tools/mq-test.sh mq_mode 8/8, mq_queue_manager 8/8; checks 0 warnings; todo.md updated; docs say all 12 calls tested on the QM.

- 2026-12-23 15:03 runtime-engineer: review round started (5 points + negative DataLength).
- 2026-12-23 15:17 runtime-engineer: commit bbaa24e49: structure fields and MQINQ/MQSET arrays by declared order (Arguments::is_little via ir Datum lookup; no binary item there refused); [[calls]] names and programs/entries of the run exempt from the pre-run refusal and the dispatch; MQCB test cites q101730_; CodedCharSetId <= 0 refused on put and on MQGET+CONVERT (client CCSID page unreachable: ibm.com 403, no Wayback; evidence.md#ibm-mq-client-ccsid); negative DataLength an error; evidence byte-order line en/zh/ja. EC2: description tests/mq 13/13, cli mq_mode (no feature) 5/5, mq-test.sh mq_mode 10/10 + mq_queue_manager 8/8, manual_pages 3/3, check --workspace --tests and --features mq 0 warnings. progress 100%.

## Result

Commit 0b228a243 (branch t0150-mq-client, on main 10d348720). No dependency change (dlopen through extern "C", Cargo.lock unchanged).
- `[mq] mode = "ibm-mq"` in the description (crates/cobaltite-description/src/lib.rs, src/mq.rs): 25 calls with pages; made: MQCONN, MQCONNX (MQCNO v1), MQDISC, MQOPEN (MQOD v1), MQCLOSE, MQPUT, MQPUT1, MQGET, MQCMIT, MQBACK, MQINQ, MQSET; MQMD v1/v2, MQPMO v1, MQGMO v1-4 (MsgHandle 0 only). BINARY fields big-endian <-> MQLONG of the machine; MQLONG parameters as raw 4 bytes. C client libmqic_r.so via LD_LIBRARY_PATH, MQSERVER from the environment, COBALTITE_MQ_USER/PASSWORD into an MQCSP v1 (C layout q095610_).
- Refused with page: 13 calls (MQSUB q100010_, message handles, MQCB, MQBEGIN, MQCTL/MQSTAT/MQSUBRQ), MQCNO v2-5 (pointers; MQCSP past Reserved2 q095610_/q095615_) and v6-8 (no PIC, q095410_), MQOD/MQPMO v2+, Encoding not made of MQENC constants (q103990_, q091390_: MQENC-NATIVE has no value in our copybooks), non-binary MQLONG args, BufferLength > Buffer. Refused calls named by literal stop the run before it starts.
- Interpreter: crates/cobaltite-interp/src/mq.rs (dispatch after call_oracle; client loaded before the run). Native: refuses a description with [mq] (crates/cobaltite-native/src/described.rs). Java: its description reader already refuses [mq] as unknown key (not tested here).
- Tests: crates/cobaltite-description/tests/mq.rs 9 (fake client; MQMD offsets q097390_, versions q098650_/q096710_/q096715_/q098100_, refusals, one table test of all 25 call pages); apps/cobaltite-cli/tests/mq_mode.rs 4 everywhere + 3 against the QM (put/get/inq/2033; MQENC-NATIVE refused; display Hconn refused); tools/mq-test.sh now runs mq_queue_manager + mq_mode with --features mq (its dry-run test updated); cobaltite.mqsc defines and clears CBL.MQPG.QUEUE and CBL.MQPN.QUEUE.
- Docs: docs/{,zh/,ja/}communication.md (new section "IBM MQ: the mode "ibm-mq"", built/not built lists), docs/{,zh/,ja/}compatibility.md (IBM MQ row in "Products which programs use").
- Follow-up 1bd1efc56: MQCONNX, MQPUT1, MQSET, MQCMIT, MQBACK tested against the real QM (mq_mode connx_put1_units_and_set_…: MQBACK removes, MQCMIT keeps, MQSET InhibitPut -> MQPUT1 2051); docs/todo.md MQ items reduced to the open steps; mq-test.sh: mq_mode 8/8, mq_queue_manager 8/8; check --workspace --tests and cli --features mq: 0 warnings.
- Review fix bbaa24e49: arrays and structure fields per declaration (COMP-5 MQINQ tested on the QM, CBL.MQPC.QUEUE); [[calls]]/programs named MQ* not refused (tested: [[calls]] MQBEGIN, PROGRAM-ID MQSUB); MQCB refusal test q101730_; CCSID <= 0 refused (q097390_, evidence.md#ibm-mq-client-ccsid); negative DataLength error; docs communication.md + evidence.md en/zh/ja.
- Open: MQCNO v2-5, MQOD/MQPMO v2+ (pointers) not taken; native doing the same (T0140 part D); Java refusal test (part E); mode "mock" (part F); a dynamic CALL of a refused MQ call (by an item) is refused only when reached.

## Notes for others

- From T0149 (tasks/T0149-mq-structure-pages.md Result): tests still to write with the implementation: one per call row; MQMD offsets q097390_; refusal of MQCNO v6+ q095410_; MQCSP past Reserved2 q095610_/q095615_; MQSD q100010_ (COBOL declaration unusable); MQENC_NATIVE for MF on Linux/AIX not stated, q091390_ (refuse or find).
- 2026-12-23 14:17 pm: dispatched from main 10d348720 (free slot after T0035).
- 2026-12-23 14:53 T0150: docs/todo.md (claimed by T0042) lines 869-870 still say MQ calls are only in the copybook table and the real QM is "later": at merge, update them to point at communication.md#ibm-mq-the-mode-ibm-mq and keep only the open steps (mock mode, own MQI, native, Java). AGENTS.md could name COBALTITE_MQ / tools/mq-test.sh among the services of tests. (done in 1bd1efc56 after T0042 ended)
- 2026-12-23 14:54 pm: 0b228a243 verified; asked for todo.md update and queue-manager tests of MQCONNX/MQPUT1/MQSET/MQCMIT/MQBACK before review. Parts D-F (native, Java refusal test, mock) remain T0151.
- 2026-12-23 14:57 pm: 1bd1efc56 verified; to rules-reviewer.
- 2026-12-23 15:02 pm: review passed with bugs (array byte order, pre-run refusal vs [[calls]]/programs, MQCB test, CCSID labelling, evidence line); sent back.
- 2026-12-23 15:18 pm: bbaa24e49 verified; review fixed (CCSID refused with search recorded); ready-to-merge.
- 2026-12-23 15:47 pm: merged in batch 230 (main 56b187d37, pushed).
