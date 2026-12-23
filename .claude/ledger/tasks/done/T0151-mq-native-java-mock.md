---
id: T0151
title: "MQ: compiled programs and Java refusal (parts D, E); mock split to T0345"
owner: runtime-engineer
priority: 3
size: L
estimate_h: 2
actual_min: 41
progress: 100
state: merged
worktree: ../koopa-rs-t0151-mq-native-java-mock
branch: t0151-mq-native-java-mock
depends: [T0150]
claims: [native MQ calls, Java MQ refusal, MQ mock mode and tests]
evidence: [T0140 Result parts D-F]
commits: [acac43c39, 2de8c2704]
updated: 2026-12-23 16:04
---
## Brief

Parts D-F of T0140's split: native does the same as the interpreter or refuses; Java refuses MQ calls with a clear message first; a mock mode (description file) and tests that run the same programs against mock and real queue manager. Split further when started.

## Time
- 2026-12-23 15:18 → 15:43 runtime-engineer (24 min)
- 2026-12-23 15:47 → 16:04 runtime-engineer (17 min)

## Log
- 2026-12-23 15:22 runtime-engineer: started; read T0150 Result, T0140 split. Plan: D native via cbl_mq_call (like cbl_oracle_call) sharing cobaltite_description::mq::execute, pre-run refusals from the compiler; E Java refusal test; F mock likely split off (1-2 d).
- 2026-12-23 15:34 runtime-engineer: D done: cobaltite-native/src/mq.rs (cbl_is_mq_call, cbl_mq_call through cobaltite_description::mq::execute; Args like the interpreter, is_little over DataMeta of the caller), llvm emit/mq.rs (call after oracle_call; pre-run refusals in Meta.mq_refused via shared mq::refused_before; VERSION 31), native feature mq. E: Java CobolDescription refuses [mq] with a clear message. EC2: mq_mode 6/6 (no feature), mq-test.sh mq_mode 11/11 + mq_queue_manager 8/8 (every program run and compiled, equal status/output/messages), description mq 13/13, java descriptions 2/2, cli compile 14/14, manual_pages 3/3.
- 2026-12-23 15:38 runtime-engineer: fix in tests/native/mod.rs: shared runtime .so per feature set (native, native-mq, ...); a stale mq .so made the no-feature tests load the client. Re-run all green; check --workspace --tests with and without --features cobaltite-cli/mq,cobaltite-native/mq: 0 warnings. Commit acac43c39. progress 67% (2 of 3 parts of the brief).
- 2026-12-23 15:42 runtime-engineer: F not started, proposed as its own task: reference/ibm-mq has only call/structure summaries; a mock that equals the queue manager needs pages not read (MQMD field details: MsgId, PutDate/PutTime, context fields; MQGMO match options; MQPMO/MQOO options; reason codes per call; MQINQ/MQSET selectors; units of work). Design in Notes for others. Estimate 1.5-2 d.
- 2026-12-23 15:52 reviewer: review of bbaa24e49..acac43c39 (D, E): no confirmed bug. FFI boundary matches interp (argument_range, item size for MQLONG, is_little over caller data incl. local/external/parameter, omitted bits <64 + null ptr, set_bytes bounded); refusals via shared refused_before, same order (unit, dli, oracle, mq, described), exemptions equal; non-mq builds only gain a cbl_is_mq_call branch on dynamic CALLs, false without [mq]; docs en/zh/ja, compat row, todo ok; Cargo.lock unchanged correctly. Doubts: interp call_mq does not trim [[calls]].program, native does; compiled programs say 'needs cobaltite built with the feature mq' (runtime is cobaltite-native); Args::base None for DataArea::Other vs interp area_at; archive race in tests/native/mod.rs between concurrent cargo runs with different features (pre-existing).

- 2026-12-23 16:04 runtime-engineer: review fixes 2de8c2704: (1) interp call_mq trims [[calls]].program; with "MQBEGIN " run and compiled both skip the MQI and end with "no program" (description takes names as written), test calls_names_are_trimmed_q101700_. (2) native message names cobaltite-native + cargo build --features mq (NEEDS_FEATURE), tested. (3) native base() reads DataArea::Outer/OuterParameter, refuses with reason for pointer/SQLDA storage; interp data has no outer GLOBAL items, so a nested MQOPEN of a GLOBAL MQOD is refused by both equally (test global_items_of_an_outer_program_q101870_). Found and fixed a harness defect: a fresh no-feature cargo build left a stale archive from another build in target/debug (deserialization errors in 5 compile tests); each feature set now builds in its own target folder. EC2: cli compile 14/14, mq_mode 6/6, mq-test.sh (kept container cobaltite-mq of another session, port 1414 taken) mq_mode 13/13 + mq_queue_manager 8/8; check with/without mq 0 warnings.

