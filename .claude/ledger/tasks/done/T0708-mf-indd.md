---
id: T0708
title: Micro Focus - INDD: ACCEPT from the external file
short: ACCEPT 读外部文件
state: merged
worktree: ../koopa-rs-t0708-indd-outdd
branch: t0708-indd-outdd
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.5
actual_min: 113
progress: 100
started: 2026-12-29 02:23
updated: 2026-12-29 12:48
depends: [T0710]
---

## Brief

Row e of the table in section 4 of tasks/T0692-mf-entcobol-four-directives.md (work, tests, page IDs; evidence in sections 1 to 3). UDI030 is split into the end of INDD and the R record of OUTDD.

## Cases

S = settings, I = run, N = compiled, J = Java. "Stops" = the run ends at the statement with a message. The final table: design/cases/mf-indd.tsv.

| # | Input | Expected | Page | Where |
| --- | --- | --- | --- | --- |
| 1 | ACCEPT without FROM, FROM SYSIN, by a mnemonic of SYSIN; INDD plain, "f", "f 80", "f 80 L", "f 80 R" | each reads the next record; SYSIN, 80 and L are the defaults | HRCDRHCDIR3O | I N J |
| 2 | ACCEPT FROM CONSOLE, SYSIPT, DATE; NOINDD | as without INDD | HRCDRHCDIR3O | I J |
| 3 | item shorter than the record | the first characters; the rest of the record is dropped, also for the next ACCEPT | HRLHLHPDF801 | I N J |
| 4 | item longer than the record | goes on with the next records | HRLHLHPDF801 | I N J |
| 5 | line shorter than the record; empty line | spaces after it, as READ of a line sequential file | HRCDRHCDIR3O (READ) | I N J |
| 6 | line longer than the record | as READ of such a line | as 5 | I N J |
| 7 | R: last record not complete | as READ of it | as 5 | I N J |
| 8 | file missing | stops with status 35 of OPEN: no FILE STATUS and no declarative can be given for it | HRCDRHCDIR3O (READ) | I N J |
| 9 | file empty; at its end; again after the end; its end within a long item | new point UDI078: refused at the statement; unguaranteed: what was not read keeps its value | none | I N J |
| 10 | called program, also with INDD: goes on in the same file; after CANCEL too | one external file for the run unit | HRCDRHCDIR3O | I N J |
| 11 | called program with another size or kind | refused at the call, as other EXTERNAL files (COBRT226) | HRCDRHCDIR3O; community 3605 | I N J |
| 12 | the file open as a SELECT too: INPUT; OUTPUT | both read on their own; as two files on one path | one_path | I N J |
| 13 | a file of the program with the same name (FD SYSIN EXTERNAL) | another file, no conflict of descriptions | none tells they are one | I J |
| 14 | two runs at once | both read all | one_path | N |
| 15 | mapped by dd_SYSIN, DD_SYSIN, SYSIN; set by the program before the first ACCEPT | found there | HRCDRHCDIR3O, BKFHFHNAMEU002 | I N J |
| 16 | zoned numeric, group, edited, reference modified, subscripted item; COMP; national, DBCS | bytes as they are; refused for COMP, national, DBCS as today | HRLHLHPDF801 | I J |
| 17 | CHARSET"EBCDIC": L is converted, R is EBCDIC | as other files | community 5056, 5074 | I N |
| 18 | up to level 12: fourth part A or E; without it A | taken where it is what the files do; R with A and L with E refused with CHARSET"EBCDIC" | cyadir | I |
| 19 | USE AFTER ERROR ON INPUT in the program | does not count for this file | none | I |
| 20 | programs which run on main | none change: INDD was refused at the statement | | |
| 21 | nested program | the same file | HRCDRHCDIR3O | I N J |

## Time

- 2026-12-29 02:23 → 02:50 runtime-engineer
- 2026-12-29 03:56 → 04:34 runtime-engineer (points a to e of T0710 included)
- 2026-12-29 04:58 → 05:40 runtime-engineer (points of review 1, T0708 and T0709 together)
- 2026-12-29 06:00 → 06:06 runtime-engineer (5ffa3efb9)

## Log

- 2026-12-26 17:59 pm: created from the split of T0692.

