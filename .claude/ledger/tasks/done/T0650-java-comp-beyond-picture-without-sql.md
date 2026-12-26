---
id: T0650
title: Java - COMP filled beyond its PICTURE without SQL gives a wrong number
state: merged
worktree: ../koopa-rs-t0650-java-comp
branch: t0650-java-comp
priority: high
owner: java-engineer
size: M
estimate_h: 1
depends: [T0649]
started: 2026-12-26 10:35
updated: 2026-12-26 14:59
progress: 100
actual_min: 39
claims:
  - crates/cobaltite-java
  - docs/translation/java.md
  - docs/zh/translation/java.md
  - docs/ja/translation/java.md
---

## Brief

COMP that gets more than its PICTURE without SQL (REDEFINES, group MOVE, a file record, LINKAGE) is wrong in Java: 4294967295 in 9(9) COMP becomes -1. Read only, not measured. High because the wrong result is silent.

- Same class: INSPECT TALLYING into a full S9(9) COMP-5 (T0649, Notes for others).
- First compare with run in a cross-check test. Then prefer the narrow fix: widen only items whose bytes can be filled otherwise (redefined, in a group that is moved or read, linkage), not every COMP; report how many expected Java outputs change.
- Micro Focus and IBM rules; tests name the TRUNC pages (HRCDRHCDIR73).

## Time

- 2026-12-26 10:35 → 2026-12-26 10:52 java-engineer (17 min)
- 2026-12-26 10:52 → 2026-12-26 10:59 reviewer (7 min)
- 2026-12-26 10:59 → 2026-12-26 11:07 java-engineer (8 min)

- 2026-12-26 11:07 → 2026-12-26 11:10 reviewer (3 min)
- 2026-12-26 11:10 → 2026-12-26 11:13 java-engineer (3 min)

- 2026-12-26 11:13 → 2026-12-26 11:14 reviewer (1 min)

## Log

- 2026-12-26 09:22 pm: created from T0649 (Notes). Not in batch 280.
- 2026-12-26 09:26 pm: from the review of T0649, add here: 9(5) to 9(9) COMP as a long at USQ097=unguaranteed is refused as STRING/UNSTRING POINTER (strings.rs:107) and in GO TO DEPENDING ON (statements.rs:1583); support or test and document. Check CALL between programs translated in separate runs with different USQ097 levels.
- 2026-12-26 10:34 pm: dispatched from main 70a5b4c28 in t0650-java-comp, code first without the box (batch 281).
- 2026-12-26 10:52 java-engineer: read what run does: `Number::get` reads all bytes of COMP, `put` cuts to the PICTURE; `put_integer` (counters) errors beyond the PICTURE for COMP and MF COMP-5, beyond the bytes for COMP-5 of IBM/GC; IBM intermediate results have the digits of the PICTUREs, so a filled item can end the run.
- 2026-12-26 10:52 java-engineer: code, tests and docs written, nothing compiled or run (box stopped). Uncommitted in the worktree; patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/java-281/T0650.patch` (21 files).
- 2026-12-26 10:52 java-engineer: found on the way and fixed: MF COMP-5 counters beyond the PICTURE went on in Java where run ends; displayBinary cut digits which run shows; a filled long as a subscript lost its high bits (4294967297 was occurrence 1).
- 2026-12-26 14:59 java-engineer: compiled, tested and committed with T0660 in 760489900; counts and what changed since the review are in the log of T0660.

## Result

- Commit 760489900 on t0650-java-comp, tested on EC2; golden and NIST are left to the merge test.
Blocked: needs EC2. Progress 70 % = code, tests and docs written; compiling, tests, fixes and commit are open.

- `src/filled.rs` + `Program::filled`: only items which something else than a stored number can set (REDEFINES, RENAMES, group MOVE, read record, EXTERNAL, pointer, LINKAGE, BY REFERENCE, RETURNING, used before set) get type and bounds of their bytes.
- IBM intermediate results: size error or end of the run as in run (`size_tests`, `HexFloat.limited`).
- Counters, POINTER, GO TO DEPENDING ON, subscripts and SEARCH with long items.
- Programs translated separately: they do not call each other (CALL of a program not given), so USQ097 levels never meet; documented and tested.
- Expected outputs: by grep no existing test pins text that should change (starting_values.rs pins `int counted`/`int afterShow`, which stay). Not measured. Generated Java does change for programs with such items: unsigned COMP of 4 bytes in LINKAGE or given BY REFERENCE becomes `long`, with more notes of lost digits.
- Not translated, as before: COMP under NOTRUNC. OCCURS DEPENDING ON / SEARCH with a count of 8 bytes stays refused.
- After the reviews: SUM and RANGE of a filled item limit each step as run does; they are refused only for the limited ARITHMETIC of Micro Focus without ON SIZE ERROR. Nothing is refused for a division: a `try` keeps the order of the two faults. A 16-byte binary number without a sign that needs its top bit ends the Java run (T0655).
- New tests: `tests/filled_binaries.rs` (16). Compatibility table: no row changes.

Commands:

    ec2.sh t0650-java-comp 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)|-->"'
    ec2.sh t0650-java-comp 'cargo test --locked --no-fail-fast -p cobaltite-java 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
    ec2.sh t0650-java-comp 'cargo test --locked -p cobaltite-rules --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked|error:"'
    ec2.sh t0650-java-comp 'COBALTITE_NIST_JAVA=1 cargo test --locked --release -p cobaltite-cli --test nist --no-fail-fast -- --nocapture'   # in the batch

Patches: `T0650.patch`, then `T0650-review1.patch`, then `T0650-review2.patch`, all in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/java-281/`; the worktree has all three, uncommitted.

