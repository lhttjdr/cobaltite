---
id: T0782
title: Pro*COBOL - the line COMP-5= of the pcbcfg.cfg that Oracle ships on Windows is refused, so with ORACLE_HOME set every program stops
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.8
actual_min: 63
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0782-comp5
branch: t0782-comp5
depends: [T0746]
claims: [COMP5 option]
commits: [04f46e7b5]
---

## Brief

Since T0746 the file under ORACLE_HOME counts. Its line `COMP-5=` is refused with a message, so every Pro*COBOL program on such a machine needs CONFIG= or a changed file. Find what the option does (Pro*COBOL guides for Windows, all versions; COMP5 in the options table; release notes) and carry it out; where a page settles that a value changes nothing that Cobaltite writes, take it. Docs: the worked example of the guide changes then.

## Time

- 2026-12-27 02:55 → 03:08 (13 min), code first; search before that in the same session.
- 2026-12-27 03:18 → 03:25 (7 min), the review findings, code first.
- 2026-12-27 03:31 → 03:46 (15 min), the second review, code first.
- 2026-12-27 03:47 → 03:48 (1 min), two open points, code first.
- 2026-12-27 04:16 → 04:41 (25 min, usage limit) procobol-engineer, on the box
- 2026-12-27 08:01 → 08:02 (1 min), state of the runs and patches, box off.

## Log

- 2026-12-27 01:45 pm: created from the report of T0746.

- 2026-12-27 02:55 pm: dispatched, code first (box off).

- 2026-12-27 03:08 procobol-engineer: written, not compiled, no test run; needs EC2. Saved in patches/T0782.patch (on 138c32b26).

- 2026-12-27 03:27 procobol-engineer: the five review findings done, patches/T0782.patch refreshed; not compiled, no test run; needs EC2.

- 2026-12-27 03:46 procobol-engineer: the point of the second review is done (UDT053), patches/T0782.patch and T0775.patch refreshed (T0775: only context shifted); not compiled, no test run; blocked: needs EC2.

- 2026-12-27 03:48 procobol-engineer: EVALUATE against a group is caught; EXEC CICS and EXEC DLI have tests; both patches refreshed; not compiled, no test run; blocked: needs EC2.

- 2026-12-27 03:50 pm: third review PASS; waits for the EC2 round.

- 2026-12-27 04:16 pm: box up; test and commit.

- 2026-12-27 08:02 procobol-engineer: blocked, needs EC2: one Oracle test is red, cause unknown. Nothing committed. Runs of 04:16 to 04:45, T0782 and T0775 together in the worktree on 138c32b26:
  - Green: `cargo check --locked --workspace --tests` without warnings; cobaltite-rules, cobaltite-project, cobaltite-semantics (40 programs; manual_pages after its fix); cobaltite-interp sql, cobsql, cics, dli; cobaltite-java sql, unspecified (Unspecified.java as generated); cobaltite-cli input 54/54 after its fix, settings, rules, json, project, unspecified; with Oracle (AL32UTF8 only: COBALTITE_ORACLE_JA16SJIS was not set, so the parts for JA16SJIS skipped themselves): settings 9/9, oracle 54 of 55.
  - Red: `the_column_of_an_error_in_sql_of_a_block_t0626` (apps/cobaltite-cli/tests/oracle.rs:5539), database in AL32UTF8. Its message, which names the case and run or Java, was only in o.log on the box and was not read before the box went off. The program sets no COMP5, and `native_binaries` and `refuse_bytes_of_areas` do nothing without it, so this change is not the likely cause; that is by reading only. Not known whether it is red on main.
  - Fixed on the box, no change of behaviour: a line over column 72 in the test pro_cobol_comp5_and_the_sqlca_cpe1742952510998 (input.rs); GUID-2A80FF01 named in the comment of comp5_of_pcbcfg_a96113_04_2_2 (rules/src/oracle.rs). Both are in the refreshed patches/T0782.patch; T0775.patch goes on top; the two give the tree of the worktree exactly.
  - Next: that test alone, its message kept, under the lock of the slot task. Red again: the same test on main.
  - Not run: the Oracle parts for JA16SJIS, golden, NIST, the full suite.

