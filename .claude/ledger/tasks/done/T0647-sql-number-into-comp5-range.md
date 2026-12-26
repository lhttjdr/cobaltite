---
id: T0647
title: "Pro*COBOL, Micro Focus rules: an SQL number of 10000 to 32767 into PIC S9(4) COMP-5 is refused, though the item holds it"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.5
actual_min: 14
progress: 100
started: 2026-12-26 06:02
state: merged
worktree: ../koopa-rs-t0632-method4-indicators
branch: t0632-method4-indicators
commits: a44ec663d 0eb39a925
depends: T0643
updated: 2026-12-26 10:10
claims: the conversion of numbers into host variables (cobaltite-description/src/sql/variables.rs or sql.rs, CobolSql.java), interp/tests/sql/cases.rs, docs/using/input/sql.md
---

## Brief

Seen in T0643 (its Notes), from the code only. Hits the downstream platform (Micro Focus on x86_64 with Pro*COBOL). Read the pages: Pro*COBOL on binary host variables (range by bytes or by PICTURE, ORA-01454/01455, SQLCODE), and Micro Focus on COMP-5 and TRUNC/NOTRUNC and COMP with NOTRUNC. Then accept what the item holds, by size, for S9(4), S9(9), S9(18), signed and unsigned, COMP under NOTRUNC too if the pages say so; static host variables, tables, structures, descriptors, blocks; run, Java, compiled. Oracle test, tests naming the pages, docs en/zh/ja.

## Time

- 2026-12-26 06:02 → 06:09 procobol-engineer (7 min)
- 2026-12-26 06:09 → 06:13 reviewer (4 min)
- 2026-12-26 08:35 → 08:38 procobol-engineer (3 min)

## Log

- 2026-12-26 06:09 procobol-engineer: pages read, written, uncommitted, not compiled. Patch C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/procobol-280/T0647.patch on T0644.patch; review points of T0632 and T0644 in T0647-review.patch on top. Progress 85: the EC2 run is left. Blocked: needs EC2.
- 2026-12-26 08:33 procobol-engineer: MUST-FIX done, in T0648.patch; time counted in T0648. Above the signed maximum or below 0 into an unsigned binary item is refused with 4-5 and 4-13 note 4, all dialects, run, compiled, Java (`unsigned_refused` in cases.rs: 32768, 65535, -1, -10000; compile/sql-oracle-unsigned-ibm). `EXEC SQL VAR ... IS UNSIGNED` still takes 65535 (Table 4-4). CALL, CICS and OpenESQL cases added: `numbers_of_calls_in_comp_5_…`, `halfwords_beyond_the_picture_in_comp_5_…`, `numbers_in_comp_5_of_open_esql_…`. EC2 commands: T0648.
- 2026-12-26 08:33 procobol-engineer: the decision rested on "no page", but pages exist: the readme of Pro*COBOL 8.0.5 (w28.htm; Japanese readmes of 10.1, 11.1) says "unsigned comp will be treated as a 2 or 4 byte unsigned integer", and COBSQL (wsr1742952511382) lists PIC 9(4) COMP and COMP-5 as supported by Pro*COBOL 8.x. Done as decided; recorded in docs/evidence/sql.md. The PM may want to decide again.
- 2026-12-26 08:38 procobol-engineer: unsigned items as decided at 08:45 by the pm: 0 to 65535 in 2 bytes, 0 to 4294967295 in 4, 8 bytes to the signed maximum, below 0 refused; readme of 8.0.5, w28.htm, in the messages and the test. Patch C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/procobol-280/T0647-unsigned.patch on T0648.patch. The way in needed no change by reading: the value is read by the sign of the item and goes to the database as the digits of a NUMBER, in Rust and Java; pinned by tests. Tests: `unsigned_comp_is_a_2_or_4_byte_unsigned_integer_readme_8_0_5_w28_4_5` (run, Java), compile/sql-oracle-unsigned-ibm, -unsigned-mf, -unsigned-8-bytes-mf, oracle/comp5mf (in and out; its .out is from the pages, not measured). Not compiled. EC2 commands: T0648.
- 2026-12-26 08:49 procobol-engineer: MUST-FIX 1: Java takes PIC 9(18) COMP-5 (BigDecimal), so the test stays whole. MUST-FIX 2: docs/evidence/sql.md names note 4 in the guides of 19c (Table 4-6) and 26 (Table 4-7), on the rows of BINARY, COMP, COMP-4 and COMP-5, read in both, and why the readme is followed; docs/using/input/sql.md tells that the guide allows signed items only. NICE: above the signed maximum 8 bytes are refused when sent too (`number_sent`, `numberSent`; test `unsigned_numbers_of_8_bytes_sent_4_5_readme_8_0_5_w28`), and one sentence on the descriptors. Patch C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/procobol-280/T0649.patch; time and EC2 commands in T0649. Not compiled.
- 2026-12-26 10:10 procobol-engineer: tested on EC2 and committed as 0eb39a925 (vendor/oracle: a44ec663d). Numbers, found defects and time: T0649.

