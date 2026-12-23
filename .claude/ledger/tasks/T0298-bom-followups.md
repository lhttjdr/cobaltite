---
id: T0298
title: "Byte order mark follow-ups: copybook read errors, compile/java tests, thread state"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0298-bom-followups
branch: t0298-bom-followups
depends: T0283
claims: crates/cobaltite-copybooks (copy_include.rs), crates/cobaltite-semantics (build.rs file_encoding), apps/cobaltite-cli tests
evidence: GUID-8D8BB85B (see T0283 Result)
commits:
updated: 2026-12-23
---

## Brief

From the T0283 re-review (tasks/T0283-member-bom-encoding.md, Log 08:41):
1. copy_include.rs:431 and :605 turn every read error into "IOException while opening copybook X". A copybook with a UTF-16 BOM is refused, but the message does not name the mark. The EXEC SQL INCLUDE path likely does the same. Pass the reader's message through.
2. Add tests that compile and java run a marked program as UTF-8 (input.md says so), and that format refuses a UTF-16 mark.
3. semantics `file_encoding` reads per-thread state left by the parse. It is right only while semantics runs on the parse thread. Pass the encoding explicitly, or prove and test the thread assumption (LSP, analyze).

Tests name GUID-8D8BB85B; docs en/zh/ja if behaviour changes.

## Time

## Log

- 2026-12-23 pm: created from the T0283 re-review.

## Result

## Notes for others
- 2026-12-23 09:07 pm: dispatched from main be2c74869.
