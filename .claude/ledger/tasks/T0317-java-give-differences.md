---
id: T0317
title: "Java description give: JUSTIFIED RIGHT, pointer/float items refused, 'initialized' zeroes numeric-edited (as Rust)"
owner: java-engineer
priority: medium
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0317-java-give
branch: t0317-java-give
depends: T0299, T0312
claims: crates/cobaltite-java runtime (CobolSql/CobolDescription give paths), java sql tests
evidence: tasks/T0299-java-description-texts.md (Result)
updated: 2026-12-23
---

## Brief

T0299 found three places where Java's description `give` differs from the Rust interpreter (given.rs give_in): JUSTIFIED RIGHT is ignored; pointer and floating items accept text that Rust refuses; `rest = 'initialized'` does not zero numeric-edited items. Make Java do what Rust does, with cross-check tests (run vs Java) for each, citing the description-file docs/manual pages Rust's behaviour rests on. Docs en/zh/ja if java.md lists differences.

## Time
- 2026-12-23 11:49 → (open) java-engineer

## Log

- 2026-12-23 pm: created from T0299 Result.
- 2026-12-23 11:49 java-engineer: started; scope = 3 brief items + 5 relayed notes (unknown-param msg/ExceptionInInitializerError, Å helper order, EXTERNAL unused, parm area 2+len, checkUnknown after T0315).
- 2026-12-23 12:15 java-engineer: estimate: size S/1 h is too small for 8 items (parameters fill needs the interpreter's item set: kinds, tables, other areas); remaining about 4 h.
- 2026-12-23 12:20 java-engineer: Å "order dependence" found: not the helpers. T0313's lone copy had U+00C5 (editor NFC of U+212B ANGSTROM SIGN, which Shift_JIS has as X'81F0'); names_client() keeps U+212B, so "Å is not defined". New test class_names_refused_in_a_thread_of_their_own_clbase06 (fresh thread, \u{212B} escapes); with U+00C5 reproduced the failure on EC2.
- 2026-12-23 13:25 java-engineer: commit 226167654: parameters from IR data items (kinds/tables/BASED/ZERO bytes) → JUSTIFIED, pointer/float, initialized numeric-edited + tables, numbers, subscripts, other-area/later-parameter refusals, names as Java strings (unknown-param msg whole); data.rs makes unused EXTERNAL records (interp does at load); CobolUnit unwraps ExceptionInInitializerError. Also touched (outside narrow claim, needed): procedures.rs, data.rs, apps/cobaltite-cli/tests/unit_test.rs. EC2: cargo check workspace --tests 0 warnings; cobaltite-java all 24 result lines green (before data.rs); messages external 2/2; unit_test external 1/1; new tests fail without the fixes (verified). NIST Java not run (batch). progress 70.

## Result

## Notes for others
- 2026-12-23 10:41 pm: from T0312 (tasks/T0312-java-external-longer-record.md): after T0299+T0312 merge, make tests/messages_in_source_encoding.rs check the full unknown-parameter message on the Java side too; CobolUnit.java runner should handle ExceptionInInitializerError like the generated main.
- 2026-12-23 11:09 pm: from T0313: cobaltite-java test helpers depend on order (the Å refusal case fails alone in a new thread: "Å is not defined"); find and fix.
- 2026-12-23 11:19 pm: from T0312: Java creates an EXTERNAL record only in programs that use it; check whether the interpreter creates it for unused declarations too (a later longer description would then fail there); make Java match, cross-check test.
- 2026-12-23 11:26 pm: from T0299: Java parm area is the whole parameter, the interpreter gives only 2+length bytes (reading beyond fails there); make Java match.
- 2026-12-23 11:48 pm: dispatched from main 17fa24f09.
- 2026-12-23 11:48 pm: from T0315: Java Cobol.checkUnknown names the marked field (ORASTXTL) instead of the group being read (ORASTXT) and prefixes a file position; make it match the interpreter and take oraca_groups_with_orastxtc_not_known_8_22 off NOT_YET in java tests/sql.rs (after T0315 merges; branch from main then).
