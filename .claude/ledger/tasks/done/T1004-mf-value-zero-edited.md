---
id: T1004
title: Micro Focus - VALUE ZERO of an edited item and of its level 88: IF is false after SET
short: MF：编辑项的 VALUE ZERO
state: merged
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-numbers-directives-295
branch: t0945-t1006-295
depends: [T0916]
claims: [VALUE and level 88 in cobaltite-ir, java]
progress: 100
batch: 296
---

## Brief

SET of a level 88 with VALUE ZERO (the word) of a numeric-edited item puts the edited zero in, the condition compares with zeros, so IF can be false after SET. HRLHLHPDF40R speaks of numeric literals only: search for ZERO as the figurative constant in VALUE of an edited item, then rule or registered point. After that check on INITIALIZE REPLACING, where only run, compile and java warn (T0916).

## Log

- 2026-12-29 10:41 runtime-engineer: started without a machine; one worktree and branch for T1004 and T1006
- 2026-12-29 11:08 runtime-engineer: code, cases, tests and docs written, all staged in koopa-rs-t1004-t1006, nothing compiled or tested; waits for a machine
- 2026-12-29 11:37 runtime-engineer: findings corrected: INITIALIZE TO VALUE no longer told as not executed (NUM-413 right), tests of SET TO FALSE for PIC 1 and for BLANK WHEN ZERO (UDT061 at each level), RM/COBOL tested (Language Reference 12, pp. 147, 408). Now one stack with T1006. Nothing compiled or tested
- 2026-12-29 12:10 runtime-engineer: ba2f8b3b2 (worktree koopa-rs-numbers-directives-295, branch t0945-t1006-295, on 569d9b11d). NUM-401 is a case; NUM-412: check looks at INITIALIZE REPLACING NUMERIC or NUMERIC-EDITED DATA BY a text (types.rs, test check_tells_what_run_does_hrlhlhpdfa02_hrlhlhpdf40r). Not tested. The common run is in T1006, "Common run".

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 10:47 → 10:53 runtime-engineer
- 2026-12-29 11:36 → 11:37 runtime-engineer: findings of the review
- 2026-12-29 11:45 → 12:10 runtime-engineer: the four tasks moved onto 569d9b11d (one time for all four)
- 2026-12-29 12:17 → 13:59 runtime-engineer: common run and corrections (one time for all four)

## Result

2026-12-29 13:46: compiled and tested on 569d9b11d in koopa-rs-numbers-directives-295 (branch t0945-t1006-295): ba2f8b3b2, with the corrections of the four tasks in b384862e9. Only the tip compiles; the four commits before it do not each.

SET of a level 88 VALUE ZERO on an edited item gave `000` in batch 294 already; tests pin it. New: `SET ... TO FALSE` with `WHEN SET TO FALSE` puts in the same as VALUE. NUM-400 to 411 and 413 are cases; NUM-412 (`check` tells of `INITIALIZE REPLACING` what `run` tells) is in the test check_tells_what_run_does_hrlhlhpdfa02_hrlhlhpdf40r. `design/cases/move-arithmetic.tsv` is generated on the machine (`COBALTITE_WRITE_CASES=1`). Touches also SET TO FALSE of T0886 (CALLS-216, 427, 428) and T0928.

## Cases

The rows NUM-400 to 413 of `design/cases/move-arithmetic.tsv`, CTL-042, 043, 167.

## Notes for others

- 2026-12-29 07:35 manual-researcher: evidence is in commit 40e82ddaf in t0997-mf-research (worktree koopa-rs-t0997-mf-research), docs/evidence/micro-focus.md#mf-value-zero-edited.
  No page states the contents of `PIC ZZ9 VALUE ZERO`. The text speaks for zeros (HRLHLHPDF40R, HRLHLHPDFA02). Settled: SET puts in the same as VALUE (HRLHLHPDFC03), so `000` by VALUE and `  0` by SET, as run does today (build of 2026-12-29 00:53), is wrong in either reading.
  Proposal: `ZERO` is `000` in VALUE, in SET and in the condition; PM decides between rule and registered point.
  Cases to pin:
  - `PIC ZZ9 VALUE ZERO` and `PIC ZZ9.99 VALUE ZEROS`: [000][000000], if the proposal is taken (HRLHLHPDF40R).
  - level 88 VALUE ZERO: true at the start, true after MOVE 7 and SET (HRLHLHPDFC03, HRLHLHPDF60I, HRLHLHPDF60C).
  - `IF A = ZERO` after MOVE ZERO TO A (PIC ZZ9): false, alphanumeric comparison with 000 (HRLHLHPDF60C).
  - the number 0 in VALUE stays edited: [  0] (HRLHLHPDF40R).