Least certain, look here first: BINARY(9) and BINARY(16) in lowering, the forms in the OSVS, VSC2 and SUM/RANGE tests, `NONE23` pinned for RELATIVE KEY, SORT with ASSIGN in the pinned test, group VALUE HIGH-VALUES over COMP (may be refused by lowering), the pinned IBM/GC values of `intermediate_results_of_filled_items`, MF COMP-5 pinned as FAILED.
- 2026-12-26 10:52 pm: written; sent to review.
- 2026-12-26 10:59 reviewer: read against the code of run, nothing compiled or run; 3 must-fix, 1 should-fix, see Review.

## Review

By reading only: nothing was compiled or run. Paths under `crates/cobaltite-java/`. H is `01 H PIC 9(4) COMP. 01 HX REDEFINES H PIC X(2).` after `MOVE HIGH-VALUES TO HX` (65535).

MUST-FIX

1. `src/numbers.rs:604` `has_filled` is false for `Expression::Value`: silent wrong number, IBM. ADD, SUBTRACT and MULTIPLY without GIVING store `target op Value` (`cobaltite-ir/src/statements.rs:1435-1466`), so the filled operand is not seen and no size test is written.
   - `01 A PIC 9(4) VALUE 9999.` `MULTIPLY H BY A. DISPLAY A.` The form has 8 digits, 65535 * 9999 = 655284465: run ends (TooLarge), Java stores 4465.
   - Same: `ADD L TO A`, L 9(18) COMP with all bytes X'FF', A 9(18).
   - Fix: Value counts as filled when its operand is filled. Add tests of these stores.
2. `src/numbers.rs:604` and `:614`: `has_filled` is false for a function, and `bound` takes its PICTURE form, though ABS, MAX and MIN return the filled value. Silent wrong number, IBM.
   - `01 Q PIC 9(9).` `COMPUTE Q = FUNCTION ABS(H) * 3 ON SIZE ERROR DISPLAY 'SE' NOT ON SIZE ERROR DISPLAY Q END-COMPUTE.` The form has 5 digits, 196605 does not fit: run shows SE, Java shows 196605.
3. `src/statements.rs:21`: `use crate::stored::Format` is unused after the change of `varying`: a new warning.

