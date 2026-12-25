---
id: T0341
title: "Literal separators under DECIMAL-POINT IS COMMA: parser reads each program's clause before parsing (case 4 of T0321)"
owner: grammar-engineer
priority: low
size: L
estimate_h: 3.5
actual_min: 62
progress: 100
state: merged
worktree: ../koopa-rs-t0341-dpc-separators
branch: t0341-dpc-separators
depends: [T0321]
claims: [cobaltite-core, cobaltite-parser, cobaltite-grammars]
evidence: T0321 Result and Notes for others; compatibility-notes.md Note 23
commits: [76178c229, d4b93582c]
finished: 2026-12-24 04:18
updated: 2026-12-24 04:35
---

## Brief

Case 4 of T0321: separators of numeric literals when DECIMAL-POINT IS COMMA is in force. The parser must know each program's clause before parsing. Plan in tasks/T0321-separator-open-cases.md. Split if over 3.5 h; golden full and all parser tests.

## Time
- 2026-12-23 23:52 → 2026-12-24 00:16 grammar-engineer (24 min)
- 2026-12-24 03:53 → 2026-12-24 04:18 grammar-engineer (25 min)
- 2026-12-24 04:22 → 2026-12-24 04:35 grammar-engineer (13 min)

## Log

- 2026-12-23 pm: created from T0321 Open.

- 2026-12-24 00:13 grammar-engineer: evidence: MF HRLHLHPDF205 (DPC exchanges comma/period in numeric literals; Special-Names clauses apply to contained source elements), ISO 2002 FCD 12.2.6 GR14 p.205, 12.2.3 GR1 p.191, 10.2 p.171, 8.3.1.2.2.1 r3 p.76; IBM 6.4 p.131; MF HRCDRHCDIRCG (NODPC-IN-SUBSCRIPT default). cobc 3.2 measured: with DPC 1,5 / ,5 / -,5 / 1 ,5 taken, 1,5,3 = 1,5+,3, 1.5 and 1.5E+0 refused; without DPC 1,2 = 1+2, ,5 = 5, 1,5E+0 refused; nested program inherits, next after END PROGRAM does not.
- 2026-12-24 00:13 grammar-engineer: code: core decimal_comma.rs (DecimalComma: comma/unknown token sets + per-program list for Kept), Parse::with_decimal_comma + decimal_point_is_comma, read_source shares one reading; grammars decimal_comma.rs pre-scan (programs by *-ID / END marker, nesting inherits, unexpanded COPY in header = unknown); natives decimalIsComma/decimalIsPoint; CobolPreprocessing.kg decimal/unsigned_decimal, Cobol.kg floatingPoint; wired in cobaltite-parser and cobaltite-backend parser.rs (backend outside claims, unclaimed by others; 4 lines). 3 tests in parser tests/dialects.rs + copybooks/DPC.CPY. progress 45 (code+tests written, not built).

- 2026-12-24 00:16 grammar-engineer: docs: Note 23 en/zh/ja (new DPC paragraph, cobc rows, open list), todo.md Separators of literals (DPC item replaced by the open comma-without-space / E(1,2) / directive-literal item). compatibility.md version tables unchanged: parse correctness, no support change, no manual added. Diagram specs/lists not touched.
- 2026-12-24 00:16 grammar-engineer: BLOCKED: EC2 box terminated (shut itself down ~00:03 during setup, see ec2.md log); first test run got "ssh: connect timed out". Nothing built or tested; nothing committed (no red commits). Changes are uncommitted in the worktree. progress 60 (code, tests, docs written; build + related tests + golden full + semantics/interp + check left, est. 1-1.5 h incl. fixes).

- 2026-12-24 04:10 grammar-engineer: resumed (box i-039ce285bac492085). PM review: limit stated in Note 23 en/zh/ja + new test the_decimal_point_of_a_copybook_by_itself_is_not_known. First run: 3/6 failed; cause: native name decimalIsComma collided with the SPECIAL-NAMES rule decimalIsComma of Cobol.kg (natives never called, all legacy). Renamed natives commaIsDecimalPoint/periodIsDecimalPoint. parser dialects decimal 6/6 ok. progress 75.

- 2026-12-24 04:18 grammar-engineer: EC2: cargo check --workspace --tests 0 warnings; core+grammars+parser+backend+kg+stage 46 binaries 488/0; COBALTITE_GOLDEN=full --release golden 3/3 + nist 5/5, no Skipped, no expectation changed; semantics+interp 57 binaries 1250/0; rules manual_pages 3/3. Committed 76178c229. target/tmp and target/release removed. progress 100.

