---
id: T0896
title: Audit of finished work - Micro Focus directives
short: 补查：MF 指令
state: merged
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0896-audit-mf-directives
branch: t0896-audit-mf-directives
depends: []
claims: [design/cases/mf-directives.tsv]
size: M
estimate_h: 2
actual_min: 129
progress: 100
updated: 2026-12-29 12:48
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: each directive with an effect on running programs and each of its values: where it takes effect, in which order, per program; those accepted without an effect that ought to have one.

## Cases

`design/cases/mf-directives.tsv`, prefix MDR: 330 rows with a program each (`apps/cobaltite-cli/tests/directive_cases.txt`, driver `directive_cases.rs`), and 23 rows on tests which are there (MDR-401 on). Page: `design/mf-directives.md`. Tried by run with the binary of main of 00:53; each defect of group A looked up in the code of batch 292. In the table compiled and Java say `yes` for what the driver will ask, not yet measured. Not committed.

## Defects

Pages: Visual COBOL 11.0 ja. None corrected. 1 to 12 go the same way in run, compiled programs and Java (MDR-328 is refused in Java); D only in Java.

### A. Wrong result

| # | Rows | Now | Expected | Page | Where |
| --- | --- | --- | --- | --- | --- |
| 1 | MDR-326, 328, 329 | silent: RETURN-CODE passed BY REFERENCE has the wrong byte order. Default (size 4) and size 8 are kept in the order of the machine: a callee with `S9(9) COMP` sees 16777216 for 1. With `RTNCODE-SIZE"2" RTNCODE-TYPE"COMP5"` the other way round: `S9(4) COMP-5` sees 256 | 1. RETURN-CODE is COMP, and COMP-5 only with `RTNCODE-TYPE"COMP5"` | HRCDRHCDIR5S, GUID-A34A0AD2 | `return_code` in `crates/cobaltite-ir/src/rules.rs`; `return-code = "s9(9)-comp-5"` in `MF-run.toml` |
| 2 | MDR-116 | silent: INIT-BY-TYPE does nothing with `DEFAULTBYTE"0"`, so also with `CHARSET"EBCDIC"` and `MS`, which set it: all items are X"00" | spaces and zeros by the type | GUID-FC6FFD2F | `cleared` in `crates/cobaltite-ir/src/lower.rs` returns at once for `FirstValue::LowValues` |
| 3 | MDR-095 | silent: `CALL "s"` finds S on platform unix without a directive; CASE given explicitly is right | not found: CASE is the default on UNIX | HRCDRHCDIR1R | `program-names = "any-case"` in `MF-run.toml`, whatever the platform; calls-128 pins the present behaviour |
| 4 | MDR-220, 330 | silent in the run (told in options.md:263): OPEN of an indexed file with fewer or more alternate keys than it was written with gives 00 | 39, KEYCHECK being the default | HRCDRHCDIR3Z | the file does not keep its keys, `crates/cobaltite-runtime/src/keyed.rs` |
| 5 | MDR-090 | `STICKY-LINKAGE"1"`: an ENTRY without USING loses the parameter of the call before, the run stops at the second CALL of the page's example | "aa" there, and the stop at the third CALL | HRCDRHCDIR6S | `Based::unlinked` in `crates/cobaltite-ir/src/pointers.rs` assumes a program without ENTRY |
| 6 | MDR-131 | BOUND: subscripts `(1 5)` of a table 2 x 3 stop the run | runs: only the composite subscript is checked | HRCDRHCDIR1H | the check of each subscript |

### B. Valid code refused

| # | Rows | Now | Page |
| --- | --- | --- | --- |
| 7 | MDR-137 | `$set CONSTANT EXP_DATE (2024)`, the example of the page: "EXP_DATE is not defined". Any name with an underscore | HRCDRHCDIR24 |
| 8 | MDR-181 | `$set fdclear` between two SELECT, the example of the page | HRCDRHCDIR35 |
| 9 | MDR-044, 073, 079, 159, 298, 406 | APOST/QUOTE, FP-ROUNDING, ZEROLENGTHFALSE, ASSIGN, IGNOREEXEC, FILETYPE in the code: refused although the page has "any" | 19, 5E, 8R, 7G, 1D, GUID-BD48A3B0, 37 |
| 10 | MDR-217 | RDW: `rdw-table (0)`, the example of the page, is refused | HRCDRHCDIR95 |
| 11 | MDR-250 | NOBOUND is accepted and does nothing: a subscript outside the table stops the run; the docs do not say so | HRCDRHCDIR1H |
| 12 | MDR-053, 054, 142 to 145 | COMP-6 with ADDRSV, and MFSYNC with a SYNC item | HRCDRHCDIR21, 83 |