- 2026-12-29 03:01 runtime-engineer: written, not committed; `cargo check --workspace --tests` was clean before the last edits of tests and docs, the tests have no result yet. T0709 is written on top in the same worktree: the state of T0708 alone is the git object in /tmp/claude-1000/s/124976812947/scratchpad/t0708/saved/t0708.commit plus /tmp/claude-1000/s/124976812947/scratchpad/t0708/saved/t0708-new.tgz (new files); T0709 is /tmp/claude-1000/s/124976812947/scratchpad/t0708/saved/t0709.patch and the new files. Left: Unspecified.java, tests, warnings, merge of T0710, precheck.

- 2026-12-29 04:00 runtime-engineer: on 1fe893d96 (T0710 with 247fa695b), staged in the worktree and kept as `refs/keep/t0708` (6026ddce2); T0709 is e8185ad3b on 4d30350f2. First test run: interp `micro_focus_defaults` 12/12, cli `mf_indd` 0/11, `guide_directives` 8/9, interp `micro_focus_dialects` 31/32, java `micro_focus` 138/140. Causes seen: files of lines need `platform` (BKFHFHORGSS005), so tests and guide have to give a rule file; the compiled program does not print the line of assumed rules; Java panics in nest.rs:170 with ACCEPT by INDD; one message of a DBCS item. Then points a to e of review 2 of T0710 as a commit of their own.

- 2026-12-29 04:34 runtime-engineer: committed; precheck against 1fe893d96 ok on i-0cd464944c086fd77.
- 2026-12-29 07:05: correction of review 2 written, uncommitted and untested, in koopa-rs-t0957-mf-small: INDD and OUTDD are directives from Object COBOL 4.1 on (the list of COBOL 3.2, system-reference-2-30, 2-44 and 2-105, has only SYSIN), and `cut` holds only for `since."OC-4.1"`.
- 2026-12-29 12:48 PM: closed, in main with 807810111.

## Result

Commits in t0708-indd-outdd, on 1fe893d96: **3367e6989** (INDD) and **38f3dc39d** (points a to e of review 2 of T0710).

- INDD: `ACCEPT` without `FROM`, from `SYSIN` or its mnemonic reads the external file; run, compiled and Java. UDI078 is the end of the file (unguaranteed: the item keeps its value); UDI030 is OUTDD alone. Cases IND-01 to IND-23, page design/mf-indd.md.
- Lines (`L`) need `platform` in the rules, as READ does; a line longer than the record stops the run, as READ does.
- a: UDI076, UDI077, EXHIBIT, READY TRACE and a real rule file are tested compiled and in Java. Java now translates READY TRACE and RESET TRACE with NOTRACE, which it refused.
- b: the value after DIALECT"MF" has its old origin. c: the rule was corrected, not the words: `run.program-names` of a rule file holds after FOLD-CALL-NAME. d: the branch is removed. e: in option-effects.md, three languages.

Precheck of 38f3dc39d against 1fe893d96: ok (394 s): commit, text, check, clippy, rules, tests. rules checks 40, cli compile/guide_directives/mf_indd 57, interp 46, ir 4, java 146, llvm 2, rules lib 141, runtime 210; 0 failed. No golden or NIST run (no grammar change).

## Result of round 2 (points of review 1)

Commits in t0708-indd-outdd: **9259982af** (merge of batch292), **c57a8c924** (the points), **5ffa3efb9** (the new rule names its test).

- 1: not real. Pointers, references to objects and bit items were refused before, where the item is looked up (crates/cobaltite-ir/src/operands.rs:165). No new refusal; row IND-25 and tests three ways.
- 2: `EXIT PROGRAM` with RM is refused in a program which uses files of INDD or OUTDD, in run, compiled and Java alike.
- 3: by release, the rule `run.files.longer-in-indd-outdd`: cut up to Object COBOL 4.1 (cyadir), from Net Express 3.0 and Server Express 2.0 on as the statement has it. The page is cited in design, evidence and docs.
- 4: SHARE-OUTDD is told as having no effect: one thread; two runs still get 9/065.
- 5: text of `WITH NO ADVANCING` which is not written is told, also when the run stops for another reason (UDI079).
- 6: one name for both is tested, the reason of UDI026 is current, and Java is run for IND-06, 11, 13-16, 23 and OUT-10 to 13, 15.

Tests: precheck of c57a8c924 against 9259982af ok (1229 s): rules 40 and 171, cli 32, interp 46, ir 4, java 160, runtime 213; 0 failed. It does not run `micro_focus_probes`, which failed on c57a8c924 (the rule was in no list of tests). On the tree of 5ffa3efb9 all of interp, ir, llvm and native: 65 binaries, 1709 passed, 0 failed. No golden or NIST run (no grammar change).