### PM, 2026-12-29

Decision: `PIC ZZ9 VALUE ZERO`, the word, gives `000` in VALUE and SET, and the condition compares with it: only a numeric literal is as if moved (HRLHLHPDF40R), and ZERO is alphanumeric outside MOVE (HRLHLHPDFA02). The docs call it our reading of these two pages. Affected: SET gave `  0`.

### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, 7476cc0ce). A row moves with its id into the table of its area, with its case program, when it is coded. NUM-400 to 412; evidence `#mf-value-zero-edited`. VALUE is right today; the defect is SET of the level 88 (gives `  0`, condition false).

## Review 1 (RETURN)

Review of T0945 and T0947 (second round), T1004 and T1006. By reading only: nothing compiled, the new cases were not run, and generated files are still open (Unspecified.java, options_dump, move-arithmetic.tsv). What I ran: cobc 3.2, and main's older binary, only where named below.

**T0945: PASS.** All three points are corrected: `filled.rs` with NUM-383, the guide's remedy with 10 digits and a sign, and old/new results in en, zh and ja.

**T0947: RETURN, one point.** The first-round points are corrected: UFI056 is gone, FILES-490 is 00, and a read-only mount gives 37 in Rust and Java.
1. Wrong result without a word (GC). `crates/cobaltite-ir/src/files.rs:1322` now sends the record as characters, and `docs/using/read-into.md` (3 languages) says "as cobc 3.2 does, for every file". Our MOVE of such characters to a number is not cobc's.
   - READ INTO `PIC 9(6)`, record holding -12: cobc gives `000000` for `S9(4) COMP-3` and `000001` for `S9(4)`.
   - Main's older binary, MOVE of the same bytes from a PIC X redefinition: `000023` and `000012`. READ INTO now takes that MOVE (inferred, not run on this branch).
   - `S9(4)` INTO `---,--9.99`: cobc `0.00`, ours `12.00`.
   - FILES-492 and 505 only have COMP-3 into PIC X and unsigned digits. Correct the MOVE or refuse, and add signed and COMP-3 records into a number and an edited item. Missed before: my first round only confirmed the cobc side.
2. Doubt: the evidence (`#mf-status-readonly-folder`) lists the record area after 9/018 as not told, but the design says it stays as it was, and no point or guide line says so.

**T1004: RETURN, small.** The rule, SET TO TRUE/FALSE, the old/new rows and the three languages are right.
1. Stale at the join: "`INITIALIZE ... TO VALUE` is not executed yet" (`docs/dialects/compatibility/README.md:887`, zh, ja) and NUM-413 `refused`. Commit 8635004dc (T1049), already under T1006's branch, executes it for MF (table-428, 429). Remove the line and set NUM-413 to its result there. The line also gives no reason and stands under SET.
2. SET TO FALSE now reaches two more places without a test: `FALSE B"0"` of a PIC 1 item (`conditions.rs`, `condition_value`), and `FALSE 0` with BLANK WHEN ZERO (UDT061, default and unguaranteed).
3. The compatibility line says "the same for IBM and RM/COBOL" for TO FALSE too; the guide row and `set_to_false_by_dialect` have no RM. Test it or limit the sentence.

**T1006: RETURN, small.**
1. Affected programs not told: with Server Express 2.0 to 5.1, `CURRENT-DATE"MMDDYY"` was accepted and is now refused (MF.toml `CURRENTDATE`). `docs/using/directives.md` (3 languages) never names it; it needs old, new, the message and what to do (remove the directive).
2. Valid code still refused, with a wrong reason. `INITIALIZE N REPLACING NUMERIC DATA BY b"101"` with a numeric N goes through `operand_or_dbcs_literal` (`strings.rs`, REPLACING) to UDI080 "its size counts", which it does not.
   - The same path: `GOBACK GIVING b"1"` (`statements.rs:2327`) and `BY VALUE b"1" SIZE 4` (`calls.rs:1051`, where the size is written).
   - `options.md` (3 languages) and the design say "wherever a numeric literal may be". Use `number_value` there or name the exceptions, with cases.
