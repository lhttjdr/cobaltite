---
id: T0660
title: Micro Focus - COMP-X and COMP-5 of 19 to 38 digits or X(9) to X(16) have no layout (valid code)
state: merged
worktree: ../koopa-rs-t0650-java-comp
branch: t0650-java-comp
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.2
depends: [T0655]
started: 2026-12-26 11:30
updated: 2026-12-26 15:01
progress: 100
actual_min: 66
claims: crates/cobaltite-rules/{rules/MF.toml,src/{lib,options}.rs,unspecified/data.toml}, crates/cobaltite-semantics/{src/{storage,layout}.rs,tests/model.rs}, crates/cobaltite-runtime/src/number.rs, crates/cobaltite-ir/src/{lower,sql}.rs, crates/cobaltite-java/{src/data.rs,tests/filled_binaries.rs}, crates/cobaltite-interp/tests/{micro_focus,micro_focus_dialects,sql/cases}.rs, crates/cobaltite-project/src/tests.rs, crates/cobaltite-backend/tests/backend.rs, apps/cobaltite-cli/tests/compile/binary-38-digits-mf.*, docs (en, zh, ja), crates/cobaltite-semantics/src/{build,options,lib}.rs, crates/cobaltite-semantics/tests/options.rs, crates/cobaltite-lint/src/lib.rs, crates/cobaltite-description/src/cics/exec.rs, crates/cobaltite-interp/tests/{cics.rs,sql/cases.rs}, docs/{,zh/,ja/}using/{lint,input/openesql,input/sql}.md
---

## Brief

HRLHLHPDF40Q of the newer versions allows COMP-X and COMP-5 up to 38 digits or X(16); our Micro Focus sizes stop at 18 digits. Research first: from which version, which directives (ARITHMETIC, INTLEVEL), storage sizes, byte order. Then layout, run, native, Java. A value over the i128 range is refused as T0655 does. Tests name the pages; docs en/zh/ja, compatibility table.

## Time

- 2026-12-26 11:30 → 2026-12-26 11:52 java-engineer (22 min)
- 2026-12-26 11:52 → 2026-12-26 11:57 reviewer (5 min)
- 2026-12-26 11:58 → 2026-12-26 12:06 java-engineer (8 min)

- 2026-12-26 12:07 → 2026-12-26 12:09 reviewer (2 min)
- 2026-12-26 14:33 → 2026-12-26 14:59 java-engineer (26 min, for T0650, T0655 and T0660)

- 2026-12-26 14:59 → 2026-12-26 15:01 reviewer (3 min)

## Log

- 2026-12-26 11:22 pm: created from T0655.
- 2026-12-26 11:30 pm: dispatched to the agent of T0655, same worktree (batch 281).
- 2026-12-26 11:40 java-engineer: pages. HRLHLHCLANU935 gives the bytes for up to 38 digits, for COMP and BINARY too; HRLHLHCLANU943: 38 digits or X(16), up to 3.0 "with INTLEVEL(4)"; HRCDRHCDIR3T: INTLEVEL default 2 up to 2.2 Update 1, from 2.2 Update 2 on only 7. So 2.3 and its updates (2.3J U2 HF01, the platform of the main users) have them without a directive. HRLHLHPDF40Q of 2.x and 3.0 still lists X(1) to X(8) only; the page with the condition is followed. Record: docs/evidence/micro-focus.md#mf-long-binaries.
- 2026-12-26 11:51 java-engineer: written; nothing compiled or run. T0660.patch; the six patches on 70a5b4c28 give exactly the worktree (tree c55e26dc6).
- 2026-12-26 11:57 reviewer: T0660.patch and the pages read, nothing compiled or run; 1 must-fix (INTLEVEL in $SET at level 12), see Review.
- 2026-12-26 12:06 java-engineer: review answered in T0660-review1.patch; nothing compiled or run. INTLEVEL in $SET at levels 11 to 17: 4 or above refused, lower and NOINTLEVEL with the new remark PRT003; 5 counts as 4 (cyadir of SX 4.0 SP2 to 5.1: "INTLEVEL"4" or above"; ARITHMETIC"TRUNC20" needs 2), so P64, which sets 5, gives 38 digits too. OpenESQL over 8 bytes refused (BKDBDBDTYPS008).
- 2026-12-26 12:06 java-engineer: CICS, by reading: numbers of commands come through one place, `count` of cics/exec.rs. A length beyond usize was taken as 0 there without a word, which a 9 to 16 byte item can now hold: ends the run instead (over 8 bytes), with a test. Items which CICS sets: `puts_number` refuses any size but its own; LENGTH, RESP and RESP2 are set as MOVE does, exact.
- 2026-12-26 12:06 java-engineer: unit tests of COBOL programs, by reading: only the message length is a number; interpreter, over usize or longer than the message, refused; Java refuses an item of more than 18 digits (unit.rs); the JSON report has no values of items. Nothing to change.
- 2026-12-26 12:06 java-engineer: JSON output, by reading: JSON and XML GENERATE write from i128 (`Number::generated`), all 38 digits, and 2 ** 127 or more is refused; JSON PARSE takes 38 digits and refuses more; the CLI's JSON has positions and texts only. Nothing to change; no test added.
- 2026-12-26 12:06 java-engineer: the seven patches on 70a5b4c28 give exactly the worktree (tree 813ef2770).