Affected: none against main, which refuses these statements. docs/using/directives.md "Dialects of the mainframe" (en, zh, ja) tells the differences by release, RM and the lost text.

## Notes for others

- **Defect found, not corrected (MFD-32, state `defect`):** with `TRACE`, `READY TRACE.` with its full stop alone on a line is taken for a compiler directive (`readyTrace` in crates/cobaltite-grammars/kg/Directives.kg) and dropped without a word; without the full stop it is refused. Needs a grammar change.
- `ORGANIZATION RECORD SEQUENTIAL` of a SELECT is refused ("not supported"), though GUID-6B4CFA02 and GUID-C343BC7C of VC 11.0 ja name it. `ORGANIZATION SEQUENTIAL` runs.
- The page BKFHFHORGSS005, cited in rules and docs for the ends of lines, is in no edition of tests/pages/editions.tsv, so no case table can cite it.

## Review 1 (RETURN)

Review of 1fe893d96..8ee1327a4, by reading only; nothing was built or run, and the test counts are the author's.
**T0708: RETURN (points 1-3). T0709: RETURN (points 2-5). 38f3dc39d (T0710 a-e): PASS.**

**Confirmed from the code or the pages**
1. **ACCEPT into a pointer is now executed** (T0708): `crates/cobaltite-ir/src/functions.rs:1311`, `_ if matches!(from, Input::File(_)) => {}`, skips `check_move`, which refuses `Kind::Pointer` (`statements.rs:2588`). `$SET INDD"in"`, `01 P USAGE POINTER.`, `ACCEPT P` puts characters of the record into the address. Expected: refused before anything runs, as without INDD. The test comment says "What the statement refuses without INDD, it refuses with it", but IND-18 has no pointer row. `OBJECT REFERENCE` takes the same arm: decide it and add a row.
2. **RM: Java differs from run, and a refusal is bypassed** (both tasks). `cobaltite-java/src/statements.rs:1733` (`close_on_exit`) closes every own file at EXIT PROGRAM, so also the shared INDD/OUTDD file. run leaves EXTERNAL files open (`interp/src/files.rs:858`, unless `cancel_closes_externals`).
   - Program: P and S with `$SET RM INDD"in"`; P does ACCEPT, CALL 'S' (ACCEPT, EXIT PROGRAM), ACCEPT. Java opens the file again and reads record 1; run reads record 3. With OUTDD, a `NO ADVANCING` text in S meets UDI079 at EXIT PROGRAM.
   - `cobaltite-ir/src/statements.rs:2359` refuses RM with EXTERNAL files, but counts only `self.program.files`, not those by directive. Expected: the same refusal in all three ways, with a row and a test.
3. **Evidence against the result was removed.** cyadir of Object COBOL 4.1, SYSIN: maximum 80 for SYSIN and 132 for SYSOUT, "Larger records are truncated to these maximums"; its INDD and OUTDD pages say their defaults are those of SYSIN. The diff deletes that sentence from `option-effects.md` (old line 968).
   - IND-23 then says "no page tells what becomes of it" and refuses a line which is too long. `design/mf-outdd.md` rules out cutting without naming this page. "SYSOUT without truncation" (fix 1109429, ED 4.0) stands in the evidence as not opened.
   - Expected: cite the page in design, evidence and docs, and decide by release. For OUTDD, wrapping rests on articles 11694 and 20479 (Server Express 4.0 SP1); before that the only page says cut. For INDD, cut or say why not.
4. **SHARE-OUTDD is taken without a word although OUTDD now runs** (T0709). `directives/MF.toml:4385` has `nothing = true`, and `option-effects.md:649` (zh and ja too) still lists it under what "only counts for what is refused in any case". HRCDRHCDIR82: with it several threads can write the file, without it a file lock error. Expected: correct the docs, add a row, and carry it out or tell that it has no effect. Doubt: the page says threads; whether two runs count is not told. Two runs stop with 9/065 here.
5. **Abnormal end with text waiting has no row and no test** (T0709). `DISPLAY 'two' WITH NO ADVANCING`, then a run-time error: at the default the text is dropped and only the first error is told (`native/src/lib.rs:398`, `interp/src/lib.rs:365`, Java `closeAllAfterError`). `design/mf-outdd.md` step 4 says so, the guide does not. Expected: tell the lost text, and a row at the default and at `unguaranteed`, in all three ways.

