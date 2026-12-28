---
id: T0896
title: Audit of finished work - Micro Focus directives
short: 补查：MF 指令
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0896-audit-mf-directives
branch: t0896-audit-mf-directives
depends: []
claims: [design/cases/mf-directives.tsv]
size: M
estimate_h: 2
actual_min: 129
progress: 90
updated: 2026-12-29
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

20 to 24 and 26: T0968 (24 with 11). 25: T0967 (with 4).

Settled by the evidence search: SIGN given after `CHARSET"EBCDIC"` (MDR-331, ok). HRCDRHCDIR1T sets SIGN at the end; HRCDRHCDIR0X says that this cannot be overridden. docs/evidence/micro-focus.md#mf-charset-sign.

## Time

- 2026-12-29 04:32 → 05:15 runtime-engineer (first part, without a machine)
- 2026-12-29 05:15 → 06:16 runtime-engineer (evidence search, driver, all three ways)
- 2026-12-29 06:20 → 06:45 runtime-engineer (rows after review 1)

## Log

- Pages read, rows written, all tried with run. Next: one run of the driver on a machine, correct `compiled`/`java` in the cases and the table, design_cases, precheck, commit.

- 06:16 a36ddafa9 on 3f53c385f (batch292): directive_cases 1/1 (331 programs, run, compiled, Java; nothing skipped), design_cases 4/4, precheck ok (261 s).

- 06:42 3140a204a: the rows after review 1 (points 1 to 9). directive_cases 1/1 (354 programs, run, compiled, Java; nothing skipped), design_cases 4/4, manual_pages 3/3, docs_contents 3/3.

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