- 2026-12-27 10:25 procobol-engineer: committed with T0775 as 04f46e7b5 (branch t0782-comp5, on 138c32b26). Oracle suite with both character sets, no part skipped, ~/logs/t0782-suite.log: description 104 + 14, oracle 55/55, oracle_sjis 9/9, settings 9/9. the_column_of_an_error_in_sql_of_a_block_t0626 green alone and in the suite; the red of 04:45 did not come back, its cause stays unknown (message lost). It was not run without T0782, as it was not red again. The listeners logged no refusal this time.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Compiled and tested, not committed; one Oracle test is red (Log).

- COMP5=YES (`COMP-5= yes`) is carried out: COMP, COMP-4, BINARY items and the -LEN of VARYING become COMP-5 (`pro_cobol::native_binaries`). Which items: the option DECLARE_SECTION (26, 14.8.12; 10.2, 2-14), the same in wsr1742952511382. Not those in COPY copybooks (26, 2.2.8).
- Refused: COMP5=NO where it counts (A96113-04, 2-2 does not say what happens), COMP5 inline, with YES scaled binary items (4-13 against wsr1742952511382) and COMP items with another USAGE by a directive or a number of bytes.
- Behaviour change: with a pcbcfg.cfg which has `COMP-5= yes` programs run, and the bytes of COMP items are reversed against a machine without the file (REDEFINES, group moves, file records). The guide says so and how to override.
- settings.rs: POST with MODE=ANSI is compared as a whole (last line 100 for 1403).
- EC2, with both patches applied (T0782.patch, then T0775.patch):
  - `cargo check --locked --workspace --tests`
  - `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-project -p cobaltite-semantics` (has manual_pages)
  - `cargo test --locked --no-fail-fast -p cobaltite-interp --test sql --test cobsql`
  - `cargo test --locked --no-fail-fast -p cobaltite-java --test sql`
  - `cargo test --locked --no-fail-fast -p cobaltite-cli --test input --test settings --test rules --test json --test project`
  - then the Oracle suites, `tools/oracle-test.sh`
- Least certain until run: `COMP-4 (2)` in the test comp5_refused_items (parser without a dialect), POST with MODE=ANSI.

### After the review

Not compiled, no test run. New in the patch:

1. The -LEN of VARYING is converted in every section; test comp5_outside_the_declare_section_guid_5ebbe48c.
2. No page found which says that YES converts the SQLCA, ORACA, SQLDA or SQLCODE outside a Declare Section (search in docs/evidence/sql.md). Guide and code call it an inference: 10.2, 8-5 ("must be declared outside the Declare Section") and 19c, F.1.2. Net Express 3.0 to 5.1, dbcsql.htm, leaves the conversion of the SQLCA to MAKESYN. By what the item is: a descriptor is a group with SQLDNUM and SQLDFND, SQLCODE only where it is a status variable (10.2, Tables 8-5, 8-6); the name SQLDA no longer counts. Tests for ORACA, SELDSC, BNDDSC, SQLDA and SQLCODE.
3. Test with $SET COMP"DISPLAY". By reading also found and changed: an item which MAKESYN had made COMP-5 would have been refused with COMP5=YES.
4. Test of an empty COMP-5= (file and line); the guide says `COMP-5= yes | no`.
5. MAKESYN "COMP-5" = "COMP" in the message and the guide, with an example; the CLI test runs it, and checks that the three guides quote the message.
- Least certain until run: $SET MAKESYN with the copybook in the CLI test, a COMP SQLDA in oracle_method_4_length_fields.

### Review

2026-12-27, reviewer, by reading only (nothing compiled or run): **RETURNED**.