### C. Message

| # | Where | Now |
| --- | --- | --- |
| 13 | COMP-6, MFSYNC, ACUSYNC | "the length of G is not known": the directive is not named |
| 14 | RDW with the subscript 0 | "has no occurrence 0": RDW is not named |
| 15 | `ADDSYN "a" == "b"`, as the example of HRCDRHCDIR13 is written (its syntax has one `=`) | "must be surrounded by spaces", which it is |

### D. Only in Java

| # | Rows | Now | Expected | Page |
| --- | --- | --- | --- | --- |
| 16 | MDR-080 | silent: OLDNEXTSENTENCE has no effect, NEXT SENTENCE goes behind the period | as CONTINUE; run and compiled do it | HRCDRHCDIR4Q |
| 17 | MDR-113, 114 | silent: with INIT-BY-TYPE an index without a value holds spaces, not 1 | 1 | GUID-FC6FFD2F |
| 18 | MDR-223 | NOIOCONV with WRITE FROM a numeric item: `cobaltite java` ends well, its Java does not compile (`setM(text)`, String to int) | the group move, or a refusal | HRCDRHCDIR3U |
| 19 | MDR-056 to 061, 131 | the message of a division by zero and of a subscript is that of the Java library ("Division by zero", "Index 4 out of bounds for length 3"); place and status are the same | the message of run | - |

### E. Found by the review: results of a page

| # | Rows | Now | Expected | Page |
| --- | --- | --- | --- | --- |
| 20 | MDR-168 to 170 | refused: OPEN EXTEND of a missing file with NOOPTIONAL-FILE, also where RM sets it | 35, no file | BKCGCGRMCIS002F015 (ED 2.3 U1), HRLHLHPDFA07 |
| 21 | MDR-065 to 072 | refused, UAR001: FP-ROUNDING with a floating receiver or sender | 009/008 (VSC2, COBOL370 and its like), 008/008 (OSVS), 008/007 (ISO2002, NO) | HRCDRHCDIR8R |
| 22 | MDR-272, 274 | refused, UDI033: DE-EDIT"1" | 30456 | HRCDRHCDIR2K |
| 23 | MDR-028, 076, 287 | refused: NATIVE"EBCDIC" alone, ODOOSVS, IDENTIFIERLEN"30" | rows | HRCDRHCDIR4I, 4N, 8Z, GUID-E0DE015B |
| 24 | MDR-342 | NOBOUND with BOUNDOPT: the subscript 102 of 50 stops the run (as 11) | element 2 | HRCDRHCDIR1I |
| 25 | MDR-353, 354 | silent: NOKEYCHECK, READ and START by a key which the file does not have give 00 | 39 | HRCDRHCDIR3Z |
| 26 | MDR-337, 338 | COMP-6"1", and COMP-6"2" with a sign (as 12) | rows | HRCDRHCDIR21 |
| 27 | MDR-149 | refused: `BINLIT"NUMERIC"`, the default: MOVE B"101" to a number | 005 | GUID-9B910ADC |
| 28 | MDR-314 | refused: ACUSYNC, the length of a group with COMP-2 SYNC (message: 13) | 24 | GUID-363C40C7 |
| 29 | MDR-146, 147 | refused: CURRENT-DATE as DDMMYY, and MMDDYY by default | rows | HRCDRHCDIR2C |

27 to 29: no task yet.

20 to 24 and 26: T0968 (24 with 11). 25: T0967 (with 4).

Settled by the evidence search: SIGN given after `CHARSET"EBCDIC"` (MDR-331, ok). HRCDRHCDIR1T sets SIGN at the end; HRCDRHCDIR0X says that this cannot be overridden. docs/evidence/micro-focus.md#mf-charset-sign.

## Time

- 2026-12-29 04:32 → 05:15 runtime-engineer (first part, without a machine)
- 2026-12-29 05:15 → 06:16 runtime-engineer (evidence search, driver, all three ways)
- 2026-12-29 06:20 → 06:45 runtime-engineer (rows after review 1)
- 2026-12-29 06:58 → 07:06 runtime-engineer (rows after review 2, without a machine)

## Log

- Pages read, rows written, all tried with run. Next: one run of the driver on a machine, correct `compiled`/`java` in the cases and the table, design_cases, precheck, commit.

- 06:16 a36ddafa9 on 3f53c385f (batch292): directive_cases 1/1 (331 programs, run, compiled, Java; nothing skipped), design_cases 4/4, precheck ok (261 s).

