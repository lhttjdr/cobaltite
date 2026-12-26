---
id: T0648
title: "Pro*COBOL, Micro Focus rules with TRUNC\"ANSI\" (the default): an SQL number of 10000 to 32767 into PIC S9(4) COMP is refused"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 22
progress: 100
started: 2026-12-26 06:09
state: merged
updated: 2026-12-26 10:10
worktree: ../koopa-rs-t0632-method4-indicators
branch: t0632-method4-indicators
commits: a44ec663d 0eb39a925
depends: T0647
claims: as T0647, same agent; crates/cobaltite-rules/unspecified/sql.toml (USQ097)
---

## Brief

Left by T0647. Oracle writes a 2-byte integer into the item from outside COBOL, so TRUNC of a COBOL statement may not apply. Find what the pages say: Pro*COBOL 4-5, 4-31 and its messages for range (ORA-01455, SQL-02xxx), the generated MOVE if any; Micro Focus TRUNC (HRCDRHCDIR73: which statements it governs), Database Access on COBSQL and COMP host variables, on values beyond the PICTURE. Settled: do it. Not settled: point USQ097, refuse by default, `unguaranteed` = the value whole in the bytes. For columns, indicators and lengths; run, compiled, Java; two levels; docs en/zh/ja.

## Time

- 2026-12-26 06:09 → 06:24 procobol-engineer (15 min)
- 2026-12-26 08:28 → 08:33 procobol-engineer (5 min)
- 2026-12-26 08:38 → 08:40 reviewer (2 min, T0647 rework included)

## Log

- 2026-12-26 06:24 procobol-engineer: pages and web searched (docs/evidence/sql.md): what is stored is settled, what the program sees is not, so USQ097. Stopped by the usage limit.
- 2026-12-26 08:33 procobol-engineer: written with the MUST-FIX of T0647, uncommitted, not compiled. Patch C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/procobol-280/T0648.patch on T0647-review.patch; it holds both, as they are one function. Progress 85: the EC2 run is left. Blocked: needs EC2.
- 2026-12-26 08:49 procobol-engineer: MUST-FIX 1: Java types COMP by its bytes at `unguaranteed`, see T0649 (patch, tests, time, EC2 commands). Not compiled.
- 2026-12-26 10:10 procobol-engineer: tested on EC2 and committed as 0eb39a925 (vendor/oracle: a44ec663d). Numbers, found defects and time: T0649.

## Result

A number beyond the PICTURE of COMP but within its bytes is the point USQ097: refused by default and at `measured`, whole at `unguaranteed`; columns, indicators, length fields, tables, groups, blocks, CALL, descriptors; rules of IBM (TRUNC(STD)) too.

- Code: `oracle_integer` (cobaltite-description/src/sql.rs), `oracleInteger` (CobolSql.java), in `give` for Pro*COBOL only. `beyond_picture_only` is gone.
- Tests: `numbers_beyond_the_picture_of_comp_usq097_4_5_4_31_9_2` (run, Java), the two indicator tests of -2, `integer_beyond_the_picture_of_comp_4_5_4_31_9_2_hrcdrhcdir73`, compile/sql-oracle-comp-whole-mf and -comp-refused-mf.

EC2 commands (one run for all tasks of this worktree; filter `test result|FAILED|panicked|error:|overflow|signal`):

1. `ec2.sh t0632-method4-indicators 'cargo check --locked --workspace --tests'`
2. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-description'`
3. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql --test described --test micro_focus --test cics'`
4. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified'`
5. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile compiled_programs_do_what_run_does -- --nocapture'` (the filter `sql` of the earlier lists matches no such test; `Skipped` means no native options)
6. once 1 to 5 pass: `ec2.sh t0632-method4-indicators 'tools/oracle-test.sh'`

## Notes for others
- 2026-12-26 06:09 pm: created from T0647; batch 280. Affects downstream programs with COMP and neither NOTRUNC nor MAKESYN.
- 2026-12-26 08:30 pm: agent stopped by the usage limit (06:2x to 08:30, downtime); resumed.
- 2026-12-26 08:33 procobol-engineer: for the PM, a possible defect, read and not tested: Java bounds a COMP item by the digits of its PICTURE (`field_type`, cobaltite-java/src/numbers.rs:261), so arithmetic with a COMP holding more, now possible at `unguaranteed`, could overflow a Java int. Outside the claims, not changed.
- 2026-12-26 08:33 procobol-engineer: for the PM: pages speak against the refusal of unsigned items (see T0647, Log).
- 2026-12-26 08:50 pm: written; sent to the Pro*COBOL reviewer (T0648.patch, T0647-unsigned.patch).

## Review

- 2026-12-26 08:40 reviewer: **MUST-FIX** (T0648.patch, with T0647-unsigned.patch on top; by reading only, nothing compiled or run). The points of T0647 are in its file.

Must fix:

1. Java gives a wrong number at `USQ097=unguaranteed`. `field_type` (cobaltite-java/src/numbers.rs:261) types a `Repr::Binary` item by the 9s of its PICTURE, so `PIC 9(9) COMP` is a Java `int`, and `decoded` (stored.rs) ends in `.intValue()`: 4294967295 becomes -1, 3000000000 becomes -1294967296 and 2147483648 becomes -2147483648, in what is shown and in what INSERT sends. This is no longer only the possible overflow of your note: a new test meets it, `unsigned_comp_is_a_2_or_4_byte_unsigned_integer_readme_8_0_5_w28_4_5` with `COMP`, which cobaltite-java/tests/sql.rs also runs. Arithmetic has the same cause (`max` is 9999 for `S9(4) COMP`). Either the type and the bounds go by the bytes for such items, or Java refuses the level for them before running; with a test.

Checked and right:

- USQ097 is reached at the default, at `measured` and at `unguaranteed` by a column (2, 4, 8 bytes, unsigned too), a group, indicators and the length field of a VARCHAR. Table, block, CALL and descriptor are run at `unguaranteed` only; all go through the same `give`.
- The refusal comes before the write of that item, in Rust and Java. Earlier items of the same row are written, but the run ends there.
- Outside Pro*COBOL `give` is unchanged (`self.oracle`, `program.statement.oracle`); CALL, CICS and OpenESQL have tests now.
- Counts: 371 points, 70 of SQL, 33 of scope SQL, last USQ097; inventory row; three rows in Unspecified.java. Docs en, zh and ja agree.
- LLVM bounds `Repr::Binary` by its bytes, so compiled programs are not hit by point 1. No compile error seen in Rust or Java.
- 2026-12-26 08:56 pm: 3 MUST-FIX of the review sent back, with T0649 (same cause).
- 2026-12-26 09:22 pm: fixes written (T0649.patch); sent to the Pro*COBOL reviewer.
- 2026-12-26 08:53 reviewer: my MUST-FIX points are settled by T0649.patch: **PASS** (by reading; see the Review of T0649, time counted there).
- 2026-12-26 09:26 pm: review PASS; ready for the EC2 round.
- 2026-12-26 10:13 pm: re-review of the late fixes PASS; in the full test of batch 280.
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