## Result

A number goes into COMP-5 by its bytes: S9(4), S9(9), S9(18), also COMP under MAKESYN; an unsigned item takes 0 to 65535 in 2 bytes, 0 to 4294967295 in 4 and, in 8, 0 to the signed maximum. COMP under NOTRUNC did so already and has a test now.

- Pages: INTEGER is "a signed, 2-byte, 4-byte, or 8-byte binary number" (10.2, 4-5); 1234 goes into a 2-byte integer, 65543 does not (4-31; 19c the same). Micro Focus: HRLHLHCLANU943, gor1gbCfj_mv7KpGDb7mTQ, HRCDRHCDIR73.
- Code: `give` in cobaltite-description/src/given.rs and CobolDescription.java. It also serves CICS and the answers of CALL, which now take the same numbers.
- COMP cut to its PICTURE stays refused. Its message told that Oracle gives an error, which 4-31 contradicts where the bytes hold the number; since T0648 it is the point USQ097.
- Tests: `numbers_in_comp_5_by_their_bytes_4_5_4_31_hrlhlhclanu943` (run, Java), `numbers_in_comp_with_notrunc_by_their_bytes_4_5_4_31_hrcdrhcdir73` (run only; Java does not translate NOTRUNC binary items), a unit test in given.rs, oracle/comp5mf.cbl. The expected output of comp5mf is from the pages, not measured yet.

EC2 commands (one run for all tasks of this worktree; filter `test result|FAILED|panicked|error:|overflow|signal`):

1. `ec2.sh t0632-method4-indicators 'cargo check --locked --workspace --tests'`
2. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-description'`
3. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql --test described --test micro_focus'`
4. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified'`
5. `ec2.sh t0632-method4-indicators 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile compiled_programs_do_what_run_does'`
6. once 1 to 5 pass: `ec2.sh t0632-method4-indicators 'tools/oracle-test.sh'`

## Notes for others
- 2026-12-26 06:02 pm: created from T0643; batch 280.
- 2026-12-26 06:09 procobol-engineer: open, for a task: COMP cut to its PICTURE (TRUNC"ANSI", the default of Micro Focus) refuses 10000 to 32767 in PIC S9(4), a column or an indicator, though Oracle writes the 2-byte integer whole (4-5, 4-31). What the program then sees needs the search of evidence.md and probably a registered point. A downstream program with COMP and no NOTRUNC or MAKESYN would meet it.
- 2026-12-26 06:09 pm: written; review dispatched. TRUNC"ANSI" -> T0648.

## Review

- 2026-12-26 06:13 reviewer: **MUST-FIX** (1 point). By reading only: nothing compiled or run. Patches T0647.patch and T0647-review.patch.

Must fix:

1. Unsigned COMP-5 beyond the signed range is accepted without evidence. The guide says INTEGER is "a signed" 2-, 4- or 8-byte number (10.2, 4-5) and "Only signed numbers (PIC S...) are allowed" (4-13, note 4); UNSIGNED (68) is "usually not used in Pro*COBOL" (4-7), and Table 4-6 gives no binary unsigned item. So no page says that Oracle puts 40000 or 65535 into `PIC 9(4) COMP-5`. The Micro Focus pages only say that the item can hold it. Before the patch Micro Focus rules refused these above 9999; now 65535 is taken and pinned (`most`, U, in `numbers_in_comp_5_by_their_bytes_…` and the NOTRUNC test), and sql.md states "0 to 65535". Refuse, for Pro*COBOL, a number above the signed maximum of the bytes in an unsigned binary item (or register it as an unspecified point), in Rust and Java, with a test at the default level (and at another level if registered); correct sql.md en/zh/ja. The rules of IBM (`Repr::Native`) took it already before this task: same decision there. The brief asked for "signed and unsigned", so this may need the PM's decision.
   The same cause makes the new message wrong for unsigned COMP: `Number::cuts` drops the sign of a number for an item without one, so -10000 into `PIC 9(4) COMP` is told to be held by the 2 bytes and that "COMP-5 takes it", which it does not (`beyond_picture_only`, sql.rs; `beyondPictureOnly`, CobolSql.java: `put` takes `abs`). It is still refused. Limit both to numbers in the signed range, and none below 0 for an unsigned item.

Recommended, not blocking:

- CALL and CICS answers now take these numbers for COMP-5 and COMP-X of Micro Focus. HRLHLHCLANU943 supports that for the item, but only the unit test in given.rs covers it; no program test reaches it through CALL or CICS. One case in interp/tests/described.rs would. I did not look up the CICS pages.
- OpenESQL (answers and ODBC) changes with the same `give`; sql.md and the compatibility README speak of Pro*COBOL only.

Checked and right:

- Pages: 4-5, 4-31 (10.2; 19c for both sentences), HRLHLHCLANU943, gor1gbCfj_mv7KpGDb7mTQ, HRCDRHCDIR73, e_tGrNvvqQi1SuyfwFUsHw say what is cited.
- Signed bounds are exact for 2, 4 and 8 bytes. Unchecked `put` wraps, but `cuts` and the read-back refuse; Java relies on the read-back alone, with the same result. -1 into an unsigned item is refused. Fractions are cut before (`without_decimals`), unchanged.
- Other dialects: the new branch is for `Repr::Wrapped` only (`wraps_binaries`); Binary, WholeBinary and Native (TRUNC(STD), TRUNC(BIN), COMP-5 of IBM, binary-truncate) store as before. Only the message for Binary changes, for a column of Pro*COBOL.
- Existing tests with "does not fit into" use COMP, COMP-3 or DISPLAY items or go beyond the bytes; none relied on the PICTURE limit of COMP-5.
- NOTRUNC items in Java are refused at translation (rules.rs, WholeBinary), and the test is in NOT_YET with the reason.
- Expected values of `binary_shown` and comp5mf.out agree with my hand calculation. No compile error seen.
- Docs en, zh and ja agree, anchors included.
- T0647-review.patch settles my points on T0632 (method4ind-82a0.out) and T0644/T0632 (USAGE of BND-DI, SEL-DI): both closed.
- 2026-12-26 06:13 pm: 1 MUST-FIX sent back. Decision: Oracle values above the signed maximum into an unsigned binary are refused (4-5, 4-13 note 4) under every dialect; my brief asked for unsigned without evidence.
- 2026-12-26 08:30 pm: agent stopped by the usage limit (06:2x to 08:30, downtime); resumed.
- 2026-12-26 08:45 pm: decision reversed: unsigned 2- and 4-byte binary items take 0 to 65535 / 4294967295 (readmes of Pro*COBOL 8.0.5 w28.htm, 10.1 ch09.htm, 11.1); 8 bytes keep the signed maximum. Review after the change.
- 2026-12-26 08:50 pm: written; sent to the Pro*COBOL reviewer (T0648.patch, T0647-unsigned.patch).
- 2026-12-26 08:40 reviewer: rework (T0648.patch, T0647-unsigned.patch): **MUST-FIX** (2 points here, 1 in T0648). By reading only. Time counted in T0648. My earlier point is settled.
  1. Java does not translate an unsigned 8-byte COMP-5: `field_type` (cobaltite-java/src/numbers.rs:267) gives None for it, so `MOVE B TO SHOWN` with `B PIC 9(18) COMP-5` is refused ("the PICTURE of B"). The new test `unsigned_comp_is_a_2_or_4_byte_unsigned_integer_readme_8_0_5_w28_4_5` has that item and is not in NOT_YET, so it fails in cobaltite-java/tests/sql.rs; docs/using/input/sql.md says "run and Java" and lists 8 bytes. Split the 8-byte COMP-5 case into a test of its own (NOT_YET with the reason, and say so in the docs), or let Java take it.
  2. The evidence note leaves out what speaks against it. docs/evidence/sql.md (en, zh, ja) says that the 11.1 readme is later than the 10.2 guide, but note 4 "Only signed numbers (PIC S...) are allowed" stands unchanged in the guides of 19c and 26, later than all three readmes, and Table 4-6 puts it on the rows of COMP and COMP-5 ("integer (4,5,7)"). By "the later manual wins" that needs to be named, with why the readme is followed all the same.
  My reading of the evidence: the readme says what I found cited (w28.htm, section 2, 1.b, new in 2.0.2; the Japanese ones of 10.1 and 11.1 say the same, "unsigned int型"). It is the only page which tells how such an item is treated, and the guides only say that it is not allowed, not what happens. So I do not object to 0 to 65535 and 0 to 4294967295; the PM should know that the guide of the downstream version (19c) does not allow the declaration.
  NICE:
  - Way in: 2 and 4 bytes are sent as unsigned numbers and pinned by tests (Rust, compiled; Java, see 1). In 8 bytes a number above the signed maximum is refused from Oracle but sent to it without a word; no page covers that either.
  - sql.md, descriptors: an unsigned item is still refused there by note 4, while the evidence note says that note 4 "is about declarations". One sentence on why both hold would help.
  Checked and right: a number below 0 is refused with the sign as the reason, before USQ097; 8 bytes above the signed maximum refused in Rust and Java alike; `EXEC SQL VAR ... IS UNSIGNED`; 65536 and 4294967296 give the 22003 message; the expected values of comp5mf.out and the .shows files by hand; docs in three languages.
- 2026-12-26 08:56 pm: 3 MUST-FIX of the review sent back, with T0649 (same cause).
- 2026-12-26 09:22 pm: fixes written (T0649.patch); sent to the Pro*COBOL reviewer.
- 2026-12-26 08:53 reviewer: my MUST-FIX points are settled by T0649.patch: **PASS** (by reading; see the Review of T0649, time counted there).
- 2026-12-26 09:26 pm: review PASS; ready for the EC2 round.
- 2026-12-26 10:13 pm: re-review of the late fixes PASS; in the full test of batch 280.
- 2026-12-26 10:33 pm: batch 280 pushed, main df52d6b2f.