- 06:42 3140a204a: the rows after review 1 (points 1 to 9). directive_cases 1/1 (354 programs, run, compiled, Java; nothing skipped), design_cases 4/4, manual_pages 3/3, docs_contents 3/3.

- 07:06 after review 2, points 1 to 8, not committed, not run on a machine: 281 to 284 with a DBCS level and an encoding (282 to 284 are now ok), 146, 147, 149, 314 defect, 169 with DISPLAY"CONSOLE", 250 with NOBOUNDOPT, 347, 349, 351 from NOTRUNC, sources of 289, 307, 339, a text to look for in every `stops`, the reason of each `no`. Driver: `encoding`, `told-java`, `environment` needs `=`, `stops` needs `told`.
- Tried with `run` of target/debug (older than the branch): 347 of 354 as the rows say; six others need the code of T0967, 341 passed on the machine before. Compiled and Java: not tried; the texts of `told` there come from reading.
- To commit apart from T0967: `git apply --cached /tmp/claude-1000/s/124976812947/scratchpad/t0896/t0896-review2.patch` on 3140a204a, tested in a checkout of its own (directive_cases, design_cases, manual_pages, docs_contents, precheck). The working tree has the same with the rows of T0967. The patch is in a temporary folder: a restart can clear it.
- 2026-12-29 12:48 PM: closed, in main with 54547f01b. Left: defect rows are T0993, T0997, T1000, T1001, T1002, T1006; the directives within a program are T0968.

## Result

After review 1: 3140a204a. 376 rows: 290 ok, 35 refused, 49 defect, 2 unsettled; new rows MDR-332 to 354. New defects 20 to 26 (section E). MDR-341 (INITPTR off with a dialect of the mainframe) and the order of cobopt, COBOPT and DIRECTIVES files are right.

First commit:

Commit a36ddafa9. 353 rows: 283 ok, 46 refused, 22 defect, 2 unsettled (NOPARAMCOUNTCHECK, distance of ALIGN). 331 of them are programs of directive_cases. 18 defects are in all three ways, 4 only in Java (D). In 52 programs without a defect Java refuses, in 3 also the compiled program (`no` in the table).

## Note

CASE is the default on UNIX (HRCDRHCDIR1R, `MF-run.toml`), yet `CALL "s"` finds S with platform unix (calls-128).

## Review 1 (RETURN)

T0896 review
Done: Micro Focus directive audit finished. 353 rows: 283 ok, 46 refused, 22 defect, 2 unsettled (NOPARAMCOUNTCHECK, ALIGN distance). 331 are programs, checked in run, compiled and Java, except the known defects.
- SIGN after CHARSET"EBCDIC" is settled, no point needed: a later SIGN has no effect (MDR-331, ok). HRCDRHCDIR1T sets SIGN "at the end", and HRCDRHCDIR0X says such a setting cannot be overridden. HRCDRHCDIR61 (5.0 to 11.0) says "immediately"; I read that as compatible, so please have the reviewer look at it. No vendor example has both directives; Google and DuckDuckGo gave no results.
- Defects 1 to 12 occur in all three ways (MDR-328 is refused in Java).
- New, Java only: 16 OLDNEXTSENTENCE has no effect (silent, MDR-080); 17 INIT-BY-TYPE leaves an index without its 1 (silent, MDR-113, 114); 18 NOIOCONV with WRITE FROM a number generates Java that does not compile (MDR-223); 19 Java's own wording for division by zero and subscripts, place and status the same.
Commits: a36ddafa9 in t0896-audit-mf-directives, on the tip of batch292 (3f53c385f)
Tests: directive_cases 1/1 (nothing skipped), design_cases 4/4, docs_contents 3/3, manual_pages 3/3. precheck of a36ddafa9 against 3f53c385f: ok (261 s); commit, text, check, clippy, rules, tests ok; 40 + 1 passed, 0 failed
Docs: design/mf-directives.md, design/cases/mf-directives.tsv, docs/evidence/micro-focus.md#mf-charset-sign (English only)
Affected: none, no product code changed
Time: 61 minutes this session (104 in all), progress 95%
Open: directive_cases took 290 to 345 s with 16 at once on a machine at load 200 to 320; not measured on a quiet one. T0967 is not started.
Needs: who takes 16 to 18? I suggest adding them to T0967 (wrong results; same rows and driver). T0967 should branch from a36ddafa9, since it needs these rows and the driver. It also needs a machine; i-08c0835d41f384824 ends at 06:52.
Details: /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T0896-audit-mf-directives.md (Defects A to D, Result)

## Review 2 (RETURN)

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