SHOULD-FIX (loud, not silent)

4. Micro Focus with `$SET ARITHMETIC"OSVS"`: `COMPUTE Q = H * H. DISPLAY Q.` without ON SIZE ERROR. Run ignores the TooLarge, stores nothing and goes on; Java ends the run (`HexFloat.limited`). Skip the store, or refuse as `src/functions.rs:616` does. No test uses OSVS.

NICE

- `src/strings.rs`, unstring: with POINTER outside the text run leaves the tally; Java still counts `t + 0` and ends the run when the counter is already over its PICTURE.
- `tests/filled_binaries.rs`: `only_filled_items_have_the_type_of_their_bytes` never asserts a `long` for the filled item (W is unused); `filled_in_other_ways` names no page; `shown_and_in_eight_bytes`, `read_from_a_file` and most of `long_items_as_positions` compare run with Java but pin no value.
- No test: nested GLOBAL set by a group MOVE in an inner program, a filled COMP in a table, PERFORM TIMES and VARYING, EVALUATE, RELATIVE KEY, SORT RETURN.
- Doubt, not confirmed: COMP of more than 8 bytes keeps the bound of its PICTURE, and a MOVE to an equal item may not be cut.

Found right by reading: the ways to fill an item, `long` parameters on both sides of a call, overloads of the runtime, the hand-computed values, docs in three languages. CICS, DL/I, XML and screens are not translated.
- 2026-12-26 10:59 pm: 3 MUST-FIX, 1 SHOULD-FIX sent back.
- 2026-12-26 11:07 java-engineer: review points 1 to 4 and the listed NICE points written; nothing compiled or run. 1, 2: `has_filled`, `function_bound` and `find_too_large` match every kind of Expression and NumberFunction without a catch-all. 3: import removed. 4: the store is skipped as in run; with a division by an item it is refused, as the order of the two faults decides.
- 2026-12-26 11:07 java-engineer: doubt on COMP over 8 bytes confirmed by reading (its bound stayed that of the PICTURE, so a MOVE to an equal item was not cut); fixed, with a test (HRLHLHPDF40Q).
- 2026-12-26 11:07 java-engineer: second patch `T0650-review1.patch` (10 files); `git apply --check` passes on top of T0650.patch.

## Notes for others

- run (cobaltite-runtime, `Number::get`): an unsigned binary number of 16 bytes with the top bit set comes out negative, as it does not fit an i128. By reading, not measured; not in the claims of T0650. Java refuses it when the program runs.
- 2026-12-26 11:07 pm: fixes written (T0650-review1.patch); sent for re-review.
- 2026-12-26 11:10 reviewer: re-review of T0650-review1.patch: 2 must-fix, see "Review 2".

## Review 2

T0650-review1.patch, by reading only; nothing compiled or run. Paths under `crates/cobaltite-java/`. H is a filled `PIC 9(4) COMP`.

MUST-FIX

1. `tests/filled_binaries.rs`, `arithmetic_osvs_stores_nothing_hrcdrhcdir1a`: two statements of `others` do not lower with ARITHMETIC"OSVS", so `check_groups_by` panics and the test is red.
   - `COMPUTE Q = FUNCTION ABS(H) * 3`: an intrinsic function in an arithmetic expression is refused (`cobaltite-ir/src/os_vs.rs`, `walk`, `Expression::Function`).
   - `ADD L TO Q R`: 9(9) + 9(18) can have 19 digits before the point, more than the 18 of `MICRO_FOCUS` (`os_vs.rs`, `finished`).
   - `MULTIPLY H BY A` lowers, but its last operation stores directly with 12 digits, and 327675 fits: it does not reach the skipped store of a `with`. So no test reaches that branch.
   - The skipped store holds for every limited arithmetic of Micro Focus. Try the function and a store without GIVING with ARITHMETIC"VSC2" (`shape`, not `os_vs`), keeping within 18 digits, and name it in the docs, which speak of OSVS only.
