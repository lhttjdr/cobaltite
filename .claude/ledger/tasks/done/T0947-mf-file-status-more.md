---
id: T0947
title: Micro Focus files - OPEN I-O of a read-only file, of a missing folder, a part record at the end, REWRITE of a line by a shorter one; GnuCOBOL READ INTO with decimals
short: MF 文件状态遗留
batch: 296
state: merged
priority: high
size: M
estimate_h: 4
owner: runtime-engineer
depends: [T0920, T0921]
claims: []
progress: 100
---

## Brief

Rows of design/cases/files.tsv which are `defect` and in no other task: files-301 and 302 (OPEN I-O of an indexed or relative file which may only be read gives 00: 37 or 9/021), files-282 and 283 (OPEN I-O and EXTEND in a missing folder: 9/009), files-065 (a part record at the end: 9/018), files-287 (REWRITE of a line by a shorter one), files-312 (GnuCOBOL: READ INTO and RETURN INTO take the record as characters). files-285 (NOKEYCHECK) is with T0919, files-264 with T0922. Each row becomes `ok` in the three ways, with neighbour rows.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 10:04 → 10:36 runtime-engineer
- 2026-12-29 11:17 → 11:31 runtime-engineer: findings of review 2
- 2026-12-29 11:45 → 12:10 runtime-engineer: the four tasks moved onto 569d9b11d (one time for all four)
- 2026-12-29 12:17 → 13:59 runtime-engineer: common run and corrections (one time for all four)

## Log

- 2026-12-29 10:04 runtime-engineer: started; read brief, Research and the decided rows
- 2026-12-29 10:47 runtime-engineer: both findings are corrected: UFI056 removed (free again), FILES-490 is 00 (HRLHLHPDFA07); a file system mounted read-only counts as protected in Rust and Java (cobc 3.2 measured: 37), with a unit test and `a_read_only_file_system_hrlhlpdf613u907_hrlhlhpdfa07`; FILES-492 is now READ INTO of a numeric-edited record of GnuCOBOL (cobc 3.2: 0012.30); not run yet

- 2026-12-29 10:04 runtime-engineer: codes taken: UFI055 (OPEN INPUT in a missing folder), UFI056 (OPEN INPUT of an indexed file which may only be read), UFI057 (what is left of a line after REWRITE by a shorter one). Rows new-1 and new-2 become FILES-490 and FILES-491

- 2026-12-29 10:34 runtime-engineer: UFI009 in place of UFI057 for the rest of the line, as docs/unspecified-inventory.tsv has UFI009 for exactly this point already; UFI057 is free again. Rows FILES-490 to FILES-507

- 2026-12-29 10:34 runtime-engineer: code, points, cases and docs written in the worktree, not committed: nothing has been compiled or tested (no runs until the PM says so). GnuCOBOL READ INTO measured again with cobc 3.2 (default, ibm, mf): the characters of every record, also COMP-3 and COMP-5

- 2026-12-29 10:36 runtime-engineer: blocked: waits for the pool. Worktree koopa-rs-t0945-numbers-files: T0945 is staged, T0947 unstaged beside it; keep them apart for one commit each. Next: run /tmp/claude-1000/s/124976812947/scratchpad/t0945/run_all.sh on the machine, correct, commit T0945, then T0947, precheck
- 2026-12-29 11:31 runtime-engineer: findings of review 2 corrected: a GnuCOBOL MOVE of characters into a number follows cobc 3.2 (measured; new characters_moved.rs in the runtime, the same in Java), cases FILES-770 to 779, guide page docs/using/characters-to-numbers.md in three languages; the record area after 9/018 is told to be open (FILES-779). Every GnuCOBOL MOVE of characters into a number is affected, not only READ INTO. Nothing compiled or tested; waits for a machine
- 2026-12-29 12:10 runtime-engineer: 317cfb119 (worktree koopa-rs-numbers-directives-295, branch t0945-t1006-295, on 569d9b11d). UFI009 and UFI055 are decided by the policy of the running program (row PRT-023). FILES-777 is in it: DECIMAL-POINT IS COMMA of the program with the statement counts (cobc 3.2, -std default, ibm, mf). Not tested. The common run is in T1006, "Common run".

## Cases

Gone through cases.md, common part and files/numbers. Each row is a case with its page in run, compiled and Java.