## Result

Commit acac43c39 in t0151-mq-native-java-mock (on bbaa24e49 of t0150-mq-client). No dependency change, Cargo.lock unchanged (cobaltite-llvm reaches cobaltite_description::mq through a re-export in cobaltite_native::mq).
- D, native: compiled programs make the 12 calls exactly as `cobaltite run` (crates/cobaltite-native/src/mq.rs, crates/cobaltite-llvm/src/emit/mq.rs): same `execute`, same byte-order/CCSID/Encoding/version rules, same pre-run refusals (shared `mq::refused_before`, Meta.mq_refused, Meta VERSION 31), [[calls]] and programs of the run exempt. Native feature `mq`; without it the same message as run. The old refusal of [mq] in described.rs is gone.
- E, Java: CobolDescription refuses `[mq]` with "mq is not taken by a program translated to Java ... Java has no client of IBM MQ; nothing was executed" (test java_refuses_mq_q101640_).
- Tests: apps/cobaltite-cli/tests/mq_mode.rs `run_both` runs each program with run and compiled, asserting equal exit status, output and messages; new compiled_programs_refuse_as_run_q100010_q101750_, compiled_programs_need_the_feature_mq / _c_client. EC2: mq_mode 6/6, tools/mq-test.sh mq_mode 11/11 + mq_queue_manager 8/8 (real QM, no Skipped), description mq 13/13, java descriptions 2/2, cli compile 14/14, manual_pages 3/3; check --workspace --tests with and without mq features 0 warnings.
- Test helper fix: tests/native/mod.rs keeps one shared runtime per feature set (target/<profile>/native[-oracle][-mq]/libcobaltite_native.so).
- Docs: docs/{,zh/,ja/}communication.md, docs/{,zh/,ja/}compatibility.md (IBM MQ row), docs/todo.md.
- Review fixes 2de8c2704: trimmed [[calls]] names in the interpreter, native feature message names cobaltite-native, outer items in the native byte-order lookup, per-feature target folder in tests/native/mod.rs; tests calls_names_are_trimmed_q101700_, global_items_of_an_outer_program_q101870_.
- Open: F (mode "mock") not started, proposed as a new task (Notes for others).

## Notes for others
- 2026-12-23 15:18 pm: dispatched from t0150-mq-client (main c775b65f1); refill parallel slots.
- 2026-12-23 15:43 T0151 → pm: propose part F as its own task, "IBM MQ mode mock", est. 1.5-2 d (0.5 d research, 1 d code, 0.5 d tests). Design: `[mq] mode = "mock"` with `queue-manager`, `[[mq.queues]]` (name, put/get-inhibited, max-depth, initial messages with data/format/encoding/ccsid/ids) and context values (user, appl name/type) in the description, time from the description's clock; a `Mock` implementing `cobaltite_description::mq::Client`, so interpreter and native get it through `open_client` with no feature and stay equal; tests: the PUT_GET/UNITS/COMP-5 programs of mq_mode.rs with mock and with the QM give the same output (mq-test.sh), mock-only tests run everywhere. Research first (like T0149): reference/ibm-mq has only call/structure summaries; needed: MQMD field details (MsgId/CorrelId generation, PutDate/PutTime, context fields, Persistence/Priority AS_Q_DEF, BackoutCount, ReplyToQMgr), MQGMO options and MatchOptions (v1 matches by MsgId/CorrelId), MQPMO and MQOO options, reason codes on each call page (2016, 2018, 2019, 2033, 2037-2040, 2046, 2051, 2053, 2079, 2080, 2085 ...), MQINQ/MQSET selectors, units of work. ibm.com gave 403 to curl in T0150; WebFetch extracts worked in T0137/T0149. Claims: crates/cobaltite-description/src/mq*.rs, tests/mq.rs, apps/cobaltite-cli/tests/mq_mode.rs, docs communication/compatibility/evidence.
- 2026-12-23 15:43 pm: acac43c39 verified; part F split to T0345 (needs pages first); review dispatched.
- 2026-12-23 15:47 pm: review passed; doubts 1-3 (trim, native message, DataArea::Other) to be fixed now; sent back.
- 2026-12-23 16:04 pm: 2de8c2704 verified (3 points fixed, helper per-feature target dirs); ready-to-merge. F is T0345.
- 2026-12-23 17:01 pm: in batch 232.
- 2026-12-23 17:16 pm: merged in batch 232 (main 46873e273, pushed).