- 2026-12-26 12:09 reviewer: T0660-review1.patch read, nothing compiled or run; PASS, 4 NICE, see Review 2.
- 2026-12-26 14:59 java-engineer: committed 760489900. EC2: check 0 warnings; rules, semantics, lint, runtime, project, backend, description, ir, interp, native and java: 2903 passed, 6 failed, all in cobaltite-java; after the fixes cobaltite-java 709/709; cobaltite-cli compile 21/21 (nothing skipped), all other cli tests without golden and NIST, manual_pages and lsp green.
- 2026-12-26 14:59 java-engineer: changed since the review: (1) `take_returned` in cobaltite-java/src/calls.rs, new: what RETURNING of a CALL gives is cut to the PICTURE as in run; Java kept 4294967295 where run has 294967295. (2) Unspecified.java written anew for the text of UDT051. (3) Tests: expected value of filled-returning corrected to run's, new case filled-returning-field, filled-relative with a folder for run, the field test takes an accessor too; programs.rs no longer refuses a POINTER of PIC 9(12), which T0650 supports: new pointers_of_twelve_digits. (4) Two lines in docs/translation/java.md, en, zh, ja.

- 2026-12-26 15:01 reviewer: 760489900, the two changes since the reviews, read against 6cc78a7ec (T0661); PASS, see Review 3 for the merge.

## Result

- Commit 760489900 on t0650-java-comp, tested on EC2; golden and NIST are left to the merge test.
- Layout, run and Java written; compiled programs should need no code, as items over 8 bytes go through the runtime (read in inline.rs, to be shown by the compile case).
- Up to level 17 more than 18 digits or X(8) need INTLEVEL"4" or above from outside the source, or P64. In $SET, at levels 11 to 17, 4 or above is refused, and lower values and NOINTLEVEL give the warning PRT003.
- Refusals: UDT051 widened to COMP and COMP-5 over 8 bytes with IBMCOMP and SYNC; binary host variables over 8 bytes of Pro*COBOL (10.2, 4-5; also with VAR as INTEGER or UNSIGNED, not RAW) and of OpenESQL (BKDBDBDTYPS008); a number of EXEC CICS beyond 8 bytes.
- Patches, in order: T0650, T0650-review1, T0650-review2, T0655, T0655-review1, T0660, T0660-review1 (.patch, scratchpad java-281).
- EC2, for T0650, T0655 and T0660 together (F = `2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"`), each as `ec2.sh t0650-java-comp '...'`:
  1. `cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)|-->"`
  2. `cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-semantics -p cobaltite-lint -p cobaltite-runtime -p cobaltite-project -p cobaltite-backend -p cobaltite-description -p cobaltite-ir F`
  3. `cargo test --locked --no-fail-fast -p cobaltite-interp -p cobaltite-java -p cobaltite-native F`
  4. `cargo test --locked --no-fail-fast -p cobaltite-cli --test compile F` (binary-38-digits-mf, binary-sixteen-bytes-mf; look for "Skipped")
  5. In the batch only: NIST in Java, `COBALTITE_NIST_JAVA=1 cargo test --locked --release -p cobaltite-cli --test nist --no-fail-fast -- --nocapture`

## Notes for others

- T0595 (blocked, not merged) claims options.rs, lower.rs and sql.rs of cobaltite-ir, sql/cases.rs and micro_focus_dialects.rs, which this patch edits too: expect merge conflicts.
- openesql.md is claimed by T0513, and T0513 and T0616 work on OpenESQL in cobaltite-description: this patch adds one bullet there (en, zh, ja) and a refusal in `expanded` of cobaltite-ir/src/sql.rs, as the PM asked.
- ARITHMETIC in cyadir of Server Express 4.0 SP2 to 5.1 has "$SET 不可" too, but `arithmetic_not_in_set` (options.rs) refuses it in $SET at levels 16 and 17 only. Not changed here.
- Not looked up: whether COMP-3 and DISPLAY items of more than 18 digits also need INTLEVEL"4" up to 2.2 Update 1 (HRLHLHPDF40G suggests it); they are accepted there, as before.
- 2026-12-26 11:52 pm: written; sent to review.

