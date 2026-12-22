---
id: T0274
title: "Shift_JIS two-code characters: refuse EXEC SQL text that would change; DO CALL literal and ENTRY MAPNAME through strict bytes; X'8790' tests"
owner: procobol-engineer
priority: high (Japanese)
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0274-sjis-two-code-paths
branch: t0274-sjis-two-code-paths
depends: [T0252, T0264]
claims: [crates/cobaltite-ir/src/sql.rs, crates/cobaltite-ir/src/entries.rs, crates/cobaltite-description/src/sql/oracle.rs, cobaltite-java sql text]
evidence: [tasks/done/T0270-sjis-two-code-literals-audit.md Result; GUID-372A5104]
updated: 2026-12-23
---

## Brief

From T0270 (Result has minimal programs and lines):
1. EXEC SQL statement text goes to Oracle as Unicode unchecked (ir/src/sql.rs:770, description/src/sql/oracle.rs:401, Java the same). When the text holds a character whose code would change (X'8790'→X'81E0', X'ED40'→X'FA5C') and the database carries bytes in the client's set, refuse at execution with the character and both codes named (until T0273 keeps source bytes). Rust and Java equal, cross-check test.
2. WHENEVER ... DO CALL 'literal' puts UTF-8 bytes in the name (ir/src/sql.rs:843): go through the strict source-encoding bytes.
3. ENTRY with MAPNAME uses from_utf8_lossy (ir/src/entries.rs:41): strict, refuse invalid.
4. Add NEC row 13 (X'8790') cases beside the X'ED40' test (interp/tests/sql/cases.rs:5331) and in IR literal tests.
Docs input.md/compatibility.md en/zh/ja.

## Time

## Log

- 2026-12-23 pm: created from T0270.

## Result

## Notes for others
- 2026-12-23 06:01 pm note (from T0263 Notes): the IR and Java write the currency string as UTF-8 bytes (ir lower.rs:1943, java data.rs:1225); write it in the source encoding bytes (strict), with a Shift_JIS test. Added to this task; claims widened to those two lines.
- 2026-12-23 06:13 pm: dispatched from main 626fdc19d (box up).