3. ACUSYNC with REDEFINES is silent. `05 A PIC X. 05 B PIC X(8). 05 C REDEFINES B COMP-2 SYNC.` leaves C at offset 1, not on 8, yet pads the group to 16 (`layout.rs`, `group`, `largest_alignment`). The old text called REDEFINES not told; the new text drops it without a page, row or test. Add it to UDI081 or cite a page.
4. UDI081, evidence: BKRFRFDATAS046 has `-Dl4`, which cuts the largest boundary back to 4, the nearest text to `MFSYNC"4"`. Record it in `searched` and say why it does not settle the point.

**For the PM**
- Join of T1004 and T1006: both change the level-88 loop in `conditions.rs`. T1006's `binary_number` has to move into T1004's `condition_value`, or `FALSE b"101"` of a numeric item is refused. Add that case.
- The evidence for UDI080 to 082 and UFI055 says "WebSearch/WebFetch, no browser"; the evidence rule asks for a real browser before a point is registered.
- Proposed line for cases.md: "a rule which sends an item as characters is tried with a signed and a COMP-3 item into a number, beside cobc".

I found no task ids or history wording in the added lines, and the CJK spacing is clean. I changed no repository file.

## Review 2 (PASS)

Review of f8ec3fc60, 317cfb119, ba2f8b3b2 and 8a2a0a3ae on 569d9b11d, by reading. I compiled nothing and ran none of the new code. I tried single programs with the main checkout's build of 2026-12-29 00:53, which has none of these commits, and measured cobc 3.2.

**Verdicts: T0945 PASS, T0947 PASS, T1004 PASS, T1006 RETURN (3 points; 1 and 2 make a test red).**

T1006: holding up
1. **`NOACUSYNC` is refused, but the guide recommends it and a test expects it to run.**
   - `crates/cobaltite-rules/directives/MF.toml:210` has only the form `plain = true`. `matches` (`directive_files.rs:112`) takes the NO form only with `no = true`, and the commit does not change that.
   - The old build says `not supported: the option NOACUSYNC` for `$SET ACUSYNC NOACUSYNC`.
   - Red: `guide_directives.rs:980`, row `("ACUSYNC NOACUSYNC", "09")`.
   - False: `docs/using/directives.md:692`, and line 694 in zh and ja.
   - Page: GUID-363C40C7 names no NO form. The diagrams of ED 2.3 and 2.3 U1 have an empty branch there; the later ones have none. So remove the sentence and the row rather than add the form. The advice can be to take `SYNC` away.
2. **The guide's program does not run with `DIALECT"ACU"`, and the test expects 16.**
   - `directive-sets/MF.toml`, `[dialect.ACU]`, sets `COMP2"DECIMAL"`. `COMP-2` then needs a PICTURE (GUID-01D331BD), and `RATE-VALUE COMP-2 SYNC` has none.
   - The old build says `the length of V is not known: no PICTURE`. `build.rs:2001` and the sets are unchanged.
   - Red: `guide_directives.rs:980`, row `("DIALECT\"ACU\"", "16")`.
   - The guide's "a program is affected if it has … `DIALECT"ACU"`" is right for `COMP`, but not for the program it shows.
   - Correction: use `RATE-VALUE PIC S9(18) COMP SYNC` in all three languages. By reading it is 8 bytes, so 9 becomes 16 both ways. Or test the directive `ACU`, which leaves `COMP-2` as it is.
3. **A valid level 88 is refused with a wrong reason** (`crates/cobaltite-ir/src/conditions.rs:572`).
   - `01 E PIC ZZ9. 88 FIVE VALUE b"101".` gets UDI083, "its size counts". `is_number` there has only `Number|Floating`.
   - `VALUE b"101"` of the item itself (`lower.rs`) and `MOVE b"101" TO E` are taken, as both add `numeric_editing().is_some()`.
   - Page: HRLHLHPDF40R, a number there is as if moved to the edited item. `edited_value`, called right after, already does this.
   - `options.md` promises "wherever a numeric literal may be". Add the same condition, and a test with VALUE and FALSE.

