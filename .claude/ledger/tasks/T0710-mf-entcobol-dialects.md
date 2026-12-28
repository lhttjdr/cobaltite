---
id: T0710
title: Micro Focus - DIALECT ENTCOBOL and the other mainframe dialects run (VSC23, VSC24, COBOL370 to 372, OS390)
short: 大型机方言
state: ready-to-merge
worktree: ../koopa-rs-t0710-entcobol-dialects
branch: t0710-entcobol-dialects
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.2
actual_min: 159
progress: 100
started: 2026-12-29 00:41
updated: 2026-12-29 03:54
depends: [T0704, T0705, T0706, T0707, T0853]
---

## Brief

Row g of the table in section 4 of tasks/T0692-mf-entcobol-four-directives.md (work, tests, page IDs; evidence in sections 1 to 3). INDD and OUTDD are refused at the statement until T0708 and T0709.

## Cases

Dialects: VSC23, VSC24, COBOL370, COBOL371, COBOL372, ENTCOBOL, OS390 ("the seven"). S = settings test, I = run, N = compiled, J = Java.

| # | Input | Expected | Page | Where |
| --- | --- | --- | --- | --- |
| 1 | each of the seven at 2.2 U2, 2.3, 2.3 U1, 2.3 U2, 3.0, 4.0, 5.0, 6.0, latest | taken; nothing of the list is refused | HRCDRHCDIRB3, B5, B9, BC | S |
| 2 | ENTCOBOL and OS390 at 2.1, 2.2, 2.2 U1 (first releases) | taken | HRCDRHCDIRB5, B9 | S |
| 3 | VSC23, VSC24, COBOL37x at 2.1 to 2.2 U1: STICKY-LINKAGE without a value | taken; a program with parameters (USING of the header or of ENTRY) is refused, as "1" and "2" differ only for a parameter which the caller leaves out; STICKY-LINKAGE"1", "2" or NO after it ends that | HRCDRHCDIR6S | S, I |
| 4 | the seven at level 12 (before 2.1) | refused as today, no list of the settings | rhcdirb3 to bc | S |
| 5 | COB370 to COB372 up to 2.3 U2; from 3.0 | taken; refused for the name | HRCDRHCDIRB3, 2P | I |
| 6 | OSVS, DOSVS, VSC21, VSC22, MVS, ISO2002, BS2000, SAA | refused as today by their first other directive | HRCDRHCDIRB1 to BB | S |
| 7 | the dialect as $SET, by --directives, in a directives file, in cobol.dir | the same | HRCDRHCDIR2P | S, CLI |
| 8 | INDD / OUTDD plain, "f", "f 80", "f 80 L", "f 80 R"; "f 0", "f x", "f 80 X", four parts | taken / refused for the value | HRCDRHCDIR3O, 4Z | S |
| 9 | NOOUTDD, NOINDD after DIALECT; before DIALECT; DIALECT"MF" after | ends it; is set again; ends it | HRCDRHCDIR3O, 4Z, B7 | S, I |
| 10 | OUTDD: DISPLAY without UPON, UPON SYSOUT, UPON a mnemonic of SYSOUT, in a nested program, not reached | refused before anything runs, all levels (UDI030), naming the directive and NOOUTDD | HRCDRHCDIR4Z | I, N, J, check |
| 11 | OUTDD: DISPLAY UPON CONSOLE and other names, DISPLAY on the screen, UPON ENVIRONMENT-NAME | as without | HRCDRHCDIR4Z | I |
| 12 | INDD: ACCEPT without FROM, FROM SYSIN, FROM a mnemonic of it | refused as 10, NOINDD | HRCDRHCDIR3O | I, N, J |
| 13 | INDD: ACCEPT FROM CONSOLE, DATE, TIME, on the screen | as without | HRCDRHCDIR3O | I |
| 14 | EXHIBIT; READY TRACE with TRACE | refused as today, with or without OUTDD | HRCDRHCDIR4Z | I |
| 15 | PRESERVECASE of ENTCOBOL at 2.1 to 2.3: XML GENERATE names; NOPRESERVECASE before or after DIALECT; DIALECT"MF" after | case kept; the given one holds; default again | HRCDRHCDIRC9 | S, I |
| 16 | DISPSIGN from 3.0: none, "COMPAT", "SEP", before and after DIALECT; DIALECT"MF" after; without a dialect | COMPAT / SEP in the IBM dialects only; else as today | GUID-D16C5A95 | S, I |
| 17 | DISPSIGN"COMPAT": DISPLAY of signed USAGE DISPLAY, COMP, COMP-3, COMP-5, SIGN LEADING, SEPARATE, + and -; unsigned; COMP-1 | sign unformatted, as the option of IBM; the rest as today | GUID-D16C5A95, HRLHLHPDF80D | I, N, J |
| 18 | the same with ASCII signs (CHARSET"ASCII") in USAGE DISPLAY | refused: the byte stored and the letter of IBM differ; SIGN"EBCDIC" runs | GUID-D16C5A95 | I, J |
| 19 | DISPSIGN"SEP": the same items; SIGN TRAILING SEPARATE | sign in front; TRAILING SEPARATE refused (page: always in front; IBM: as it is) | GUID-D16C5A95 | I, N; J refuses SEP |
| 20 | DIALECT below 3.0: DISPLAY of signed numbers | as Micro Focus without a dialect: no DISPSIGN there | HRLHLHPDF80D | I |
| 21 | Java: CHARSET"EBCDIC" of the dialects | refused as today; DIALECT"ENTCOBOL" CHARSET"ASCII" NOOUTDD runs | HRCDRHCDIR1Q | J |
| 22 | files, CALL, arithmetic in a program of ENTCOBOL without a plain DISPLAY | runs, compiled the same | HRCDRHCDIRB5 | I, N |
| 23 | programs which run on main and would change | none: the dialects, INDD and OUTDD were refused; DISPSIGN without a dialect is as before | | S |