1. Confirmed, crates/cobaltite-semantics/src/pro_cobol.rs:383: with DECLARE_SECTION=YES (or MODE=ANSI) the -LEN of a `PIC X(n) VARYING` outside a Declare Section stays COMP, without a word. The page the function quotes says "All data items generated by the precompiler will be declared as COMP-5" (10.2, 2-2), with no limit to the Declare Section; the guide says the -LEN "is COMP-5 too". Case: MODE=ANSI, COMP5=YES, `01 V PIC X(3) VARYING` outside, MOVE 2 TO V-LEN: V(1:2) is X'0002', by the page X'0200'. Convert it, or refuse it with the reason; test it (the test has V only inside).
2. Confirmed, docs/using/input/procobol-options.md:253 (zh, ja too): that SQLCA, ORACA, SQLDA and SQLCODE outside a Declare Section are converted with DECLARE_SECTION=YES is given with 14.8.12, 2-14 and wsr1742952511382. None says it; wsr1742952511382 says the option limits the conversion to the Declare Section. The code infers it from F.1.2. Say that it is an inference and cite F.1.2. By that reasoning a descriptor named SELDSC or BNDDSC is converted too, but the code goes by the name SQLDA. Only SQLCA has a test; ORACA, SQLDA and SQLCODE have none.
3. Test missing: a USAGE changed by a directive (`COMP"DISPLAY"`, MS) with COMP5=YES. Only `COMP-4 (2)` reaches that refusal.
4. Small: procobol-options.md:146 says the file "has a line `COMP-5=`"; the manuals show `COMP-5= yes | no` (10.2, 2-2). An empty value gives "COMP5= is neither YES nor NO" with file and line, which is right but has no test.
5. Doubt: for COMP-5=no the same page gives MAKESYN "COMP-5" = "COMP" as the workaround; neither the message nor the guide names it.

Right by reading: both spellings; NO refused only where it counts, with file and line; COPY left out, INCLUDE members converted; items already COMP-5 by MAKESYN are not refused; run, java, compile, check, layout and graph take the options into the same `analyze`, before the layout. Refusals are made before lowering.

### Second review

2026-12-27, reviewer, by reading only: **RETURNED**, for one point. Findings 1, 3, 4 and 5 are settled; so are the names and tests asked for in 2.

The question: SQLCA, ORACA, SQLDA and SQLCODE outside a Declare Section. Yes, it is visible and can be wrong, so it must be a registered point, not a sentence in the guide.

1. Visible in bytes: MOVE SQLCA to a group or a file record, REDEFINES, SQLCA(1:4). Also by value, against the guide ("The values of the fields are the same"): CALL "ERR" USING SQLCA, where ERR has COPY SQLCA (COMP) in its Linkage Section. `native_binaries` converts the caller's INCLUDE member and leaves the COPY as it is, so SQLCODE 1403 is read as 2063925248, with no message.
2. A page speaks against the inference. Visual COBOL 12.0, cpe1742952510998: "If you are using the comp5=yes Oracle directive, you must set the COBSQL directive MAKESYN to convert the COMP items in the SQLCA to COMP-5". There CP expands the INCLUDE before the precompiler, which then sees these items and by this sentence does not convert them. The evidence file gives the sentence only for Net Express 3.0 to 5.1. It has no limit to DECLARE_SECTION=YES, so with NO it stands against wsr1742952511382 ("all COMP") too: the point covers both settings.
3. Shape: reached only where the bytes count (group moves, REDEFINES, reference modification, CALL USING), so that programs which only read SQLCODE, SQLERRD(3) and so on still run. `cobsql::refuse` (crates/cobaltite-semantics/src/cobsql.rs:104) does this for the same areas already, but for whole names in the text; the CALL case must be covered. Default refuse, `unguaranteed` = COMP-5, `measured` has no source. Tests at the default and at `unguaranteed`; registry, Unspecified.java, inventory, guide en/zh/ja. An area whose items are COMP-5 already (sqlca5.cob, MAKESYN) does not reach it: name both in the message as the way out.
4. The -LEN of VARYING needs no point: the sentence on generated items covers it.

### Third review

2026-12-27, reviewer, by reading only (only the part of UDT053): **PASS**, subject to the test run on EC2.