| Case | Row |
| --- | --- |
| I-O and EXTEND of a read-only file, each organization | FILES-296, 299 to 302, 496, 497; INPUT 490, 492, 506 |
| missing folder: made (sequential, line sequential, relative, indexed), not made, OPTIONAL, NOT OPTIONAL | 039, 282, 283, 498 to 500; 281, 493, 504; 495 |
| part record: READ, next READ, REWRITE after it, SORT USING | 065, 491, 501, 502 |
| shorter REWRITE: default, accepted, same and longer | 287, 494; unit test mf-rewrite of cobaltite-runtime |
| SORT and MERGE USING in a missing folder | 503, 507 |
| other dialects unchanged | unit tests a_part_record, a_folder_which_is_not_there |
| GnuCOBOL READ and RETURN INTO | 312, 505 |
| each remedy of the guide runs | 495, 506, file_statuses_as_the_guide_tells |
| does not apply | NOANS85 9/037: refused before the run |

## Result

2026-12-29 13:46: compiled and tested on 569d9b11d in koopa-rs-numbers-directives-295 (branch t0945-t1006-295): 317cfb119, with the corrections of the four tasks in b384862e9. Only the tip compiles; the four commits before it do not each.

## Notes for others

## Research (manual-researcher, 2026-12-29, 09:32 to 10:02 for T1000, T1001, T0929, T0947 and T0945 together)

- Evidence `#mf-status-readonly-folder`: 5121af182, t0997-mf-research. Rows: ~/.cobaltite/patches/batch294/t0947-files-rows.tsv (not in files.tsv, as its states are tied to file_cases.txt; new-1, new-2 need ids).
- Read-only file, OPEN I-O and EXTEND: 37 (NOANS85: 9/037), FILES-296, 299 to 302. This is a reading of three pages, not one sentence: class "follows".
- Missing folder: 9/009 (039, 282, 283). Part record: 9/018, the next READ 46 (065). Shorter REWRITE: 00 (287).
- Points: OPEN INPUT in a missing folder (281), OPEN INPUT of an indexed file with a read-only index, what is left of the old line.

## Review 1 (RETURN)

Batch 295, read only: nothing compiled or run, except one GnuCOBOL program with cobc 3.2. Worktree /home/demo/Workspaces/koopa-rs-t0945-numbers-files. The later Java change (item name in the error-163 message) is read: no finding.

**T0945: RETURN**
1. Java loses the sign without a word. `crates/cobaltite-java/src/filled.rs:104`: `is_cut = !checked && *unchecked != Unchecked::CUT` is the wrong way round, because CUT means "every target keeps the digits which fit".
   - `MOVE` of a function to a number is lowered with CUT (`crates/cobaltite-ir/src/statements.rs:738`; `assign`, :1839, too).
   - Program: `01 N PIC S9(3) VALUE -100. 01 A PIC S9 SIGN LEADING SEPARATE. MOVE FUNCTION INTEGER(N) TO A DISPLAY A`. `run` and compiled go through `put_result` and give `-0`; Java does not find A and gives `+0` (HRLHLHDPF60RS005). No NUM case has a function as source.
2. The guide's remedy changes data without a word. `docs/using/numbers.md`, "Other numbers which stop or are refused" (zh and ja too), says to `MOVE` to a `DISPLAY` item first, and its example uses `COUNT-D PIC 9(9)`.
   - `BINARY-LONG` has up to 10 digits and a sign: 2147483647 becomes 147483647, and -12 becomes 12. `PIC X(8) COMP-X` can have up to 20 digits.
   - Use a signed item with enough digits, and say that the size matters.
3. The same table does not say that these programs ran before, or what they gave: `BINARY-*` to characters, X(8) to or compared with characters, the COMP-3 half byte. Give old and new, as `file-statuses.md` does. "Without the sign" should also be called the older result.

No other difference between the ways found. The inline code takes only COMP-3 with an odd number of digits, so UAR020 always reaches the runtime. It takes the sign before the digits are cut.

