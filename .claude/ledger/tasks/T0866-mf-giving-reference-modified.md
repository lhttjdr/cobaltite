---
id: T0866
title: Micro Focus - GIVING of a reference-modified item (GOBACK, EXIT PROGRAM, STOP RUN) is refused; GIVING ZERO has a wrong message
short: GIVING 部分引用
state: running
worktree: ../koopa-rs-t0858-exit-giving-qualified
branch: t0858-exit-giving-qualified
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.7
actual_min: 0
progress: 20
started: 2026-12-29 00:25
depends: [T0858]
claims: [lowering of GIVING of GOBACK, EXIT PROGRAM and STOP RUN in cobaltite-ir, its Java and native parts and tests]
---

## Brief

Found by T0858 (tasks/T0858-*.md, Notes for others). `GIVING E(1:4)` parses but run and Java say "not supported: E(1:4) after GIVING"; the page (HRLHLHPDF907, HRLHLHPDF911IMG) allows an identifier. Also: `EXIT PROGRAM GIVING ZERO` says "ZERO is not defined"; `GIVING ADDRESS X` without OF is accepted though the 11.0 picture underlines OF.

Case table first (skill task-work). Its rows include: GOBACK, EXIT PROGRAM, STOP RUN; item, qualified, subscripted, reference modified (constant and computed), figurative constants and literals; items larger than the system area (UCA022) and in the area of a file that is not open (HOSTFD, end_files); run, compiled, Java.

## Cases

Statements: G = GOBACK (HRLHLHPDF908, HRLHLHPDF912IMG), X = EXIT PROGRAM (HRLHLHPDF907, HRLHLHPDF911IMG), S = STOP RUN (HRLHLHPDFC06, HRLHLHPDFC20IMG). Area = 4 bytes, or 8 with addresses of 8 bytes. Each executed row in run, compiled and Java. Today S with any GIVING is refused everywhere ("not supported: STOP RUN GIVING 7"), also with an integer.

