---
id: T0649
title: Java - arithmetic on COMP holding more than its PICTURE
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.5
actual_min: 50
progress: 100
started: 2026-12-26 08:41
updated: 2026-12-26 10:12
depends: T0648
worktree: ../koopa-rs-t0632-method4-indicators
branch: t0632-method4-indicators
commits: a44ec663d 0eb39a925
claims: crates/cobaltite-java/src/{numbers,statements,strings,hexadecimal,functions,lib}.rs, Cobol.java, CobolSql.java; cobaltite-java/tests/{micro_focus,gnucobol}.rs; with T0647: cobaltite-description/src/sql.rs, interp/tests/sql/cases.rs, sql docs
---

## Brief

Java bounds a COMP item by the digits of its PICTURE (`field_type`, crates/cobaltite-java/src/numbers.rs:261). COMP under NOTRUNC, COMP-5, or USQ097 at `unguaranteed` can hold more, so arithmetic could overflow a Java int. Read only, not measured. Check with a cross-check test (S9(4) COMP-5 = 32767 and S9(9) COMP-5 = 2147483647 in ADD, MULTIPLY, COMPUTE); fix it if it differs from run, close it with the test if not. If a wrong result is confirmed under Micro Focus rules, raise to high.

## Time

- 2026-12-26 08:41 → 08:49 procobol-engineer (8 min, with the MUST-FIX of T0647 and T0648)
- 2026-12-26 08:50 → 08:53 reviewer (3 min)
- 2026-12-26 10:11 → 10:12 reviewer (1 min, re-review of the commits)
- 2026-12-26 09:32 → 10:10 procobol-engineer (38 min, EC2 runs and fixes for all 8 tasks)

## Log

- 2026-12-26 08:45 pm: created from T0648 (Notes).
- 2026-12-26 08:56 pm: confirmed by reading in the review of T0648 (9(9) COMP 4294967295 becomes -1), so high; same agent, batch 280.
- 2026-12-26 08:49 procobol-engineer: written, uncommitted, not compiled. Patch C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/procobol-280/T0649.patch on T0647-unsigned.patch. Progress 85: the EC2 run is left. Blocked: needs EC2.
- 2026-12-26 10:10 procobol-engineer: EC2, for all 8 tasks. cargo check --workspace --tests: 0 warnings. No database: interp, ir, rules, java whole, compile (331 programs) 2193/2193; 13 test files of cobaltite-cli, semantics, description, native, runtime 663/663. Oracle, tools/oracle-test.sh --no-fail-fast on both databases: 150/150 (description 98, oracle 44, oracle_sjis 8); vendor/oracle util 3/3. Not run: golden full, NIST, the other files of cobaltite-cli. Fixed on the way, for the re-review: (1) vendor/oracle read_digits overflowed for a number of 19 digits or more, 9223372036854775807 from a host variable panicked; (2) run ended with "an intermediate result has too many digits" by the rules of IBM for COMP beyond its PICTURE at USQ097 unguaranteed: intermediate results have the digits of COMP-5 there (fill_binaries, cobaltite-ir operands.rs, lower.rs); (3) Java: null pointer in SQLADR, SQLNUL, SQLPRC, SQLGLM since T0648 (isOracle, CobolSql.java); (4) a type error in ir/sql.rs. Tests changed: a_length_field_out_of_range_before_a_block_t0571 expects USQ096 with length 0 at the default level (T0634); W not W-L in the message for a VARCHAR; 9223372036854776000, as TOML reads the number of the answer as a float.

## Result

Java types and bounds a binary item by its bytes wherever it can hold more than its PICTURE; stores of COBOL into COMP are still cut to the PICTURE.

- `field_type` (numbers.rs): COMP-5 and MAKESYN went by the bytes already; COMP does when a statement of the translation has USQ097 at `unguaranteed` (`fill_binaries`, set in lib.rs for all programs translated together, as CALL passes items on). Other programs keep their types. `largest_stored` keeps the bound of stores.
- Unsigned 8 bytes (COMP-5, and COMP at that level) are a BigDecimal; refused before. DISPLAY shows 20 digits of it by the rules of IBM and GnuCOBOL, as run does.
- The lowest number of 4 or 8 bytes: `- F` and FUNCTION ABS overflowed an int, `MOVE -2147483648` to S9(9) COMP-5 gave Java which does not compile, and `Cobol.fits` took the lowest long as fitting. Fixed; found by reading, also without SQL.
- COMP under NOTRUNC stays refused at translation (rules.rs, test in NOT_YET).
- Tests: `arithmetic_with_what_binary_items_hold_4_5_hrlhlhclanu943` (run, Java; COMP-5 by both rules, MAKESYN, COMP at the default and at `unguaranteed`), `arithmetic_with_all_the_bytes_of_comp_5_hrlhlhclanu943` (micro_focus.rs, no SQL), `unsigned_comp_5_of_8_bytes` (gnucobol.rs; replaces the refusal pinned there).

