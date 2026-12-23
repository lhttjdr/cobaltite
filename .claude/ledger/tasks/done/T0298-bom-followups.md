---
id: T0298
title: "Byte order mark follow-ups: copybook read errors, compile/java tests, thread state"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 17
progress: 100
state: merged
worktree: ../koopa-rs-t0298-bom-followups
branch: t0298-bom-followups
depends: T0283
claims: crates/cobaltite-copybooks (copy_include.rs), crates/cobaltite-semantics (build.rs file_encoding), apps/cobaltite-cli tests
evidence: GUID-8D8BB85B (see T0283 Result)
commits: [4159d81f4]
updated: 2026-12-23 09:25
---

## Brief

From the T0283 re-review (tasks/T0283-member-bom-encoding.md, Log 08:41):
1. copy_include.rs:431 and :605 turn every read error into "IOException while opening copybook X". A copybook with a UTF-16 BOM is refused, but the message does not name the mark. The EXEC SQL INCLUDE path likely does the same. Pass the reader's message through.
2. Add tests that compile and java run a marked program as UTF-8 (input.md says so), and that format refuses a UTF-16 mark.
3. semantics `file_encoding` reads per-thread state left by the parse. It is right only while semantics runs on the parse thread. Pass the encoding explicitly, or prove and test the thread assumption (LSP, analyze).

Tests name GUID-8D8BB85B; docs en/zh/ja if behaviour changes.

## Time
- 2026-12-23 09:08 → 09:25 runtime-engineer (17 min)

## Log

- 2026-12-23 pm: created from the T0283 re-review.
- 2026-12-23 09:08 runtime-engineer: started; reading T0283 Result and code.

- 2026-12-23 09:19 runtime-engineer: item 1 not_read() in copy_include.rs passes reader reason (refusal stays 'not supported: copybook|SQL include file <path>: ...'), test in parser tests/bad_bytes.rs; item 2 tests format.rs (UTF-16 refused), project_encoding.rs (java), tests/compile/bom-utf8-mf.*; item 3 semantics Options::encoding + FileEncodings from source_bytes (no thread state), cobaltite-cobol back to dev-dep; callers cli reading/run/java, backend Retained.encoding. Note: copy_include.rs is in cobaltite-parser (claims said cobaltite-copybooks); no running task claims parser/backend. progress 70 (code+tests written, EC2 next).

- 2026-12-23 09:22 runtime-engineer: EC2 check --workspace --tests 0 warnings; parser bad_bytes 6/6, semantics file_encodings 2/2, cli format 39/39, project_encoding 9/9, compile 12/12 (bom-utf8-mf compiled = run). Broader run (semantics, parser, backend, lsp, interp currency/two_code/micro_focus, cli input/copybooks) started. progress 85.

- 2026-12-23 09:25 runtime-engineer: broader run 53 binaries, 0 failed (semantics, parser, backend, lsp; interp currency_signs, two_code_*, micro_focus; cli input, copybooks). Committed 4159d81f4. progress 100 (all three items done and tested).

## Result
Done (4159d81f4, branch t0298-bom-followups). 1) copy_include::not_read: COPY, -INC/++INCLUDE and EXEC SQL INCLUDE members found but not read give the reader's reason; a refusal stays 'not supported: copybook|SQL include file <path>: <reason>' (UTF-16 mark named, GUID-8D8BB85B), other I/O errors 'IOException while opening ... : <message>'. Test members_with_a_utf16_mark_are_refused_with_the_reason_guid_8d8bb85b (parser tests/bad_bytes.rs). 2) a_utf16_byte_order_mark_is_refused_guid_8d8bb85b (cli tests/format.rs), program_with_a_byte_order_mark_in_java_guid_8d8bb85b (project_encoding.rs: run and java give UTF-8 bytes), tests/compile/bom-utf8-mf.* (compile = run, exact bytes). 3) Semantics takes no thread state: FileEncodings in build.rs uses the encoding the reader recorded per file (Options::source_bytes) and new Options::encoding for text not read (Options::of snapshots the thread's source encoding at construction); set by cli reading.rs (program_encoding helper), run.rs, java.rs, backend Retained.encoding (convert.rs, semantics.rs, loop_phases). cobaltite-cobol back to dev-dependency (Cargo.lock unchanged, check --locked passes). Tests crates/cobaltite-semantics/tests/file_encodings.rs. Docs: none; behaviour matches input.md#byte-order-mark already ('refused, naming the mark'); its test list could gain the new names, but input.md is claimed by T0279. Golden not run: item 3 does not touch core/parser; item 1 changes only a message on the read-failure path, which no golden or test expected (git grep). Paths outside literal claims: cobaltite-parser (copy_include.rs is there, not in cobaltite-copybooks), sql_include.rs, parser tests, cobaltite-backend, cli src; no running task claims them.

## Notes for others
- 2026-12-23 09:07 pm: dispatched from main be2c74869.
- 2026-12-23 09:26 pm: 4159d81f4 verified; files outside claims OK (no running task claims them); sent to rules-reviewer. input.md test list: add after batch 217 (T0279 claims input.md).
- 2026-12-23 09:30 pm: review passed (merge), batch 218; batch must grep program_with_a_byte_order_mark_in_java for Skipped. Doubts 1,3 + encoded_length fallback -> T0305.
- 2026-12-23 10:07 pm: merged in batch 218b (main 789470cce, 2927/0, NIST unchanged).