| # | Case | Expected | Source |
| --- | --- | --- | --- |
| 1 | G X S, integer 7, -7 | the caller, or the system for S and for G in the first program, gets it; RETURN-CODE unchanged | F907, F908, FC06 |
| 2 | G X S, integer beyond the area | refused before the run | FC06 "must not be larger" |
| 3 | G X S, item; qualified; subscripted by a literal and by an item | its bytes, as a MOVE | F907, FC06 |
| 4 | G X S, LENGTH OF item | the number (runs with G today) | HRLHLHCLANU020 |
| 5 | G X S, E(1:4), T(I)(1:4), E(I:4), E(13:) up to the end: length known | its bytes, type PIC X: CALL GIVING into X(4) gets it, into S9(9) COMP-5 ends the program with the message for another type and usage | F907, HRLHLHPDF804 |
| 6 | length known and not that of the area: E(1:3), E(1:5) | refused before the run, "has to have the 4 bytes" | F907 "same number of character positions" |
| 7 | length computed: E(1:N), E(I:) | N = 4 runs; else the program ends at the statement with the message of 6 | the same |
| 8 | start or length outside the item, with SSRANGE | as every reference modification | as MOVE |
| 9 | X in the program which runs first, with 7 or 8 wrong, or a wrong subscript | goes on, nothing evaluated, no message | F907 rule: "continue with the next executable statement" |
| 10 | national item N(1:2) | 4 bytes, national; as 5 | F907 |
| 11 | reference modification of COMP-5, COMP-3, pointer, floating point | refused, "has no characters to take a part of" (today's) | exists |
| 12 | whole item larger or smaller than the area | refused (today's message). UCA022 is only about the item after GIVING of CALL: does not apply | F907, FC06 |
| 13 | ADDRESS OF item, G X S | the address; G and X as today. S: FC06 has no rule for it; F908: G ADDRESS OF in the first program is S "except that an arbitrary returned value is set", so S does as G does there today | F907, F908 |
| 14 | ADDRESS item without OF | strict: X and S report it at every level, G below level 20. Not strict: runs as with OF | pictures F911IMG, FC20IMG, F912IMG |
| 15 | USAGE POINTER item | its bytes, type pointer; "not supported: P" today | F907; FC06 names USAGE POINTER |
| 16 | ZERO, SPACE, "ABCD", 1.5, ALL "A", G X S | strict reports it; run refuses it: neither an identifier nor an integer. No "ZERO is not defined", no "Incomplete parse". cobc 3.2 takes literals after all three (measured 2026-12-29), so GC does not report them | HRLHLHCLANU014F004: figurative constants stand for a literal; HRLHLHNOTN: integer is a numeric literal |
| 17 | NULL, FUNCTION ... | refused, as today: no page tells the size and usage of what is moved | not searched further; unchanged |
| 18 | S integer SIZE n | refused as today; the picture has it, FC06 has no rule for it | FC20IMG |
| 19 | S GIVING in a called program | the run ends, the system gets the value of S, not RETURN-CODE of either program; files are closed | FC06 |
| 20 | S GIVING in a program with RETURNING in its header | runs: the system gets it, not the caller. G and X: refused as today | FC06 |
| 21 | G X S in a method | refused as today | - |
| 22 | HOSTFD, item or part of it in the record of a file not open, or not filled | UFI039, UFI040, also for S and for a part; also the item in N or I of 5 and 7 | HRCDRHCDIR8S |
| 23 | item without a value (undefined storage), G X S | reported as for G today, also the length and start items | as today |
| 24 | plain STOP RUN, STOP RUN 5 with DIALECT"RM", EXIT PROGRAM, GOBACK | unchanged | HRLHLHDRMF01U922 |
| 25 | other dialects: GIVING of G and S | unchanged refusal in run | does not apply |
| 26 | check, lint, graph: names after GIVING are read; what follows S is not reached | unchanged; a test for S | uses.rs, flow.rs |

### Called or not called, and the reviewer's points (these rows win over the ones above)

| # | Case | Expected | Source |
| --- | --- | --- | --- |
| C1 | X not called, EXITPROGRAM"ANSI" (default) | goes on, reads nothing (commit of T0858) | F907 |
| C2 | X not called, EXITPROGRAM"GOBACK" | as G not called: the run ends with the value; a wrong subscript or length ends it with its message. Java ignored the directive, also for EXIT PROGRAM alone ("A B" instead of "A") | GUID-4C982429, F908 |
| C3 | X called; G called | the operand is read, the caller gets it | F907, F908 |
| C4 | G not called | is S with the same phrase: always read. No question of reading, only of the usage as the status (T0868) | F908 |
| C5 | S, called or not | always ends the run: always read. No difference, but the program whose item it is need not be the first | FC06 |
| C6 | G not called (and X with C2), E(1:4) or a pointer: refused on main | still refused, when that place is reached: the usage of the status is T0868. Called: runs | FC06 |
| C7 | S with E(1:4), ADDRESS OF, pointer, X, DISPLAY, COMP, COMP-3 | refused before the run, as today (T0868). COMP-5 of the size, an integer, level 78, 0, LENGTH OF and RETURN-CODE run | FC06 |
| C8 | ZERO, ZEROS, ZEROES, G X S | 0 | HRLHLHCLANU014F004, HRLHLHNOTN |
| C9 | S and G not called, GIVING FB of an open, filled file, with HOSTFD | taken before the implicit CLOSE | FC06, HRCDRHCDIR8S |
| C10 | level 78, 0, RETURN-CODE for G X S | their value | F907, FC06 |
| C11 | RETURNING for G X S | as GIVING | "GIVING and RETURNING are equivalent" |

### Reviewer's look at the table, 2026-12-29 00:38 (probed with the debug binary)

Here:
- Row 16: ZERO, ZEROS, ZEROES: HRLHLHCLANU014F004 allows ZERO where a literal is restricted to a numeric one, HRLHLHNOTN calls integer a numeric literal: favour 0; not a certain error. SPACE, "ABCD", ALL "A" may stay refused.
- Row 9: EXITPROGRAM"GOBACK" (GUID-4C982429, F908): X in the first program ends the run with the value, and a wrong subscript or length is reported.
- Look-alike of row 22: S and first-program G with GIVING FB or FB(1:4) in the record of an open, filled file: value taken before the implicit CLOSE (FC06), with HOSTFD; run, native, Java.
- Operands that run with G today and must for S and X: level 78 (7 -> 7), literal 0, RETURN-CODE itself (COMP).
- RETURNING for G, X and S: a row each.

In T0868, not here: rows 3/5/13 (usage of the item as the status of the run) and 6/12 (RTNCODE-SIZE).

## Time

- 2026-12-29 00:25 → (open) grammar-engineer

## Log

- 2026-12-29 00:29 grammar-engineer: case table stands (26 rows, measured on the current binary and with cobc 3.2). Larger than S: STOP RUN GIVING is not executed at all today, not only with reference modification. New estimate: 1.5 h left. Progress by the steps table, lowering, Java, native, tests.
- 2026-12-29 00:44 grammar-engineer: the return of T0858 goes first, as a commit of its own. Reviewer's points and the dimension called / not called taken in (C1 to C11).
- 2026-12-29 01:00 grammar-engineer: code, tests, docs (en, zh, ja) and design/cases/giving.tsv (30 rows) written; full run on the pool started (check, crates, Java, compiled, golden full). Found on the way: national items are refused for Micro Focus everywhere, so row 10 is a refusal; a redundant int cast in Java, corrected.

## Result

## Notes for others
