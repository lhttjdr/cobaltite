---
id: T0854
title: Micro Focus - COPYDIR (new in 11.0)
short: COPYDIR
state: running
worktree: ../koopa-rs-t0854-copydir-level78
branch: t0854-copydir-level78
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
depends: [T0690, T0850, T0853]
---

## Brief

COPYDIR is a valid directive from 11.0 on and is not supported. Find its page, carry it out in the search for copybooks, or refuse it where a page leaves it open.

## Cases

Pages: nge = nge1742953117033 (COPYDIR, 11.0 and 12.0), mtq = mtq1742953117195 (COPYPATH, 11.0), cso = HHBUCHCOMP0D / ppe1742952220123 of 13.0 (Copybook search order, does not name COPYDIR). S = folder of the source, P = copybook paths (-I), D = COPYDIR, L = COPYPATH or COBCPY.

| # | Input | Expected | Page |
| --- | --- | --- | --- |
| 1 | `COPYDIR"d1"`, book only in d1 | d1 | nge |
| 2 | book in D and in COPYPATH; in D and in COBCPY (COPYPATH is `$COBCPY` by default) | D | nge, mtq |
| 3 | `COPYDIR"d1" COPYDIR"d2"`: in both, in d2 alone | d1; d2 | nge "accumulative" |
| 4 | a book in L alone, with D given | L still searched | nge "in addition" |
| 5 | book in D and in S; in D and in P | refused, both named: no page places D against S and P; same file by both readings: taken | cso, nge: searched |
| 6 | NOCOPYDIR alone; after a list; then COPYDIR again | list empty; only the new one | nge "NOCOPYDIR, which means the COPYDIR list is empty" |
| 7 | relative and absolute; with a space in quotes; `()` in place of quotes | relative as COPYPATH, of the current folder | nge, HRCDRHCDIR0X |
| 8 | no value, `""`, `()`, blank | refused | nge, syntax |
| 9 | a list (`a;b`, `a:b`) | refused: one directory each, with the remedy; a drive `C:\x` stays whole | nge "a single directory" |
| 10 | `$X` in it | refused: no page tells | nge silent; mtq forbids it for COPYPATH |
| 11 | `$SET COPYDIR` before COPY; between two COPY; after | for the COPY after it | nge "$SET: Any" |
| 12 | command line, `cobol.dir`, project | same | - |
| 13 | `COPY X OF LIB`, X under D and under D/LIB | D as it is, like L; where D/LIB has another file, refused | cso, table 6-1 of cycomp; searched |
| 14 | `COPY "sub/x.cpy"` | D not searched | cso |
| 15 | COPYSEARCH"RM", "RM-EXPANDED" | RM: current folder; a book only in D refused; RM-EXPANDED: as L, place refused where files differ | GUID-FBE3DF53 |
| 16 | `EXEC SQL INCLUDE` of OpenESQL; of Pro*COBOL | as COPY; D not searched | HRDBRHESQL0J |
| 17 | a folder that is not there | passed over, as for COPYPATH | - |
| 18 | extensions (COPYEXT), letter case | as in the other folders | HRCDRHCDIR27 |
| 19 | 10.0, 2.1: both forms | reported; not searched | nge absent there |
| 20 | index cache: a file added in D changes the key, also `X.cbl` and also with `$SET COPYDIR` | new key | - |
| 21 | graph record of the folders searched | D among them | - |
| 22 | GnuCOBOL, IBM | not a directive there | - |
| 23 | run, compiled, Java | does not apply past the preprocessing, which all three share; one run test | - |
| 24 | options dump | new rows, old ones unchanged | - |

## Time

- 2026-12-29 00:41 → (open) runtime-engineer

## Log

- 2026-12-27 pm: created from the open points of T0850.

## Result