## Review

By reading only; nothing compiled or run.

MUST-FIX

1. `crates/cobaltite-rules/src/options.rs`, `intlevel_not_in_set`: "Of level 12 no page of the directive is here" is wrong. `reference/micro-focus/server-express-4.0-sp2/cyadir.htm`, `server-express-5.0-ja/cyadir.htm` and `server-express-5.1-ja/cyadir.htm` (Shift_JIS, so a plain grep misses the text) have INTLEVEL: "2、4、または 5", default 2, "$SET 不可", P64 sets 5.
   - Scenario: `$SET INTLEVEL"4"` at MF:SX4.0SP2, MF:SX5.0 or MF:NE5.1 gives 38 digits, where the page does not let it be in `$SET`; at 11, 16 and 17 it is refused.
   - Fix: `11..=17`; add level 12 to the `$SET` loop of `micro_focus_intlevel_...`; the reason text; "levels 11, 16 and 17" in option-effects.md and the row "Server Express 1.0 to 2.2 SP1" in evidence/micro-focus.md, in en, zh and ja.

NICE

- INTLEVEL"5" (also by P64) is said to concern intermediate code only and is pinned as 18 digits. The same cyadir pages say to use `INTLEVEL"4"` "or above" for the new syntax, so 5 seems to include 4. Refusing is loud and has a way out, but the docs should call it not settled, or 5 should count as 4.
- Compatibility table, "3.0 and later, without a directive, HRLHLHCLANU943": the 943 page of 3.0 still has the condition INTLEVEL(4); only that of 4.0 has not. Split 3.0 off, or give its own reason (HRCDRHCDIR3T of 3.0 lists no values).
- `binary_items_of_more_than_8_bytes_refused_4_5` has no item in a group and no item with VAR, which is let through.

For the PM

- OpenESQL (task): a binary host variable over 8 bytes is taken silently. By reading its number is exact, so no wrong value is seen, but the pages give 8 bytes as the most: BIGINT is S9(18) COMP-3 or COMP-5, or X(8) COMP-5 or COMP-X (BKDBDBDTYPS008 of 2.3 and 11.0, ocn1742952539566), and no page read names more. X(9) and S9(19) had no layout before, so this patch opens them. Search, then a point or a refusal in `expanded` (`sql.rs`), beside the one of Pro*COBOL.

Right by reading

- Sizes: the tables are those of HRLHLHCLANU935 (2.1, 2.3, 11.0), signed and without a sign, bytes and words; "23-33" can only be 32-33. ALIGN and TRUNC do not change COMP-X and COMP-5 (943); IBMCOMP changes COMP-5 but not COMP-X.
- X(9) to X(16) at 2.3: enough to execute. 943 of 2.3 names sixteen x's with INTLEVEL(4), HRCDRHCDIR3T of 2.2 Update 2 to 2.3 Update 1 fixes INTLEVEL at 7 and lists many digits from 4 on, and HRLHLHPDF40G of 2.3 has 38 without a condition. 40Q of 2.3 only keeps the old list; the evidence says so.
- `$SET` at 11, 16 and 17: the page gives only the property "$SET: No", not what the compiler does with it. Refusing is as for ARITHMETIC at 2.2; it also stops the harmless INTLEVEL"2" and NOINTLEVEL, loudly. A DIALECT in `$SET` which sets INTLEVEL is not hit.
- Pro*COBOL: `expanded` is reached only for host variables which a statement names, also the items of a group named as one; an item never named in SQL is not refused. One with EXEC SQL VAR passes. BINARY (9) and more was taken before and is refused now, which 4-5 supports.
- 18 digits and fewer: sizes, `digits_shown` and `form` give the same as before; the change of `form` counts only from 19 digits. GC, IBM, Fujitsu and Hitachi have none; COMP of RM is cut to its PICTURE and does not change.
- UDT051 is asked only in the word mode, COMP-X stays out; the test drives a program to it at the default and at two other levels.
- Test values right by hand (2 ** 72 - 1, the cut of S9(21), 21 and 39 digits of DISPLAY, sizes and offsets of R). Docs in the three languages agree. No compile error seen.
- Not looked at: CICS, unit tests of COBOL programs, and the text of JSON output with such items.
- 2026-12-26 11:58 pm: 1 MUST-FIX sent back; $SET INTLEVEL: refused from 4 on, warning below; OpenESQL over 8 bytes refused in this task.
- 2026-12-26 12:06 pm: fixes written; re-review started. The open point on ARITHMETIC is T0668.

