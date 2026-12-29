---
id: T1006
title: Micro Focus - BINLIT NUMERIC, ACUSYNC and the forms of CURRENT-DATE: the page gives the result, we refuse
short: MF：3 个指令的结果未实现
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-numbers-directives-295
branch: t0945-t1006-295
depends: [T0967, T0968]
claims: [rules of BINLIT, ACUSYNC, CURRENT-DATE; layouts]
progress: 100
batch: 296
---

## Brief

Defects 27 to 29 of T0896: MDR-149 BINLIT"NUMERIC", the default, b"101" is the number 5 (GUID-9B910ADC); MDR-314 ACUSYNC, a group with a DOUBLE SYNC item is padded to a multiple of 8 (GUID-363C40C7); MDR-146 and 147 CURRENT-DATE as DDMMYY, MMDDYY by default (HRCDRHCDIR2C).

## Log

- 2026-12-29 10:41 runtime-engineer: started without a machine; one worktree and branch for T1004 and T1006
- 2026-12-29 10:54 codes UDI080 (numeric b"" as text or over 64 digits), UDI081 (ACUSYNC with MFSYNC"2"/"4" and an item of 8 bytes), UDI082 (CURRENT-DATE with four digits of the year) taken. Worktree koopa-rs-t1006-directives (branch t1006-directives, on 920245bf0 of koopa-rs-join-directives-294 with t0997-mf-research), as the table and runner of the directives are only there.
- 2026-12-29 11:08 runtime-engineer: code, cases, tests, docs (3 languages), design and evidence written, all staged in koopa-rs-t1006-directives, nothing compiled or tested; waits for a machine
- 2026-12-29 11:36 runtime-engineer: UDI080 is now UDI083 (UDI080 belongs to T0929). Findings corrected: number_value in INITIALIZE REPLACING NUMERIC, GIVING and BY VALUE; ACUSYNC with REDEFINES beside the boundary refused (UDI081); -Dl4 recorded; guide for CURRENT-DATE"MMDDYY" with Server Express; SET TO FALSE with b"101"; cases MDR-556 to 563. T1004 and T1006 are one stack in koopa-rs-t1006-directives, uncommitted; koopa-rs-t1004-t1006 is superseded. Nothing compiled or tested; to be rebased on batch294
- 2026-12-29 12:10 runtime-engineer: 8a2a0a3ae (worktree koopa-rs-numbers-directives-295, branch t0945-t1006-295, on 569d9b11d). binary_number stands in condition_value beside T0916's edited_value. Not tested. The common run is in T1006, "Common run".

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 10:53 → 11:08 runtime-engineer
- 2026-12-29 11:31 → 11:36 runtime-engineer: findings of the review
- 2026-12-29 11:45 → 12:10 runtime-engineer: the four tasks moved onto 569d9b11d (one time for all four)
- 2026-12-29 12:17 → 13:59 runtime-engineer: common run and corrections (one time for all four)
- 2026-12-29 14:00 → 14:06 runtime-engineer: N1 and N2 of review 3, without a machine
- 2026-12-29 17:57 → 18:30 runtime-engineer: failures of the first full test of batch 296
- 2026-12-29 18:30 → 18:38 runtime-engineer: four cases of directive_cases

## Result

2026-12-29 13:46: compiled and tested on 569d9b11d in koopa-rs-numbers-directives-295 (branch t0945-t1006-295): 8a2a0a3ae, with the corrections of the four tasks in b384862e9. Only the tip compiles; the four commits before it do not each.

`b""` is a number by default, `ACUSYNC` aligns by the boundaries of ACUCOBOL-GT, `MOVE CURRENT-DATE` works with both forms. UDI081 to UDI083 are refused at every level (no value is known). `UDI081` also has items of more than 8 bytes and groups with `OCCURS DEPENDING ON`, which the rows did not name. Server Express 2.0 to 5.1 refuse `"MMDDYY"` and `"DDMMYY"`, which their page does not have; `"MMDDYY"` was taken there before. Two entries of MF.toml are changed, not only added (`ACUSYNC`, `CURRENTDATE`). To generate on the machine: `Unspecified.java`, `tests/options_dump`.

## Cases

The rows MDR-533 to 555, 146, 147, 149, 314 of `design/cases/mf-directives.tsv`; MDR-437 is gone.

## Notes for others

- 2026-12-29 07:22 manual-researcher: evidence is in commit 17d35b952 in t0997-mf-research (worktree koopa-rs-t0997-mf-research), docs/evidence/micro-focus.md#mf-binlit-acusync-current-date.
  Cases to pin:
  - BINLIT (GUID-9B910ADC): b"101" is 5 by default and with "NUMERIC"; boolean with "BOOLEAN" and behind an item of PIC 1. Not told: the most digits, the size as text.
  - ACUSYNC (GUID-363C40C7, BKRFRFDATAS046): DOUBLE SYNC and PIC X, in both orders, 16 bytes; COMP SYNC of 1-2, 3-4 and 5-8 bytes; a nested group and OCCURS; without the directive as today. Not told: with NOIBMCOMP or a lower MFSYNC.
  - CURRENT-DATE (HRCDRHCDIR2C, HRLHLHCLANU020): MM/DD/YY by default, DD/MM/YY with DDMMYY, X(8), lower case value too. Not told: DDMMYYYY and MMDDYYYY of Server Express 2.0 to 5.1 in X(8).

