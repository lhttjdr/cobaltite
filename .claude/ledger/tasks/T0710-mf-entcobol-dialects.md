---
id: T0710
title: Micro Focus - DIALECT ENTCOBOL and the other mainframe dialects run (VSC23, VSC24, COBOL370 to 372, OS390)
short: 大型机方言
state: review
worktree: ../koopa-rs-t0710-entcobol-dialects
branch: t0710-entcobol-dialects
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.2
actual_min: 100
progress: 95
started: 2026-12-29 00:41
updated: 2026-12-29 02:21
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

## Log

- 2026-12-26 17:59 pm: created from the split of T0692.

- 2026-12-29 00:45 runtime-engineer: case table written. Two effects of the dialects which were left out as 'does not arise' arise now: PRESERVECASE of ENTCOBOL up to 2.3, and DISPSIGN from 3.0 (signs of DISPLAY). No tool to message the PM here, so the table is told by this line.
- 2026-12-29 02:21 runtime-engineer: to review, b8516e89f (code in 8986e23f7). precheck against f00c13e53 ok. The final case table is design/cases/mf-mainframe-dialects.tsv (row 16 above is wrong: DISPSIGN came with 4.0, not 3.0). two_runs failed once because its tmp folder was deleted during the run; it passed when run again.

## Result

The seven dialects run from 2.1 on, in run and compiled programs. INDD and OUTDD are taken; DISPLAY and ACCEPT which would use their files are refused before anything runs (UDI030). DISPSIGN"COMPAT" and "SEP" from 4.0 on. New points UDI075 (STICKY-LINKAGE without a value), UDI076, UDI077 (DISPSIGN), refused at every level. Java refuses the dialects as they stand (EBCDIC, MAPNAME, PERFORM-TYPE, NOTRUNC, arithmetic of 31 digits) and translates with the directives which the guide names. Design: design/mf-mainframe-dialects.md.

Programs which ran on main and stop now: only DISPSIGN with a value which it does not have, or before 4.0.

## Notes for others

- The dialects set FDCLEAR with DEFAULTBYTE"00" (the record area is LOW-VALUES after WRITE), and HOSTFD where the page has it: a program which uses the record area after WRITE or CLOSE, or passes an item of it BY REFERENCE, is refused or sees LOW-VALUES.
- Not yet: the files of INDD and OUTDD (T0708, T0709); the dialects at levels 11 to 15; the Java limits above.