## Review 2 (T0660-review1.patch, by reading only; nothing compiled or run)

PASS. The must-fix of the first review is fixed: levels 11 to 17 are all covered, with tests at the three places of a directive and docs in three languages.

NICE

- options.rs, arm P64 (about 4904): it writes the built-in sizes over those of a user's rule file, though `with_syntax` (lib.rs 710) says such sizes are left as they are. Before this patch P64 left sizes alone. Scenario: MF:SX5.1, own rules `signed = { 4 = 2, 9 = 4, 18 = 8 }` without next-word, P64: S9(5) COMP goes from 4 bytes to 3 without a word. Only for a rule file which departs from the manual's sizes, and IBMCOMP and NOIBMCOMP overwrite in the same way, so no must-fix. Fix: change only sizes equal to the built-in ones. Not confirmed by a run.
- lint.md PRT003 (en, zh, ja), "taken, as it changes no number", is not always true: `$SET INTLEVEL"2"` after P64 or INTLEVEL"4" from outside lowers 38 digits to 18 (the test pins `P64 INTLEVEL"2"` as short). The items are then refused loudly.
- CICS: a literal beyond 8 bytes, LENGTH(18446744073709551616), ends the run at the command, where it could be refused before anything runs. For a number below -2**63 the text says "more than".
- SQL that is neither Oracle nor OpenESQL still takes a binary host variable over 8 bytes silently (`expanded`, sql.rs about 2673).

Right by reading

- PRT003 is new: no use in the git history or in another worktree. It is in RULES, `remarks` and lint.md of the three languages, so it is switched like PRT002; lint.rs checks the tables against RULES.
- INTLEVEL"5" as 4, and P64: cyadir of SX 4.0 SP2, 5.0 and 5.1 has "INTLEVEL"4" or above" for the new syntax, and P64 sets INTLEVEL"5" at once. Outside levels 11 to 17 `intlevel_counts` is false, so P64 and INTLEVEL leave the sizes alone.
- OpenESQL: refused in lowering at each place that names the variable, items of a group too; the text agrees with BKDBDBDTYPS008. VAR: INTEGER and UNSIGNED refused, RAW passes.
- CICS: all numbers of commands go through `count`. The value of an item is known only at run time, so the run ends there, before the command does anything; statements before it have run.
- The new tests reach the refusing places and name their pages. Docs agree in en, zh and ja. No compile error seen.
- 2026-12-26 12:09 pm: re-review PASS; needs EC2 (batch 281). The four NICE points are T0669, not in this batch.
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 14:59 pm: committed 760489900, green on EC2; two late changes reviewed again, the merge goes on in parallel.

## Review 3 (760489900: `take_returned` and the POINTER test; by reading only, nothing run by the reviewer)

PASS for both changes.

- `take_returned` (crates/cobaltite-java/src/calls.rs:1506) does what run does on this commit (`move_to`, crates/cobaltite-interp/src/lib.rs, `Returning::Item`). Micro Focus with TRUNC: COMP is cut in both. COMP-5 and COMP-X keep their bytes in both. NOTRUNC: Java does not translate such binary items. COMP without a value: Java refuses the program. The item after RETURNING of CALL and INVOKE is always in `filled`, so its field has room and the cut is not skipped.
- `pointers_of_twelve_digits`: right. `Cobol.intOrZero` makes a number beyond an `int` 0, which is outside the text, so ON OVERFLOW runs and N stays, as in run. It tests STRING with IBM and GnuCOBOL only.
- NICE: no test of `take_returned` has Micro Focus rules.

Merge with T0661 (6cc78a7ec; `git merge-tree` gives three conflicts in calls.rs, and one each in option-effects.md of zh and ja)

- The item of RETURNING: inside `if !self.is_same_storage(p, &a)?` call `take_back` if `to.ir.returning_storage.is_some()`, else `take_returned`. With `take_returned` always, Micro Focus items which Java copies are cut to 294967295 where run has 4294967295; with `take_back` always, `filled-returning` (IBM) fails.
- `pass` and `give_returning`: keep `parameter_type` and `as_type` of this commit around the value, and `kept(...)` of T0661 around the result; `give_returning` needs `as_type` too.
- Add to filled_binaries.rs the programs of `filled-returning` and `filled-returning-field` with Micro Focus rules, 4294967295 in run and Java.
- 2026-12-26 15:01 pm: re-review of 760489900 PASS; to batch 281.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