### PM, 2026-12-29

Research accepted (17d35b952). The silent points become registered points, refused by default; what is settled is coded.

### Research, 2026-12-29

Rows: `design/cases/rules-to-code.tsv`, page `design/rules-to-code.md` (branch t0997-mf-research, aa8b37f1f). A row moves with its id into the table of its area, with its case program, when it is coded. MDR-533 to 555; evidence `#mf-binlit-acusync-current-date`. ACUSYNC works with NOIBMCOMP too (read from directive ACU and "always"). New points: b"" as text or over 64 digits; ACUSYNC with MFSYNC"2"/"4" and 8 bytes; years of four digits. MDR-437 goes.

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

## Common run (T0945, T0947, T1004, T1006)

Worktree /home/demo/Workspaces/koopa-rs-numbers-directives-295, clean, 8a2a0a3ae on 569d9b11d. One machine, `<id>`. Not compiled as it stands: a `cargo check` of the state before showed two errors in cobaltite-ir, both corrected; the crates behind it (interp, java, llvm, native, cli) were not reached.

1. Compile, all errors at once:
   `/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh <id> /home/demo/Workspaces/koopa-rs-numbers-directives-295 'cargo check --locked --workspace --tests --keep-going -j 8' > check.log 2>&1`
2. Generated files, which come back as a patch in base64:
   ```
   /home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh <id> /home/demo/Workspaces/koopa-rs-numbers-directives-295 '
     COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test --locked -j 8 -p cobaltite-rules --lib options::dump
     COBALTITE_WRITE_UNSPECIFIED=1 cargo test --locked -j 8 -p cobaltite-java --test unspecified
     COBALTITE_WRITE_CASES=1 cargo test --locked -j 8 -p cobaltite-cli --test arithmetic_cases the_table_has_the_cases
     echo BEGIN; git diff | base64 -w0; echo; echo END' > gen.log 2>&1
   sed -n "/^BEGIN$/,/^END$/p" gen.log | sed "1d;\$d" | base64 -d > gen.patch
   git -C /home/demo/Workspaces/koopa-rs-numbers-directives-295 apply gen.patch
   ```
   The patch may hold only `crates/cobaltite-rules/tests/options_dump/{mf.txt,hashes.tsv}`, `crates/cobaltite-java/src/Unspecified.java` and `design/cases/move-arithmetic.tsv`. Read it: new options `current_date`, `synchronizes_groups`; points UAR020 to 022, UFI055, UDI081 to 083; rows NUM-370 on. `Unspecified.java` goes with the commit of its points, the dump with T1006, the table with T0945 and T1004.
3. Related tests, after the patch:
   ```
   /home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh <id> /home/demo/Workspaces/koopa-rs-numbers-directives-295 '
     cargo test --locked --no-fail-fast -j 8 -p cobaltite-rules -p cobaltite-runtime -p cobaltite-ir -p cobaltite-semantics -p cobaltite-interp -p cobaltite-java
     cargo test --locked --no-fail-fast -j 8 -p cobaltite-cli --test arithmetic_cases --test file_cases --test control_cases --test directive_cases --test policy_of_file --test guide_directives --test three_ways -- --nocapture' > test.log 2>&1
   grep -E "test result|FAILED|panicked|error:|overflow|signal|Skipped" test.log
   ```
4. `/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh <id> /home/demo/Workspaces/koopa-rs-numbers-directives-295 'tools/dev/precheck.sh 569d9b11d'`

## Review 2 (RETURN)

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

### Result of the common run (2026-12-29 13:46)

