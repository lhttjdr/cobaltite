---
id: T0298
title: "Byte order mark follow-ups: copybook read errors, compile/java tests, thread state"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 70
state: running
worktree: ../koopa-rs-t0298-bom-followups
branch: t0298-bom-followups
depends: T0283
claims: crates/cobaltite-copybooks (copy_include.rs), crates/cobaltite-semantics (build.rs file_encoding), apps/cobaltite-cli tests
evidence: GUID-8D8BB85B (see T0283 Result)
commits:
updated: 2026-12-23 09:19
---

## Brief

From the T0283 re-review (tasks/T0283-member-bom-encoding.md, Log 08:41):
1. copy_include.rs:431 and :605 turn every read error into "IOException while opening copybook X". A copybook with a UTF-16 BOM is refused, but the message does not name the mark. The EXEC SQL INCLUDE path likely does the same. Pass the reader's message through.
2. Add tests that compile and java run a marked program as UTF-8 (input.md says so), and that format refuses a UTF-16 mark.
3. semantics `file_encoding` reads per-thread state left by the parse. It is right only while semantics runs on the parse thread. Pass the encoding explicitly, or prove and test the thread assumption (LSP, analyze).

Tests name GUID-8D8BB85B; docs en/zh/ja if behaviour changes.

## Time
- 2026-12-23 09:08 → (open) runtime-engineer

## Log

- 2026-12-23 pm: created from the T0283 re-review.
- 2026-12-23 09:08 runtime-engineer: started; reading T0283 Result and code.

- 2026-12-23 09:19 runtime-engineer: item 1 not_read() in copy_include.rs passes reader reason (refusal stays 'not supported: copybook|SQL include file <path>: ...'), test in parser tests/bad_bytes.rs; item 2 tests format.rs (UTF-16 refused), project_encoding.rs (java), tests/compile/bom-utf8-mf.*; item 3 semantics Options::encoding + FileEncodings from source_bytes (no thread state), cobaltite-cobol back to dev-dep; callers cli reading/run/java, backend Retained.encoding. Note: copy_include.rs is in cobaltite-parser (claims said cobaltite-copybooks); no running task claims parser/backend. progress 70 (code+tests written, EC2 next).

## Result

## Notes for others
- 2026-12-23 09:07 pm: dispatched from main be2c74869.