2. `src/statements.rs:873`: the refusal of a division is not narrow. `01 Z PIC 9. LINKAGE: 01 H PIC 9(4) COMP. COMPUTE R = H / Z.` with OSVS: the quotient has 4 digits, the bound of H is 65536, so it is refused. Every COMP in LINKAGE or in a record which is read is filled, so ordinary programs which main translates are refused now.
   - The `try` a few lines above (for functions called once) already keeps the order of the two faults: `Functions.divisor` throws DivisionByZero, `HexFloat.limited` throws SizeError, each where it is computed. Take that path when `has_sizes && !divisors.is_empty() && refuses_division_by_zero()`, instead of the refusal.

NICE

- `src/functions.rs:353`: SUM and RANGE are refused also where `function_bound` is None, for example IBM `FUNCTION SUM(H FUNCTION SQRT(X))`, whose steps `within` limits already. For IBM limiting each step would do; only rules which ignore the size error need the refusal. Otherwise it needs 11 decimals or more beside a filled 9(18), which is rare.
- 16 bytes without a sign: ending the run is right, as a wrong number is worse. But the docs say the interpreter has "no room", not that it gives a negative number. That is a silent defect of run and needs a task of its own.
- `filled-relative-*` pins no value.

Settled: points 1 to 3 of the first review, the UNSTRING counter, `long w(`, COMP over 8 bytes. The matches over Expression and NumberFunction have no catch-all, and the bounds are right. Checked by hand and right: the numbers of the tests without GIVING, of functions (IBM and GC), of `several` with OSVS (7 7 7 7 9 9), of the other statements, of 9 bytes (3695) and of 16 bytes with a sign (-1). The refusals of SUM, RANGE and of the division are each reached by a test, and the docs name them in three languages.
- 2026-12-26 11:10 pm: 2 MUST-FIX of the re-review sent back.
- 2026-12-26 11:13 java-engineer: both MUST-FIX and the three NICE points of review 2 written; nothing compiled or run. The OSVS test keeps only statements which lower; VSC2 covers a function and MULTIPLY without GIVING; division tests pin both orders of the faults (also H / Z alone). `limited_steps` in functions.rs; SUM/RANGE pinned for IBM with and without ON SIZE ERROR.
- 2026-12-26 11:13 java-engineer: third patch `T0650-review2.patch`, on top of the other two.
- 2026-12-26 11:13 pm: second fixes written; sent for a last look.
- 2026-12-26 11:14 reviewer: T0650-review2.patch: PASS by reading, see "Review 3".

## Review 3

PASS. T0650-review2.patch, by reading only; nothing compiled or run.

- The statements of the OSVS and VSC2 tests lower: no function and nothing over 18 digits with OSVS; VSC2 uses `shape`, with 5, 8 and 12 digits. The pinned numbers are right by hand.
- Order of the faults of a division: Java computes the dividend with `HexFloat.limited` before the argument `Functions.divisor`, and limits the quotient last, as `value_of` and `divided_by` do. Both orders are pinned.
- SUM and RANGE: run limits each step to 30 less the decimals, not the first number alone; `limited_steps` does the same. With ON SIZE ERROR it goes through `compute_parts_checked`, which catches the size error.
- Refusals with VSC2: only SUM and RANGE without ON SIZE ERROR, where a step can have too many digits or no bound is known. Narrow, and reached by a test.
- RELATIVE KEY 4294967295: no such record, status 23 in `read_key_here` and in `KeyedFile.find`, for all three dialects.
- NICE: the refusal of NOT ON SIZE ERROR alone (statements.rs, `compute_checked`) now also covers SUM and RANGE, but its text names only ALL, ** and hexadecimal floating point, and no test reaches it that way.
- 2026-12-26 11:15 pm: last look PASS; ready for the EC2 round (batch 281).
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 14:59 pm: committed 760489900, green on EC2; two late changes reviewed again, the merge goes on in parallel.
- 2026-12-26 15:01 pm: re-review of 760489900 PASS; to batch 281.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