**T0947: RETURN**
1. UFI056 refuses valid code, and its text is false. `crates/cobaltite-rules/unspecified/files.toml` [UFI056] says "no later manual repeats it or tells the contrary".
   - HRLHLHPDFA07 (ED 2.1), General Rules for Formats 1 and 2 (all files), Table 1: `INPUT`, file available: "Normal open". Available means "physically present and … recognized by the file handling system".
   - FILES-506 (relative) already takes 00 from that page, and FILES-295 (sequential) too. The only page against it is user-guide-35 of HP MPE/iX 5.0, about "the index portion of the file". The later manual wins.
   - Program: FILES-490, `OPEN INPUT` of a read-only indexed file; it gave 00 before and stops now. Expected: 00, no point. Correct the evidence, guide (three languages), registry, FILES-490 and 492.
2. Rust and Java differ on a file system mounted read-only. `is_write_protected` (`crates/cobaltite-runtime/src/files.rs`) and `not_opened` know only `PermissionDenied`; such a mount gives `ReadOnlyFilesystem`. Java asks `Files.isWritable`, which is false there.
   - `OPEN I-O` of an indexed or relative file: Java 37; `run` and compiled 00, and the changes fail only at `CLOSE`, the defect this task removes. Sequential: 30 against 37.
   - Treat both error kinds alike, with a unit test of the mapping.

The guide names every other status change I found, old and new, in en and zh (ja not read in full). The refusals have tests at their places, at both levels. After 9/018 the record area stays as it was in `run` and Java. Pipes and devices do not reach UFI055.

**Notes**
- cobc 3.2 confirms `READ INTO`: `9(3)V9` with 12.3 gives 0123.00, COMP-3 -12 gives 0. A numeric-edited record `ZZ9.9` with 12.3 gives 0012.30 in `9(4)V99`; no case has it, please add one, as the record now goes as characters there too.
- Proposed for cases.md: "A `MOVE` whose source is a function is lowered as `Compute`: test it beside `MOVE` of an item." And: "Before a point is registered, read the general rules and tables of the statement's own page, not only the status pages."

## Review 2 (RETURN)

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

## Review 3 (PASS)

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

## Review 4 (PASS)

b384862e9: PASS. By reading; nothing built. The two programs named "main" ran on the old main debug binary.
1. CURRENT-DATE by release: carried. The directive's own page in the online help of Net Express 5.0 (rhcdir2c, as recorded in docs/evidence/micro-focus.md:2252; I did not reopen the Wayback copy) says DDMMYY or MMDDYY, default MMDDYY, so it agrees with the DIALECT"MF" list. Only cyadir of 4.0 SP2 to 5.1 says MMDDYYYY, and the same books are already set aside for the DIALECT lists. The register page (lhclan_20, NE 5.1) has X(8), MM/DD/YY. Defaults, all four values and UDI082 are tested on both sides of 4.0; en, zh and ja agree.
2. `b""`: GIVING (MDR-558, 559), level 88 of an edited item (MDR-564) and EVALUATE of a level 78 (MDR-565) are in the case table for the three ways. Reference modification and LENGTH OF are tested in interp only (micro_focus_binlit.rs, LENGTH OF at each level). The three points of my second T1006 review are answered.
3. Powers: NUM-223, 590 and 591 are right. An exponent that is a power counts as an integer only if its own exponent cannot be negative; otherwise UAR004.
4. Subscript `b""` and `b"" TIMES`: refused before anything runs, pinned in micro_focus_binlit.rs, told in the guide in en, zh and ja with what to write instead.
Notes:
- N1, older than this commit, but in the function it adds; worth correcting now. `is_integer` (crates/cobaltite-ir/src/operands.rs:1344) takes a COMP-1/COMP-2 item as an integer, because `decimals` gives 0 for it. `01 F COMP-2 VALUE 1.5`, `COMPUTE N = 4 ** F` with `--unspecified UAR001=unguaranteed`: main panics at forty.rs:64. That check is a `debug_assert`, so by reading a release build computes 4 ** 15, with only the UAR001 warning. At the default level UAR001 refuses it. Correction: a floating item is no integer, so UAR004, with a test at UAR001=unguaranteed. C10 M0 R4 G0 U6.
- N2: NUM-413 is now `no` for Java (INITIALIZE ... ALL TO VALUE of an edited item) with state `ok`, and I found no reason in design/*.md or the docs. Main's `java` refuses the statement too, so nothing is lost. Add the "not yet" reason. C2 M0 R4 G0 U6.
- N3: rhcdir2c of Net Express 5.0, which now carries the default, is not in reference/; only the Reuze 6.0D copy is. C0 M2 R2 G0 U4.
