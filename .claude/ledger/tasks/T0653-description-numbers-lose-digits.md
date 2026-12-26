---
id: T0653
title: Description answers above 9223372036854775807 lose digits; message names the group instead of its length field
state: blocked
worktree: ../koopa-rs-t0526-plsql-binds
branch: t0526-plsql-binds
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.4
depends: [T0649]
started: 2026-12-26 11:16
progress: 80
actual_min: 21
updated: 2026-12-26 11:43
---

## Brief

Two leftovers of the re-review of 0eb39a925 (T0649, end of Review).

1. A number in an [[sql]] answer above TOML's largest integer is read as an f64 (crates/cobaltite-description/src/lib.rs:1537): 9223372036854775808 becomes 9223372036854776000, silently. Keep the digits of the text, or refuse it with a message that says to write it as a text. The same in Java; a test for each; docs/using/input en/zh/ja. Older than batch 280; a real database is not affected.
2. The message for a length field that is too short names the group `W`; it should name `W-L` or "the length field of W", run and Java.

High: a wrong value given silently, and a misleading message, in Pro*COBOL.

## Time

- 2026-12-26 10:35 → 2026-12-26 10:39 procobol-engineer (5 min)

- 2026-12-26 11:10 → 2026-12-26 11:15 reviewer (2 min of a review of four tasks)
- 2026-12-26 11:16 → 2026-12-26 11:28 procobol-engineer (13 min)

- 2026-12-26 11:40 → 2026-12-26 11:43 reviewer (1 min of a re-review of five tasks)

## Log

- 2026-12-26 10:13 pm: created.
- 2026-12-26 10:34 pm: dispatched from main 70a5b4c28 in t0526-plsql-binds, code first without the box (batch 281).
- 2026-12-26 10:39 procobol-engineer: started; a numeric item refuses a text, so the digits are kept exactly instead of a refusal.
- 2026-12-26 10:39 procobol-engineer: code, tests and docs written, not compiled; progress 80, the EC2 run is left.
- 2026-12-26 11:16 procobol-engineer: review fixes started
- 2026-12-26 11:28 procobol-engineer: review fixes written, not compiled: T0526-review.patch

## Result

Written, not compiled, uncommitted: `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/T0653.patch` (first of the four).

1. Numbers of a description keep all their written digits, up to 38 (`exact` in cobaltite-description/src/lib.rs and CobolDescription.java, read from the text by the span, no f64). "Write it as a text" was no way out: a numeric item refuses a text. Refused with the line, the same words in Java: an integer beyond 64 bits (says to add `.0`; Java took it silently before) and a number which needs more than 38 digits (was rounded).
2. The message names "the length field of W" for a VARCHAR and a group of VARRAW, run and Java.
Docs: docs/{,zh/,ja/}using/input/README.md#digits-of-numbers.

EC2 (needs EC2):
1. `ec2.sh t0526-plsql-binds 'cargo check --locked --workspace --tests'`
2. `ec2.sh t0526-plsql-binds 'cargo test --locked --no-fail-fast -p cobaltite-description -p cobaltite-interp --test described --test sql --test cics --lib'`
3. `ec2.sh t0526-plsql-binds 'cargo test --locked --no-fail-fast -p cobaltite-java --test descriptions --test sql'`
4. `ec2.sh t0526-plsql-binds 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile compiled_programs_do_what_run_does -- --nocapture'`

- 2026-12-26 11:10 pm: written; sent to review.
After the review (not compiled), in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/T0526-review.patch` (on T0526.patch; the fixes of all four tasks):
- cics.rs: `commarea` and `input` pass `source`; test `numbers_of_the_commarea_keep_their_digits_t0653` (tests/cics.rs).
- `1e400`, `100e2147483647` and exponents beyond an int: one refusal in run and Java (`TOO_MANY_DIGITS`), no uncaught exception; a mantissa of 0 is 0. Same cases in tests/described.rs and descriptions.rs.

EC2: as above, with the patch applied.

## Review

- 2026-12-26 11:15 reviewer (read-only, not compiled): **MUST-FIX**.
1. Does not compile: crates/cobaltite-description/src/cics.rs:535 (`values` of commarea) and :732 (`values` of an input) still call `items(key, item)`; lib.rs:1403 now takes `source` too (E0061). `commarea` and `input` need `source` from `cics()`. These are also the two readers of numbers which the patch missed: add a test with `values = { N = 123456789.123456789 }` for one of them.
2. Minor: `1e400` is refused by Rust as "floating-point number overflowed" (toml_edit value.rs:117) and by Java with the 38-digit text; `0e99999999999` is 0 in Rust and refused in Java. "The same in Java" in the docs is not exact there.
3. Minor: CobolDescription.exact: `stripTrailingZeros` throws ArithmeticException, which is not caught, for a number such as `100e2147483647` (scale overflow).
4. Minor: a number of more than 38 digits in `result-sets` still gives the general text (lib.rs:1256 replaces the message).
Checked: scale and digit count of Rust and Java equal for integers, decimals, exponents, negatives, underscores, trailing zeros; spans survive the clone in result-sets; message of the length field in run and Java; en/zh/ja.
- 2026-12-26 11:16 pm: review: T0626, T0569 PASS; T0653, T0526 MUST-FIX; sent back together. Bind size 32767 or the item's: probe now, decided in T0659.
- 2026-12-26 11:39 pm: written (fixes, T0656); sent to re-review.
- 2026-12-26 11:43 reviewer, re-review of T0526-review.patch (read, not compiled): **PASS**. All four points are fixed: `commarea` and `input` get `source`, with a test; the same words for 1e400; 0 with any exponent; ArithmeticException caught; digits message in result-sets.
- 2026-12-26 11:44 pm: re-review PASS; ready for the EC2 round (batch 281).