- COBSQL: the items of these areas stay COMP and the point is not asked (cpe1742952510998), tested at refuse and unguaranteed. Without COBSQL it is asked for either DECLARE_SECTION.
- Default: the items stay COMP and the first use of their bytes is refused, before lowering. The places asked for are all in `first_use_of_bytes`: CALL and the like, group moves and comparisons, EVALUATE by the place of ALSO, REDEFINES, level 66, reference modification, EXTERNAL, file records, CICS, DLI. The node names it asks for were checked against the grammar for the statements; each kind has a test at the default, refuse, measured and unguaranteed.
- Values are not stopped: IF SQLCODE = 1403, SQLERRD(3), INITIALIZE, LENGTH OF, MOVE LOW-VALUES run in the test without refusal or warning. By reading also SQLERRMC(1:SQLERRML), EXEC SQL, SQLADR.
- The guides in three languages have the example, the message and the ways out; a CLI test compares them and runs each way.
- Small, no return: refused though the bytes are not seen: WRITE ... ADVANCING SQLCODE LINES, and a comparison of the whole SQLCA with SPACES. Too strict, never wrong. REWRITE, RELEASE, READ INTO and RETURN INTO with an elementary item are in the list but have no test of their own.
- Watch on EC2: INVOKE, CHAIN, ENTRY, level 66 and EXEC DLI in the test (the parse), as the author says.

## Notes for others
- 2026-12-27 02:46 pm: take along: in apps/cobaltite-cli/tests/settings.rs the second half of `the_configuration_file_of_pro_cobol_gives_the_same_options_14_8_8` only asserts that the output differs; it should check what POST reports with MODE=ANSI (review of batch 283).

### After the second review

Not compiled, no test run.

- The pages: with COBSQL cpe1742952510998 settles it, COMP5=YES leaves the SQLCA COMP (the same sentence in Net Express 3.0 to 5.1 and Enterprise Developer 2.1 to 2.3 Update 1). Without COBSQL it stands against wsr1742952511382: the point UDT053, for either DECLARE_SECTION. SQLCODE and the descriptors inside a Declare Section are host variables, converted as before.
- `pro_cobol::native_binaries` leaves these items COMP by default and gives their list; `refuse_bytes_of_areas`, after the names are resolved, asks the point at the first use of bytes in a program: a group (MOVE, DISPLAY, CALL), a REDEFINES or level 66 used, reference modification, an item in CALL/INVOKE/CHAIN/ENTRY/header USING, ADDRESS OF, MOVE to or from a group, comparison with one, EXTERNAL, file records.
- Not such a use: values, INITIALIZE, CORRESPONDING, LENGTH, MOVE of a figurative constant, EXEC SQL, the routines of SQLLIB.
- Stops programs: with COMP5=YES only, those which pass or move the SQLCA. main refuses COMP5 as a whole, so nothing that runs on main stops.
- Tests: comp5_areas_of_sqllib_udt053_cpe1742952510998 (both DECLARE_SECTION, default, refuse, measured, unguaranteed, the CALL with a COMP copy), comp5_outside_the_declare_section_guid_5ebbe48c, cobsql_comp5_leaves_the_sqlca_cpe1742952510998, pro_cobol_comp5_and_the_sqlca_cpe1742952510998 (CLI: example, message and settings of the three guides).
- Unspecified.java: the rows of UDT053 are written by a script; on EC2 run `-p cobaltite-java --test unspecified`, if it differs with COBALTITE_WRITE_UNSPECIFIED=1.
- Merge with T0774 (UDT052): conflicts in the counts of docs/unspecified-behaviour.md (416 points, UDT 11, 670 rows, each one more with both), data.toml, Unspecified.java and the inventory, all after UDT051.
- EVALUATE: subject and object at the same place of ALSO, either way round. EXEC CICS and EXEC DLI: both can be reached, tests in comp5_areas_of_sqllib_udt053_cpe1742952510998; LENGTH OF an area in EXEC CICS is no use of its bytes.
- Least certain until run: the parse of the EXEC DLI, INVOKE, CHAIN, ENTRY and level 66 cases without a dialect, the output of the CALL case in Java.