**Smaller, same round**
- `mf_outdd.rs:369` says "INDD and OUTDD with one name are two files", but the test uses `in` and `out`. Test one name for both (I expect 9/065), or correct the comment.
- UDI026 (SYSIN) still gives as its reason that no manual tells when the files are opened and closed, and `option-effects.md:701` says "`SYSIN`, as for `INDD`". Both are out of date; may be a follow-up.
- Java is only `read`, not run, for IND-06, 11, 13-16, 23 and OUT-10 to 13, 15. Point 2 shows that this is not enough for shared files.

**In order:** UDI030, 078 and 079 are tested at their place at the default, `measured` and `unguaranteed`, in run and Java. Compiled: 078 and 079 at all three, 030 at the default and `unguaranteed`. Size 0 is refused; bit items stay refused. HRCDRHCDIR3O, 4Z, HRLHLHPDF80D and the OUTDD articles say what is cited, but for point 3. No program that runs on main was found to change through INDD or OUTDD, as main refuses those statements. The guide (en, zh, ja) agrees, and its examples are tested.
**Not read:** HRLHLHPDF801 beyond its syntax rules, BKFHFHSHAFS012, BKFHFHNAMEU002, `options_dump/hashes.tsv`, the ja and zh `unspecified-behaviour.md`, graph and lint output for these statements, and the cause of the failed Java test (T0875).

## Review 2 (PASS)

Two second reviews, by reading. For B I also ran single table programs with target/debug/cobaltite of the main checkout (00:53, older than both branches). No builds. The test counts are the authors'.

A. T0708 / T0709 (9259982af, c57a8c924, 5ffa3efb9): PASS

**Points of review 1**
- **1, not real: confirmed.** ACCEPT looks the item up through `changed` and `place` (crates/cobaltite-ir/src/operands.rs:327, 165). That refuses pointers and object references before the arm for INDD. Bit items are refused too. IND-25 tests all of them in run, compiled and Java.
- **2, done.** The refusal of EXIT PROGRAM with RM is made at the end of lowering (lower.rs:681), so all three ways share it, also when the ACCEPT comes after the EXIT PROGRAM. GOBACK with RM is tested.
- **3, done, and the page says it.** cyadir of Object COBOL 4.1, SYSIN: "Larger records are truncated to these maximums". Its INDD and OUTDD pages take their defaults from SYSIN. cyadir of Server Express 1.0, 2.0 and 2.2 SP1 does not have the sentence.
- **4 to 6, done.** In en, zh and ja: SHARE-OUTDD, the lost text and one name for both files. The Java rows are now run.
- **Tab in a cut line:** no endless loop, in Rust or in Java.

**Merge:** I compared 9259982af with both parents. In the 21 files changed on both sides no added line is lost and no removed line is back. Files changed on one side only equal that side.

**Must-fix:** none.

**Minor**
1. crates/cobaltite-rules/rules/MF-run.toml:351: `longer-in-indd-outdd = "cut"` is the base value, so it also holds for `MF:COBOL-3.2` and levels 1 to 9. No page says "cut" there. The author's own evidence notes that COBOL for UNIX (system-reference-2-44) has the maxima without that sentence. I found no INDD page in the COBOL 3.2, 4.0.5 and MPE/iX folders. A longer line loses its rest in silence at these releases, and only OC-4.1 is tested. Refuse it before OC-4.1, or call it a conclusion in design and docs. (Confirmed by reading.)
2. docs/unspecified-inventory.tsv: places are out of date. UDI026 says MF.toml:4764, it is 4809. UDI079 says statements.rs:529, the decision is at 552. UDI078 says 485, it is at 506.
3. docs/using/directives.md:395: no test in the CLI tests runs the new example `INDD"cards.txt 200 L"`. guide_directives.rs:785 has `80 L`.

B. T0896 (3140a204a on a36ddafa9): RETURN, table and case programs only

The nine points of the first review are not in the task file. "Review 1 (RETURN)" there holds the author's own report, so I could only check against the line in returns.tsv and the diff. PM: please put the text in.

The counts are right: 376 rows, 290 / 35 / 49 / 2. I compared more than 40 rows with their page and program, all of MDR-332 to 354 among them. The new rows agree with their pages, except for the source of MDR-339 (finding 5).