- 2026-12-24 04:21 reviewer: 76178c229 reviewed (read-only). Confirmed: without DPC `ADD 1,2 TO A` was refused at lowering (cobaltite-ir operands.rs:542, comma not the point) and is now parsed as 1 and 2 and executed in MF/IBM/ISO/FUJITSU, pinned by the_decimal_point_is_the_one_of_the_program (!complains for all dialects) though HRLHLHCLANU904 makes a comma a separator only with a space after it: refuse outside GC now rather than leave it as todo "not reported". Doubts: E(1,2) with DPC runs as two subscripts for IBM/ISO/FUJITSU (pre-existing; IR check operands.rs:65 only for MF DPC-IN-SUBSCRIPT); Unknown case is acceptable as a stated limit (IR refuses a literal with the other point, operands.rs:441/542, so no wrong value), but Note 23 says "configuration section" while the scan marks any unexpanded or missing COPY before DATA/PROCEDURE DIVISION (FILE-CONTROL SELECT copybooks too); Kept compares only the per-program list. No other native/def name clash (16 natives vs kg defs). Backend 4 lines correct.

- 2026-12-24 04:35 grammar-engineer: review fixes d4b93582c: (1) comma between digits without DPC refused in all non-GC dialects, also non-strict (delimited excludes periodIsDecimalPoint , ++ digit; separated takes it when native commaSeparatesDigits: GC anywhere, MF/no dialect in subscripts per HRCDRHCDIRCG; dialect passed by decimal_comma_of); test a_comma_between_digits_is_no_separator. (2) IR operands.rs: with DPC E(1,2) refused outside MF/no dialect; test a_comma_between_digits_in_subscripts_with_decimal_point_is_comma (interp programs.rs, IBM/GC/ISO1985; Fujitsu has no run rules). (3) Note 23 en/zh/ja wording: any unexpanded/missing COPY before DATA/PROCEDURE DIVISION or PROGRAM-ID. (4) Kept::moved_to reuses a unit only if every item has the same decimal point old vs new (programs list removed); test a_parse_again_has_the_decimal_point_of_each_program (it would also pass with the old list key; the fix is structural). semantics types.rs values_of_conditions: VALUE 1,2,3 now refused by the parser, written with spaces. EC2: check 0 warnings; core/grammars/parser/backend/kg/stage/ir 48 binaries 490/0; golden full 3/3 + nist 5/5, no Skipped, no expectation changed; semantics+interp 57 binaries green after the types.rs fix; manual_pages 3/3.

## Result
- 76178c229 + d4b93582c (branch t0341-dpc-separators, on main 84d7f25b8). See the two log lines above for content and tests.
- Outside listed claims (unclaimed by others): cobaltite-backend parser.rs (4 lines), cobaltite-ir operands.rs (E(1,2) refusal), cobaltite-interp tests/programs.rs, cobaltite-semantics tests/types.rs.
- Docs: Note 23 en/zh/ja, todo.md (open: literals of COPY/REPLACE/directives take either point). compatibility.md tables unchanged.

## Notes for others
- 2026-12-23 23:52 pm: dispatched from main 84d7f25b8 (box up).
- 2026-12-24 00:16 pm: code written, untested/uncommitted; blocked on a box. Review later: "clause unknown -> both decimal points as before" (copybook alone, unexpanded COPY in CONFIGURATION) must be a stated limit, not a hiding fallback.
- 2026-12-24 03:52 pm: box i-039ce285bac492085 up; resumed for testing.
- 2026-12-24 04:18 pm: 76178c229 verified (trailer, clean); review dispatched.
- 2026-12-24 04:22 pm: decision on review: fix before merge: (1) regression, `ADD 1,2` without DPC now runs as two literals in non-GC dialects: refuse outside GC (HRLHLHCLANU904), test; (2) with DPC, E(1,2) as two subscripts in IBM/ISO/FUJITSU: refuse like the MF DPC-IN-SUBSCRIPT check (operands.rs:65), test; (3) Note 23 wording: every unexpanded COPY before DATA/PROCEDURE, copybook not found, COPY before PROGRAM-ID; (4) Kept reuse: include which program each literal belongs to in the key, or test that it cannot reuse wrongly.
- 2026-12-24 04:35 pm: d4b93582c verified (trailer, clean); all 4 review points fixed; values_of_conditions input changed from VALUE 1,2,3 to 1, 2, 3 because the former is now refused (HRLHLHCLANU904), test intent kept; ready-to-merge.
- 2026-12-24 05:12 pm: merged in batch 234 (main b151c0c06, pushed).