EC2 commands, in this order for all tasks of the worktree (filter `test result|FAILED|panicked|error:|overflow|signal`):

1. `ec2.sh t0632-method4-indicators 'cargo check --locked --workspace --tests'`
2. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-description'`
3. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql --test described --test micro_focus --test cics'`
4. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-java'` (all of it: the types of fields changed)
5. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile compiled_programs_do_what_run_does -- --nocapture'`
6. once 1 to 5 pass: `ec2.sh t0632-method4-indicators 'tools/oracle-test.sh'`

## Notes for others

- 2026-12-26 08:49 procobol-engineer: for the PM, read, not tested: a COMP item which gets more than its PICTURE without SQL (REDEFINES, a group MOVE, a file, a CALL) still has the Java type of its PICTURE, so `PIC 9(9) COMP` with 4294967295 becomes -1. A fix for all programs would change the generated type of every unsigned 9(5) to 9(9) COMP to long.
- 2026-12-26 08:49 procobol-engineer: read, not tested: counting (INSPECT TALLYING) in S9(9) COMP-5 at 2147483647 adds in an int (`counted_on`, strings.rs).
- 2026-12-26 09:22 pm: fixes written (T0649.patch); sent to the Pro*COBOL reviewer.

## Review

- 2026-12-26 08:53 reviewer: **PASS**, no MUST-FIX. By reading only: nothing compiled or run (T0649.patch on T0647-unsigned.patch).
  - The 3 MUST-FIX of T0647/T0648 are settled: COMP goes by its bytes at USQ097 `unguaranteed`; `PIC 9(18) COMP-5` is a BigDecimal; note 4 of 19c and 26 stands on the COMP rows of docs/evidence/sql.md (en, zh, ja).
  - Coverage: the flag is global over all programs translated together (nested and called), so REDEFINES and parameters are included; FETCH and EXECUTE of Method 4 are `Operation::Sql`. Stores into COMP are still cut to the PICTURE. Types of other programs change only for unsigned COMP-5 of 8 bytes.
  - Expected numbers of the new tests worked out by hand: they agree, the DISPLAY widths of Micro Focus (digits of the PICTURE + 1) included.
  - NICE 1: at `unguaranteed`, `PIC 9(5)` to `9(9) COMP` is a long, so Java now refuses it as POINTER of STRING/UNSTRING ("too many digits", strings.rs:107) and in GO TO DEPENDING ON (statements.rs:1583); it translated before. An honest refusal, as for COMP-5 today, but no test or doc says so. Unsigned 8 bytes are refused in INSPECT TALLYING (`counted_on`) too.
  - Doubt: programs translated in separate runs with different levels of USQ097 get different Java types for the same COMP parameter; how CALL then behaves was not checked.
- 2026-12-26 09:26 pm: review PASS; ready for the EC2 round.
- 2026-12-26 10:12 reviewer: commits a44ec663d and 0eb39a925 against the reviewed state (T0649.tree): **PASS**, nothing blocks the push. Read the whole difference (10 files) and the logs of the runs; nothing run by me.
  - read_digits: `check_number_format` throws the value away and the text is bound whole, so no number changes. The parsers of intervals and timestamps use the value too: a field of 20 digits or more was garbage (release) or a panic (debug) before and is garbage still; not from this change.
  - Intermediates: only with Pro*COBOL and USQ097 accepted, which is `unguaranteed` alone (no measurement); set anew at each lowering. Java and compiled programs get the same forms, as they come from the same lowering.
  - `isOracle()`: SQLLIB routines have no statement; false there is the behaviour from before these tasks. All 18 tests of cobaltite-java --test sql which failed in java.txt pass in t2.txt (281 of 281).
  - T0571 with length 0 at the default: follows from USQ096 (T0634), and `unguaranteed` still has the old result.
  - NICE 1: "10000 into W, whose 2 bytes hold it but whose PICTURE is too short ... COMP-5 takes it" is wrong for a VARCHAR: W is a group, the item is its length field W-L. Name W-L, or "the length field of W" (run and Java).
  - NICE 2: a number of an answer above the largest integer of TOML is read as an f64 (cobaltite-description/src/lib.rs:1537), so digits beyond about 17 are lost without a word: 9223372036854775808 becomes 9223372036854776000. Only the answers of a description; a NUMBER of a real database comes as text. Older than these tasks, not stated in docs/using/input. Refuse such a literal or take it exactly.
- 2026-12-26 10:13 pm: re-review of the late fixes PASS; in the full test of batch 280.
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