T1006: found in order
- The points of the earlier review are answered: Server Express with `"MMDDYY"` is in the guide and tested; so are INITIALIZE REPLACING, GIVING, BY VALUE, REDEFINES beside the boundary, `-Dl4` and `SET … TO FALSE`.
- The boundaries 2, 4 and 8 follow BKRFRFDATAS046, and the group rules follow GUID-363C40C7.

Other tasks
- **T0945:** UAR020 and UAR022 go by the policy of the running program, in Rust and Java, with a test in all three ways (PRT-022). I read the code of the move, not every line of the docs.
- **T0947:** both open points are answered. Rust and Java `movedCharacters` agree line by line. cobc 3.2 gives what the guide says for `"12"`, `" -1.5"`, `"1,234"`, `"1 2"`, `"+7"`, and zero for `"12-"` and `"ab"` in COMP-3 and items with decimals.
- **T1004:** all review points are answered, and both callers of `false_value` are adapted.

Compile errors
I see none in what I read. The author's `cargo check` did not reach interp, java, llvm, native and cli, so check those first.

Notes, not holding
- `Unspecified.java`, `options_dump/{mf.txt,hashes.tsv}` and `design/cases/move-arithmetic.tsv` are still to be generated. Their tests are red until then.
- Doubt: `EVALUATE K` with `78 K VALUE b"101"` goes through `self.value` (`conditions.rs`, `subject`), not `compared_value`, so it is probably refused by UDI083. No test has it.
- `option-effects.md` lists what UDI081 refuses without the redefinition beside the boundary; the guide and `unspecified-behaviour.md` have it.

Proposed line for `cases.md`
"A directive the guide tells people to write (also its NO form, and a DIALECT which sets it): look it up in `directives/*.toml`, and try the guide's own program with each one named, as a DIALECT sets other directives too."

## Review 3 (PASS)

b384862e9: PASS. By reading; nothing built. The two programs named "main" ran on the old main debug binary.
1. CURRENT-DATE by release: carried. The directive's own page in the online help of Net Express 5.0 (rhcdir2c, as recorded in docs/evidence/micro-focus.md:2252; I did not reopen the Wayback copy) says DDMMYY or MMDDYY, default MMDDYY, so it agrees with the DIALECT"MF" list. Only cyadir of 4.0 SP2 to 5.1 says MMDDYYYY, and the same books are already set aside for the DIALECT lists. The register page (lhclan_20, NE 5.1) has X(8), MM/DD/YY. Defaults, all four values and UDI082 are tested on both sides of 4.0; en, zh and ja agree.
2. `b""`: GIVING (MDR-558, 559), level 88 of an edited item (MDR-564) and EVALUATE of a level 78 (MDR-565) are in the case table for the three ways. Reference modification and LENGTH OF are tested in interp only (micro_focus_binlit.rs, LENGTH OF at each level). The three points of my second T1006 review are answered.
3. Powers: NUM-223, 590 and 591 are right. An exponent that is a power counts as an integer only if its own exponent cannot be negative; otherwise UAR004.
4. Subscript `b""` and `b"" TIMES`: refused before anything runs, pinned in micro_focus_binlit.rs, told in the guide in en, zh and ja with what to write instead.
Notes:
- N1, older than this commit, but in the function it adds; worth correcting now. `is_integer` (crates/cobaltite-ir/src/operands.rs:1344) takes a COMP-1/COMP-2 item as an integer, because `decimals` gives 0 for it. `01 F COMP-2 VALUE 1.5`, `COMPUTE N = 4 ** F` with `--unspecified UAR001=unguaranteed`: main panics at forty.rs:64. That check is a `debug_assert`, so by reading a release build computes 4 ** 15, with only the UAR001 warning. At the default level UAR001 refuses it. Correction: a floating item is no integer, so UAR004, with a test at UAR001=unguaranteed. C10 M0 R4 G0 U6.
- N2: NUM-413 is now `no` for Java (INITIALIZE ... ALL TO VALUE of an edited item) with state `ok`, and I found no reason in design/*.md or the docs. Main's `java` refuses the statement too, so nothing is lost. Add the "not yet" reason. C2 M0 R4 G0 U6.
- N3: rhcdir2c of Net Express 5.0, which now carries the default, is not in reference/; only the Reuze 6.0D copy is. C0 M2 R2 G0 U4.