**Must-fix**
1. **MDR-283, MDR-284 (DBSPACE, NODBSPACE), `refused`: wrong, the directive works.**
   - The programs stop at UDI007 because they give no DBCS level, not because of DBSPACE.
   - With `$set dbcs"3"` and `--encoding shift_jis` they run and show `D` and `A`, as HRCDRHCDIR2J says. (Confirmed by a run.)
   - MDR-282 (NSYMBOL"DBCS") stops at the same UDI007. With DBCS and the encoding set, its `move "A" to a` is refused, so the program is also wrong for its purpose.
2. **Rows `refused` though the page gives the result.** design/mf-directives.md calls exactly this a `defect`.
   - MDR-149: BINLIT"NUMERIC", the default, makes `b"101"` a number (GUID-9B910ADC), so 5.
   - MDR-314: ACUSYNC. The page has the example, a group with a DOUBLE SYNC item is padded to a multiple of 8 (GUID-363C40C7), so 24 here. The MFSYNC rows 142 to 145, refused for the same reason, are `defect`.
   - MDR-146, MDR-147: CURRENT-DATE as DDMMYY, and MMDDYY by default (HRCDRHCDIR2C).
   - All four refusals confirmed by a run. No defect of the task file asks for these results; no. 13 names only the message of ACUSYNC.
3. **MDR-169 (`$set rm`, expected `35` shown) can never hold.** RM sets DISPLAY"CRT", so DISPLAY needs a screen, as MDR-040 has it. With `rm optional-file` the program stops with "this needs a screen"; with `display"console"` added it runs. T0968 has this correction, uncommitted.
4. **MDR-250 (NOBOUND, expected `Z`) is not what the page says for this program.** BOUNDOPT is the default, and HRCDRHCDIR1I says a program which refers beyond the end of a table must give NOBOUNDOPT. Add `noboundopt`. T0968 works from this row.
5. **`ok` rows whose cited page does not give the value.**
   - MDR-289: ARITHMETIC"OSVS" gives 00006. HRCDRHCDIR1A only says "by the rules of OS/VS COBOL".
   - MDR-307: sign byte X"0D". GUID-01D331BD does not name the byte. option-effects.md has the source (Reference Manual 8.1.3, 5-70, and GUID-B64330E4).
   - MDR-339: 無効 in HRCDRHCDIR1L can also mean "without effect". What decides is "rejected" in system-reference-2-33, which only the design page names.
   - Name the deciding source in each row.
6. **Cases which pass for any other error.** 28 programs with `status stops` have no `--- told`.
   - Nine of them also show nothing and check no file: MDR-261, 264, 281, 282, 286, 299, 304, 306, 320. A syntax error in the program would pass. For 281, 282 and 320 the table says only "refused: before it runs".
   - MDR-218, 265 and 268 name an error number in the title and do not look for it.
   - The messages exist, for example "longer than the 4 of REPORT-LINE". Add them, and let the driver refuse `stops` without `told`.

**Minor**
7. MDR-347, 349 and 351 expect 00063, which is also the result when the directive file is not read, as TRUNC is the default. Start from NOTRUNC, as MDR-350 and 352 do. `--- environment` without `=` is dropped without a word (directive_cases.rs:60).
8. For the PM to decide: 50 `ok` rows have `no` for Java, two of them also for compiled (MDR-048, 092). cases.md says "`no` in Java alone is a defect too"; design/README.md allows `ok` with one `yes`. One of the two has to change.

**Docs:** en, zh and ja of execution.md and semantic-rules.md say the same about EXTEND with NOOPTIONAL-FILE, and BKCGCGRMCIS002F015 (ED 2.3 U1) supports it. Spacing is right.

The worktree of T0896 is now on t0967-mf-directives-results with uncommitted work. I read everything from the commit. T0967 and T0968 build on these rows, so tell both where the corrections go.

Lines for .claude/skills/task-work/cases.md
- A `refused` row: read the message. Is it about the directive of the row, or about a setting the program left out (DBCS level, encoding, screen)? Give that setting and run it again.
- A row expects what is also the default: does it still pass when the directive or its file is ignored? Start from the opposite value.
- A directive which sets others (RM: DISPLAY"CRT"; NOBOUND beside the default BOUNDOPT): can the program show its result at all, and does the page of the other one speak against it?
- A rule by release: the base value also holds for every release before the first page. Is there a page for those, or are they refused?