What of the list is not carried out: FCDCAT (left out, docs), INDD and OUTDD (at the statement, T0708, T0709), HOSTFD and COBFSTATCONV as T0706 and T0707.

## Time

- 2026-12-29 00:41 → 2026-12-29 02:21 runtime-engineer (100 min)
- 2026-12-29 02:36 → 02:49 runtime-engineer, return of review 1 (13 min)
- 2026-12-29 03:08 → 03:54 runtime-engineer, the same: tests, merge of batch 291 (46 min)

## Log

- 2026-12-26 17:59 pm: created from the split of T0692.

- 2026-12-29 00:45 runtime-engineer: case table written. Two effects of the dialects which were left out as 'does not arise' arise now: PRESERVECASE of ENTCOBOL up to 2.3, and DISPSIGN from 3.0 (signs of DISPLAY). No tool to message the PM here, so the table is told by this line.
- 2026-12-29 02:21 runtime-engineer: to review, b8516e89f (code in 8986e23f7). precheck against f00c13e53 ok. The final case table is design/cases/mf-mainframe-dialects.tsv (row 16 above is wrong: DISPSIGN came with 4.0, not 3.0). two_runs failed once because its tmp folder was deleted during the run; it passed when run again.
- 2026-12-29 02:49 runtime-engineer: return, points 1 to 8 written, NOT committed (worktree). Tested on the pool before it went down: interp micro_focus_dialects, java micro_focus 131/131 and unspecified, rules without the options dump. Still to do on a machine: `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test -p cobaltite-rules --lib options_do` (new setting shown_before_dialect; fetch tests/options_dump/hashes.tsv), guide_directives (one case corrected since), compile, precheck; then commit, merge main, merge into t0708-indd-outdd.
- Point 2: `run.program-names = "lower-case"` of a rule file was set back by any directive in the same way; corrected with it. No other rule is set outside the effect of its own directive.
- Point 1 in Java: SIGN"EBCDIC" is refused there, so with these dialects Java shows no signed number unless its sign is SEPARATE. In the guide with the remedy (an edited item).
- Point 8: plain `NOMF` and no directive at all give the same `not understood: SCREEN TIMEOUT CRT` on main: not of this task.

- 2026-12-29 03:54 runtime-engineer: review again, tip 5163a7bdb: ef501e79c (points 1 to 8 of review 1), 358c7ab64 (merge of 0f9732ca3), 5163a7bdb (two line numbers of the inventory). precheck of 358c7ab64 with all tests: everything ok but these two line numbers; of 5163a7bdb with --no-tests against 0f9732ca3: ok. rustc crashed once with SIGSEGV on the test micro_focus of cobaltite-java (machine at load 77), and built it the next time.

## Result

The seven dialects run from 2.1 on, in run and compiled programs. INDD and OUTDD are taken; DISPLAY and ACCEPT which would use their files are refused before anything runs (UDI030). DISPSIGN"COMPAT" and "SEP" from 4.0 on. New points UDI075 (STICKY-LINKAGE without a value), UDI076, UDI077 (DISPSIGN), refused at every level. Java refuses the dialects as they stand (EBCDIC, MAPNAME, PERFORM-TYPE, NOTRUNC, arithmetic of 31 digits) and translates with the directives which the guide names. Design: design/mf-mainframe-dialects.md.