- Green at b384862e9: cargo check of the workspace without warnings; rules (lib and all tests), interp micro_focus, micro_focus_binlit, micro_focus_bits, java unspecified, all directive cases, the number cases and file cases which were red, the guide tests of the changes, policy_of_file `folder_and` and `pipes_of`. In the first run, not run again since: runtime, semantics model, interp programs and gnucobol, java gnucobol, control_cases, and the other number, file and policy cases.
- Precheck (base 569d9b11d) on 9bd8cff2e: commit, text, check, clippy, rules ok; tests 1167 passed, 4 failed: the three below, and `every_row_has_its_program` (state of FILES-776), corrected in b384862e9 and run again green. The precheck ran the number, file, guide and policy tests whole.
- Red on 569d9b11d already, corrected in batch295 by others: `return_code_given_to_a_contained_program_hrlhlhpdf804`, `lines_of_trace_and_enter_…`, `directives_in_the_middle_of_a_program_…`.
- CURRENT-DATE changed after the review: years of four digits are the default only in Server Express 2.0 and 2.2. From 4.0 on the online help counts for the lists of DIALECT, and DIALECT"MF" has "MMDDYY" there; so the register runs with MF:SX-4.0-SP1 to 5.0, and all four values are taken.
- NUM-223 (T0916): `2 ** (3 ** 2)` runs, in the three ways; NUM-590, 591 are new. It was a refusal (UAR004), not a wrong result.
- NUM-139 (T0916): the run ends at the division by zero in all ways, as the page has it; only the number 048 is missing in the message. Not small: `Fault::DivisionByZero` is also that of functions and powers, which CHECKDIV does not name, and Java shows its own words. No wrong result.
- Not yet: a b"" literal as a subscript (`C(b"11")`, read as a function without its keyword) and before TIMES (not read): both need the grammar; refused, pinned in micro_focus_binlit.rs, told in the guide.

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

### N1 and N2 of review 3 (2026-12-29 14:06): written, uncommitted, not compiled, not run

In koopa-rs-numbers-directives-295 on b384862e9; copy: ~/.cobaltite/scratch-moved/t1006/after-b384862e9.patch.
- N1: `is_integer` takes no COMP-1 or COMP-2 item for an integer: UAR004. NUM-592 (UAR001 by default, UAR004 at UAR001=unguaranteed, a new part `--- unguaranteed <code> refused` of the number cases), NUM-593 (what to do), six powers in `floating_items_unguaranteed_uar001_hrlhlpdf603s005`. Guide numbers.md, unspecified-behaviour.md, design.
- N2: Java refuses INITIALIZE with FILLER, VALUE or DEFAULT as a whole (`initialize` in cobaltite-java/src/statements.rs): it only sets zero and spaces. Told in design/move-arithmetic.md and compatibility/execution.md.
- `--- not yet` for NUM-413, mdr-534, 542, 543 and FILES-776: only the runners of batch295 read them, so these three tables do not run on this branch before the merge.
- To run after the merge: `COBALTITE_CASES=NUM-592,NUM-593,NUM-413,NUM-160,NUM-591`, `the_table_has_the_cases`, `COBALTITE_CASES=mdr-534,mdr-542,mdr-543`, `COBALTITE_CASES=FILES-776`, interp micro_focus `uar001`, manual_pages, docs_contents.

### Main 71a5ff7b3 taken in (2026-12-29 16:02): not committed, not compiled, not run

Patch against main with the four tasks and N1, N2: ~/.cobaltite/patches/batch296/t0945-t0947-t1004-t1006-on-main-71a5ff7b3.patch; tests: t0945-t0947-t1004-t1006-tests.txt beside it. The worktree has the merge open (MERGE_HEAD).
- Cases and tables joined by their ids, no id twice; `--- level` of file_cases.txt is main's `--- unguaranteed`.
- SET ... TO FALSE: main's code and message (`... has no FALSE phrase in its VALUE clause ...`); GnuCOBOL, which main refuses as not yet, stays executed (a MOVE, cobc 3.2; `set_to_false_by_dialect_hrlhlhpdfc03`).
- b"" as a number stands in main's `value_of_condition` and `named_value`, also for a constant.
- DIVIDE in Java: the sign of zero of T0945 and the P of the quotient of main together.
- Not told by git, found by reading: COUNTS_BY_PLACE has 32 entries, markup.rs calls `false_value` of main, a test calls `cobaltite` with the dialect.
- hashes.tsv has to be written again in the pool.

## Failures of batch 296, first full test (patch on refs/join296/29, applies to /31)

- Patch: ~/.cobaltite/patches/batch296/t1006-b296-failures-on-join296-29.patch, not committed. Logs of the runs: ~/.cobaltite/scratch-moved/t1006/b296*.log.
- binlit_guid_9b910adc: the code is right (UDI083), the expectation was old.
- file_of_sort_and_merge_hrlhlhpdfc04: UFI055 and 9/009 are right for a missing folder. Behind it: Java told the statement instead of the file at UFI043 (sorting.rs of cobaltite-java), corrected.
- MDV-137, 145, 186 have programs that run. MDV-145 found a defect: what followed a name cut by IDENTIFIERLEN lost its space (`:NAMEFROM T`) in the text of an SQL statement (`join` in syntax.rs, `parts` in assigned.rs of cobaltite-semantics), corrected.
- Second patch, on refs/join296/33: ~/.cobaltite/patches/batch296/t1006-directive-cases-on-join296-33.patch. mdv-148-copy and -replace ran without `--preprocess` (new part `--- preprocess` of the cases); mdv-135-128 had lines over 256 bytes; mdv-153: IDENTIFIERLEN is for the first line (GUID-E0DE015B), MF.toml corrected.
