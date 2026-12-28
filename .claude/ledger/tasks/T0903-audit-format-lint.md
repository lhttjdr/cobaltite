---
id: T0903
title: Audit of finished work - Formatter keeps the meaning; lint and check without false hits
short: 补查：格式化和 lint
state: review
priority: high
owner: grammar-engineer
worktree: ../koopa-rs-t0903-audit-format-lint
branch: t0903-audit-format-lint
depends: []
claims: [design/cases/format-lint.tsv]
size: M
estimate_h: 2
actual_min: 58
progress: 100
updated: 2026-12-29
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: the formatter on the whole corpus: the program after it gives the same tree and the same result; lint and check on programs which are right: every hit looked at. The AI loop rests on these.

## Time

- 2026-12-29 04:43 → 05:41 runtime-engineer (58 min)

## Cases

`design/cases/format-lint.tsv` (83 rows: 40 ok, 18 no-test, 25 defect), page `design/format-lint.md`.

## Defects

Not corrected. Seen with the binary of batch 292, the formatter too. "Silent" = written with exit 0.

High
1. **FML-023, silent change of meaning.** `format --case upper|lower` changes member names after `::` which are reserved words: `S::Close()` -> `S::CLOSE()`, `S::Length` -> `S::length`, `type System.IO.File::Delete("x")` -> `::delete`, `S::Replace` -> `::replace`. `IndexOf` stays. Expected: names stay (docs/using/formatter.md); Java finds methods by case (6xX_eDqbHyb7NUoFcytpIg, VC 11.0 en). Not seen by the comparison, because it folds case (`shape` in `apps/cobaltite-cli/src/format.rs`). Likely also: every name in a place where a reserved word is allowed as a name; the comparison should fold only what was changed on purpose.
2. **FML-020, FML-021, silent change inside EXEC.** The block begins on a line after another sentence, and the sentence has a comment line inside: `DISPLAY "A". EXEC HTML <P  CLASS="a   b">  x   y </P>` loses the double spaces outside the quotes, so the page sent changes; `SELECT  'x   y'  ||  "Q  r"` and `FROM ( A )  LENGTH( 5 )` are respaced; with `--width 40` a line of the block is broken. Expected: "Nothing inside the block changes". Place: `reflow`, which has no guard for EXEC tokens. Likely also: EXEC CICS, EXEC ADO.
3. **FML-029, silent change of meaning.** The escape character x"00" of NULL-ESCAPE, the default of MF, is dropped from the file: `DISPLAY "A<00><1A>B"` ran and showed 41 1A 42; formatted it is `"A<1A>B"` and `run` refuses it (with EOF-1A the source would end there). `"A<00>B"` and `"A<00><tab>B"` are refused by `run` before, and after formatting they run and show "AB" and "A     B". Expected: both characters stay (GUID-4B78F3D5, GUID-F58A04C3, VC 11.0 ja). The reader removes the null (`crates/cobaltite-cobol/src/sources/source_characters.rs`), so neither the layout nor the comparison sees it. With EOF-1A given, compile/eof-1a-mf.cbl is refused as a "defect of the formatter". Seen too: with NODBSPACE a double-byte space in a literal is written to the file as two spaces; the output stays the same as long as the directive is given.
4. **FML-030, silent loss of text.** With EOF-1A, x"1A" and all behind it on its line and after it are deleted from the file; the program stays the same, the user's text is gone. Expected: kept or refused.
5. **FML-073, FML-074: SQL005 reports the commonest right programs.** `EXEC SQL ... END-EXEC. PERFORM CHECK-SQL.` and `PERFORM UNTIL SQLCODE NOT = 0` around the FETCH: "SQLCODE or SQLSTATE is not tested". Expected: no hit, control reaches the test (Pro*COBOL Programmer's Guide 10.2, 8-15). FIL001 already follows PERFORM.
6. **FML-048: DAT003 "never given a value"** for the item of `START "THREAD-2" ... STATUS IS IDEN-4` (Oracle's orathrd2.cbl:69). Expected: the START sets it (fku0q6E4gsbdnxs7LoAIHg, VC 11.0 en). Likely also: the data flow JSON, which rests on the same uses.

Medium
7. FML-076: SQL005 on `EXEC SQL VAR x IS ...` (Oracle's sample2, 3, 4, 14) and `AT db DECLARE c CURSOR`: declarations, not "executable" (10.2, 8-15).
8. FML-075: SQL005 forgets a WHENEVER of an earlier program of the source; its scope is the source file (10.2, 8-15).
9. FML-043, FML-044: FLW006 takes `WHEN "a b"` / `WHEN "ab"`, and `WHEN N-1` / `WHEN N - 1`, as repeated: all spaces are removed, in literals too.
10. FML-056: CAL002 "has only 0 parameters, but gets 2 arguments" for a CALL with DFHEIBLK DFHCOMMAREA of a CICS program without USING; the translator adds them (SC34-7401-00, pp. 34, 89). Seen in cics-return-ibm, cics-called-ibm, cics-link-* of tests/compile.
11. FML-053: DAT008 "needs 1 subscript" for NAME OF and NAME ... OMITTED of JSON GENERATE / PARSE, where none is allowed (Enterprise COBOL 6.4 LR pp. 376, 388; markup-json-ibm.cbl:48, 92, 94). Likely also: XML GENERATE, TYPE and SUPPRESS phrases.
12. FML-046: DAT001 "never used" for ORASTXTF, ORACCHF, ORADBGF, ORAHCHF (10.2, 8-18, 8-19; sample6 to sample8).
13. FML-068: FIL001 does not count a test of a part of a group status (`IF GS1 NOT = "0"`).
14. FML-037: FLW001 "never executed" for a section used only as a function (compile/sections-mf.cbl:34; GUID-5F718DAC, VC 9.0 ja).
15. FML-025, FML-026: valid free sources refused as "defect of the formatter": a line which begins with `*`, `/` or `D ` lands in column 1. Nothing is written.
16. FML-027: `DISPLAY 1 ,2` and `FUNCTION MAX(1 ,2)` refused the same way: the space before the comma goes. The point has a guard, the comma none.
17. FML-080: CIC002 misses XCTL and RETURN (also POP HANDLE, p. 418), which have conditions (SC34-7402-00, pp. 882, 547).

Low
18. FML-049, FML-054: DAT003 and DAT008 on the registers MAX-VALUE OF, COUNT OF ... of RM/COBOL (registers-rm.cbl; LRM pp. 14-21).
19. FML-036: FLW001 is silent about a GO TO, STOP RUN, GOBACK or EXIT which no path reaches; the docs name only paragraphs with EXIT.
20. FML-082: MET001 for `allow` of a rule which is off: the docs' own example with FLW003 gives a warning and exit 1.

To decide, not graded: FML-040 (FLW004 inside its own THRU range) and FML-067 (FIL001 with a copied status) are pinned by tests; no page settles them. `--case lower` leaves INTRINSIC of REPOSITORY in capitals.

## Log

- Before and after `format`, run of each program in five styles, binary of batch 292: 416 programs of tests/compile (2080 results: 2065 same, `described` differs between two runs of itself, `sql-ibm` only in the name of the folder, `eof-1a-mf` is FML-029); 679 programs in the texts of Rust tests; the first 522 of 1321 programs of the GnuCOBOL test suite (900 s limit; differences only in the words and spaces of a source quoted in a message); 16 samples of Oracle formatted. In the differences only the place of the first one was looked at. NIST was not run before and after; `cobol85` of format.rs holds that it formats.
- lint and check on the 411 programs and the samples of Oracle: each hit of the rules looked at; the defects above are what was wrong.
- The probes and scripts are not in the repository; each defect has its text above.

## Result

Table of 83 rows and page of the area. 25 rows are defects (20 points above). First: three ways in which `format` silently changes what a program means (member names with --case, EXEC blocks, the escape character x"00") and one in which it loses text (behind x"1A" with EOF-1A). SQL005 reports the commonest right programs.
Commit 543f23736 in t0903-audit-format-lint. No code changed.