Programs which ran on main and stop now: only DISPSIGN with a value which it does not have, or before 4.0.

## Notes for others

- The dialects set FDCLEAR with DEFAULTBYTE"00" (the record area is LOW-VALUES after WRITE), and HOSTFD where the page has it: a program which uses the record area after WRITE or CLOSE, or passes an item of it BY REFERENCE, is refused or sees LOW-VALUES.
- Not yet: the files of INDD and OUTDD (T0708, T0709); the dialects at levels 11 to 15; the Java limits above.

## Review 1 (RETURN)

T0710 RETURN (first review, tip b8516e89f). Two defects give a wrong result. The rest is small. Do not hold 291 for it.

**Before the merge** (1 and 2 confirmed by running)
1. **`DISPSIGN"COMPAT"` with ASCII signs is refused only for zoned items; COMP, COMP-3 and COMP-5 are shown without a word.**
   - Place: `crates/cobaltite-ir/src/statements.rs`, the UDI076 check (`included && …`, about line 1246).
   - Program: `$SET DIALECT"ENTCOBOL" NOOUTDD CHARSET"ASCII"`, `B PIC S9(4) COMP VALUE -1234`, K COMP-3 -45, N COMP-5 -7. `DISPLAY B " " K " " N` shows `0123M 04N 000P`.
   - `MOVE B TO Z` (`PIC S9(4)`) and `DISPLAY Z(1:4)` shows `123t`. These items are converted to USAGE DISPLAY first (HRLHLHPDF80D), so byte or letter is the same open question as in UDI076.
   - Refuse them too at every level, or name the page that settles the letter.
   - The Java test expects the letters with `CHARSET"ASCII"` (`crates/cobaltite-java/tests/micro_focus.rs`, `123M … 04N 01N`), so it changes too. The guide (`docs/using/directives.md:403`) already says a signed number is refused there, which is untrue for these items.
2. **Any directive discards `run.display-numbers` of a user's rule file.**
   - Place: `show_signs`, `crates/cobaltite-rules/src/options/settings.rs:1016`. It runs after every directive and sets the value back to `micro-focus`.
   - Program: a rule file with `extends = ["MF"]` and `display-numbers = "micro-focus-sep"`, and `DISPLAY A` (`PIC S9(3)`, -12). Without `$SET` it shows `-012`; with `$SET TRUNC` it shows `012-`.
   - `docs/execution/semantic-rules.md` offers both new values. Set the rule only when DIALECT or DISPSIGN changes it, with a test.
3. **Java's refusal of NOTRUNC has no test.** MFD24 lists it, but `mainframe_dialects_hrcdrhcdirb3_b5_b9_bc_guid_d16c5a95` asserts only CHARSET, MAPNAME, PERFORM-TYPE and the arithmetic. I found no other Java test for it. It does refuse: `B by the rule run.binary = "bytes"`.
4. **The case table lacks EXHIBIT and READY TRACE with OUTDD** (row 14 of the task file; HRCDRHCDIR4Z names both). Run: EXHIBIT is refused before anything runs; READY TRACE with NOTRACE does nothing. Add the rows and a test.
5. **Docs:**
   - `docs/evidence/micro-focus.md:998` still says of ENTCOBOL, VSC23 and VSC24 "those dialects are refused in any case". That is now false, and the reading of `NONSYMBOL` as `NSYMBOL"NATIONAL"` now takes effect.
   - The guide does not name the programs that stop now: DISPSIGN before 4.0, without a value, or with another one. Add it in en, zh and ja, with the remedy.

**May follow**
6. `INDD"F 80 L"` is accepted at 2.1 to 2.2 Update 1 (run at 2.1). HRCDRHCDIR3O there has only the name, and the dialect lists have INDD without a value. The comment on `file_of_statement` in `options/mf.rs` is wrong for these releases. No effect on results today.
7. Java's messages do not name the remedy: `run.arithmetic = "limited-31"` and `run.binary = "bytes"` name no directive. The guide has it only in prose. All of it in one `$SET` line passes column 72, and the cut line gives "not supported: the option ARITHMETIC". An example on two `$SET` lines works (run) and should be in the guide test.
8. With ENTCOBOL, `DISPLAY SCREEN TIMEOUT CRT` of data items with these names is "not understood", although `check --strict` says they are not reserved there. It is refused, not wrong. I did not check whether plain `NOMF` does the same on main.

**Checked and right**
- Lists: B3 and B5 of 11.0 and B3 of 2.1 read against `MF.toml`. For 2.2 Update 1 to 3.0 only INDD, STICKY-LINKAGE and TRUNCCALLNAME of B3, B5, B9 and BC.
- Order: `NOOUTDD` in cobol.dir before `$SET DIALECT` is set again; after it, it holds.
- A called program in its own file, with the DISPLAY behind an IF, is refused before the caller shows anything.
- ENTCOBOL: SORT of a file and of a table, and SEARCH ALL, in EBCDIC order; file name by MAPNAME (`AS-GFILE` to `GFILE`); overlapping PERFORM ranges; 31 digits.
- UDI030, UDI075, UDI076 and UDI077 are tested where they happen, at all levels.

Tests I ran on i-07ff7ea71a070f35c, 0 failures: cobaltite-rules whole (`manual_pages` included); interp `micro_focus_dialects` and `micro_focus_defaults` 42/42; java `micro_focus` 131/131; cli `guide_directives` 9/9.
Not checked: the wording of zh and ja (only that they changed with en); the compile tests; the pages of 4.0 to 10.0 item by item.
Nothing changed in the worktree.
Needs: back to runtime-engineer for 1 to 5.

## Review 2 (PASS)

T0710 second review (tip 5163a7bdb): **PASS**. No defect with a wrong result found. By reading only: I ran no tests, and the counts are the author's precheck of 358c7ab64.
1. **Points 1-3 met.** UDI076 now covers signed COMP, COMP-3 and COMP-5 at all levels (`cobaltite-ir/src/statements.rs:1264-1278`), with tests in interp and Java. SEPARATE, unsigned, SIGN"EBCDIC" and DISPSIGN"SEP" still run; COMP-1 is not touched, NATIONAL is refused earlier for MF. `show_signs` changes the rule only when DIALECT or DISPSIGN does. NOTRUNC in Java is tested for ENTCOBOL and OS390.
2. **Points 4-7 met:** rows MFD28 to MFD31 with tests; evidence line and guide corrected, the two-line `$SET` is in the guide test; INDD with a size is refused from level 14 to 2.2 Update 1. Point 8: the author reports the same on main; not checked, not of this task.
3. **Newly refused:** only programs with the dialects or INDD, which main refuses anyway, and DISPSIGN before 4.0 or with a wrong value (now in the guide). en, zh and ja say the same in the changed paragraphs.
4. **Merge clean:** no markers; the only lines of main that are gone are four which the branch replaces on purpose. The removed test `what_keeps_mainframe_dialects_refused_by_product_…` is unchanged on main and obsolete.

**May follow**
- a. Ways without a test of their own: UDI076 and UDI077 compiled (`compile.rs:1095` has only UDI030 and UDI075), UDI077 in Java (missed before), MFD28 to MFD30 compiled and in Java. They share lowering and settings, so I expect no difference. MFD30 is tested on a `Rules` value, not on a real rule file.
- b. `settings.rs:1043`: after `DIALECT"ENTCOBOL" DIALECT"MF"` the user's value returns, but as "assumed" and by `DIALECT"MF"`, not by his file. Wrong origin, right output.
- c. `settings.rs:1620`: FOLD-CALL-NAME"LOWER" then "UPPER" gives any-case, not the file's `lower-case`. The test asserts this, but its comment (`options.rs`, `rules_of_a_file_hold_…`) and MFD30 say that the file's value holds again. Correct the words or the rule.
- d. `cobaltite-java/src/texts.rs:834`: the COMPAT branch for signed non-zoned numbers looks unreachable now (UDI076, and Java refuses SIGN"EBCDIC"). Remove it, or keep it with a comment for the day Java has EBCDIC signs.
- e. The refusal of INDD with a size (MFD31) is in `design/` only, not in `option-effects.md` (en, zh, ja).

## After review 2

- 2026-12-29 04:00 runtime-engineer: **1fe893d96** in t0710-entcobol-dialects merges 247fa695b into 5163a7bdb, with mf-mainframe-dialects.tsv in the new form (MFD-01 to MFD-31). `design_cases`, `every_form`, `manual_pages` on i-08c0835d41f384824: 12/12; nothing else was run on that tree. The hand-back tool refused a second report, so the id stands here. T0708 goes on.
