---
id: T0866
title: Micro Focus - GIVING of a reference-modified item (GOBACK, EXIT PROGRAM, STOP RUN) is refused; GIVING ZERO has a wrong message
short: GIVING 部分引用
state: ready-to-merge
worktree: ../koopa-rs-t0858-exit-giving-qualified
branch: t0858-exit-giving-qualified
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.7
actual_min: 99
progress: 95
started: 2026-12-29 00:25
finished: 2026-12-29 02:42
updated: 2026-12-29 02:43
commits: [34afca91e, 869912824]
evidence: [HRLHLHPDF907, HRLHLHPDF908, HRLHLHPDFC06, HRLHLHCLANU014F004, GUID-4C982429]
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

- 2026-12-29 00:25 → 02:02 grammar-engineer (80 min, without the 17 min of the return of T0858)
- 2026-12-29 02:23 → 02:42 grammar-engineer (19 min, the return of review 1)

## Log

- 2026-12-29 00:29 grammar-engineer: case table stands (26 rows, measured on the current binary and with cobc 3.2). Larger than S: STOP RUN GIVING is not executed at all today, not only with reference modification. New estimate: 1.5 h left. Progress by the steps table, lowering, Java, native, tests.
- 2026-12-29 00:44 grammar-engineer: the return of T0858 goes first, as a commit of its own. Reviewer's points and the dimension called / not called taken in (C1 to C11).
- 2026-12-29 01:00 grammar-engineer: code, tests, docs (en, zh, ja) and design/cases/giving.tsv (30 rows) written; full run on the pool started (check, crates, Java, compiled, golden full). Found on the way: national items are refused for Micro Focus everywhere, so row 10 is a refusal; a redundant int cast in Java, corrected.
- 2026-12-29 02:02 grammar-engineer: second return of T0858 taken in (four points). Full run on the pool (i-07ff7ea71a070f35c), on the tree before the commit: check without warnings (without cobaltite-gui); parser, kg, grammars, semantics, interp, lint, ir, llvm, java and cli compile: 0 failures; golden full 510/510 and 459/459, 0 differ. Own folders there removed, machine left up.
- 2026-12-29 02:02 grammar-engineer: precheck of 34afca91e against 5623b411b: ok (651 s)
  commit ok, text ok, check ok, clippy ok, rules ok, tests ok
  cargo test -p cobaltite-rules --test dialect_questions --test docs_contents --test manual_pages --test unspecified --test old_names: 31 passed, 0 failed, 0 ignored (5 binaries)
  cargo test -p cobaltite-cli --lib --test compile: 42 passed, 0 failed, 0 ignored (2 binaries)
  cargo test -p cobaltite-interp --lib --test mf_hostfd --test micro_focus: 208 passed, 0 failed, 5 ignored (3 binaries)
  cargo test -p cobaltite-ir --lib: 4 passed, 0 failed, 0 ignored (1 binaries)
  cargo test -p cobaltite-java --lib --test messages_in_source_encoding --test mf_hostfd --test micro_focus --test pointers: 182 passed, 0 failed, 0 ignored (5 binaries)
  cargo test -p cobaltite-llvm --lib: 2 passed, 0 failed, 0 ignored (1 binaries)
  cargo test -p cobaltite-parser --test dialects: 196 passed, 0 failed, 0 ignored (1 binaries)
  cargo test -p cobaltite-semantics --test flow --test uses: 30 passed, 0 failed, 0 ignored (2 binaries)
- 2026-12-29 02:42 grammar-engineer: review 1, points 1, 2, 3 and 6, and GIV011 of 7, in 869912824. Point 1: at the CALL, by what the program gave back in this run; a whole item of characters is refused too, as it gave the same wrong number (GIV036 to GIV038, H"nn" is GIV039). Left of 7, for T0868: compiled tests for GIV032 and the pointer and parameter part of GIV031.
  Tests before the commit: parser, grammars, kg, interp and semantics without failures; cli compile 35/35; java micro_focus 137/137, pointers, mf_hostfd. In a first run on a loaded machine java `close_puts_changes_beside_a_file_into_it_…` failed once (there.cobaltite-writes missing), passed in the second; cause not looked into. Golden full of 869912824 (i-066288a22ad88002b): 510/510 and 459/459, 0 differ.
  precheck of 869912824 against 34afca91e: ok (675 s): commit ok, text ok, check ok, clippy ok, rules ok, tests ok
  (rules 31 passed in 5 binaries; cli compile 35; ir lib 4; java micro_focus 137; llvm lib 2; parser dialects 196; 0 failed, 0 ignored).

## Result

Commit 34afca91e (on the merge of main 4a2383f47). The full run was before a last change without effect: named End variants instead of `_` in java calls.rs, which clippy asked for; precheck ran after it.
- STOP RUN GIVING/RETURNING: integer, ZERO, level 78, LENGTH OF, COMP-5 item; run, compiled, Java; also in a called program.
- GOBACK, EXIT PROGRAM: also a part of an item (known or computed length), pointer, ZERO.
- T0858 points: (1) Java skips all checks before an EXIT PROGRAM which goes on, parameters included; run did dereference a pointer there, corrected too. (2) Java follows EXITPROGRAM"GOBACK". (3) its item, right and wrong subscript, in run, native, Java. (4) EXIT PROGRAM GIVING ADDRESS OF is executed in run, native, Java.
- Found on the way: Java did not dereference P1::F1 after GIVING; corrected.
- Cases: design/cases/giving.tsv (35 rows). Docs: execution.md, compatibility-notes note 24, option-effects.md, java.md (en, zh, ja).
Programs that change: Java with EXITPROGRAM"GOBACK" ends the run at EXIT PROGRAM in the first program, as run does. Strict MF reports ADDRESS without OF in EXIT PROGRAM and STOP RUN.

## Notes for others

- Refused still: STOP RUN GIVING of an item which is not COMP-5, and GOBACK of a part or a pointer in the first program (T0868); SIZE, NULL, a section used as a function, national items, a part up to the end of an item with OCCURS DEPENDING ON.
- GIV018 has no test: GOBACK in the first program with a whole item which is not COMP-5 gives its bytes as COMP-5 (T0868).
- There is no design/giving.md, only the case table.

## Review 1 (RETURN, 34afca91e)

Before the merge:
1. statements.rs:2277-2300 `system_area_with`: a CALL without GIVING of a program which gives a part or a pointer: `GOBACK GIVING E(1:4)` with '00120000', then DISPLAY RETURN-CODE: run 12, compiled 842084400 silently, Java refuses. 'abcd' or a pointer: run 163, compiled a number. ADDRESS OF differs the same way. No row. Decided by the PM: compiled programs refuse a part, a pointer and ADDRESS OF there until T0884; rows for the three.
2. `GIVING H"07"` (HRLHLHCLANU014F002: H"nn" is a numeric literal): STOP RUN gives 7, GOBACK and EXIT PROGRAM refuse (statements.rs:2244), strict MF reports all three (Cobol.kg:6490-6496, 7855-7861, gobackStatement). `78 K VALUE H'07'` runs. No row, no test.
3. HRLHLHNOTN does not allow 0 or ZERO ("neither signed nor zero unless explicitly allowed"); the result is right by the example `goback returning 0` (GUID-3F646409, ED 11.0): cite that. giving.tsv GIV007, GIV002; Cobol.kg:6487; statements.rs:2250; tests; compatibility-notes en/zh/ja.
May follow:
6. The notes say cobc takes no SIZE; strict GC accepts `STOP RUN GIVING 1 SIZE 2` (Cobol.kg:7860 has no mark).
7. GIV011, GIV032 and the pointer and parameter part of GIV031 say compiled `yes` without a compiled test.
Points 4 and 5 are in T0868.

## Review 2 (PASS)

T0866 second review (869912824): PASS. Points 1 to 3 are met, each with a test. The correction adds one new false warning, in strict GnuCOBOL only (A).

The author's log has golden full and precheck of 869912824 as still running; the merge depends on both being clean. I ran neither.

**Checked** with my own build of 869912824, about 17 probe programs in run, compiled and Java, plus strict MF and GC:
1. **Met.** A compiled program now ends at the CALL with a clear message for a part of an item, a whole item or group of characters, a pointer and ADDRESS OF.
   - It decides by what was given back in this run: a callee that gives 8 once and a part the next time stops only the second time. `CALL W` with the name in an item is covered.
   - CALL with GIVING, with GIVING OMITTED, and nested calls still run.
   - Test: `characters_given_back_to_return_code_stop_a_compiled_program_hrlhlhpdf804`, rows GIV036 to GIV038.
2. **Met.** H"07" runs after all three statements, and strict MF takes it. Strict MF still reports X"07". Tests in dialects.rs, java micro_focus.rs and `giving-hexadecimal-mf`; row GIV039.
3. **Met.** 0 now cites GUID-3F646409, in code, tests and the notes in en, zh and ja.

Points 6 and GIV011 of 7 are done too.

**May follow**
- **A. New, from this commit.** Strict GC now reports `GOBACK GIVING H"07"` ("GnuCOBOL does not have this goback statement, only Micro Focus"), and the same for EXIT PROGRAM and STOP RUN.
  - cobc 3.2.0 compiles all three without a message (measured now, `-std=default` and `mf`). Main did not report GOBACK, and 34afca91e reported none of the three.
  - Fix: `%only(MF GC) hexadecimal` at Cobol.kg:6492, 6545 and 7860, and H"07" in the GC lists of the three tests in dialects.rs.
  - It is a warning only and does not affect a run. If the final merge test has not started, take it in now; otherwise make it the first commit after. It is a grammar change, so golden full applies.
- **B. For T0884, exists on main already.** A whole edited item still gives a silent wrong number in compiled programs: `01 Z PIC ZZZ9 VALUE '  12'. GOBACK GIVING Z`, CALL without GIVING: run 12, compiled 842080288. `PIC XXBX`: run ends with error 163, compiled 857748017.
  - `refuse_characters_given` (emit.rs:3994) matches only Text, RightText and Pointer. The new line in execution.md says "characters", which reads as if edited items were covered.

Commits: none; worktree unchanged.
Tests: probes only; author's counts not repeated.
Time: 5 min (02:42 to 02:47).
Needs: your decision on when A goes in.
Machine: i-066288a22ad88002b at 81 % disk; my two folders (`~/src-t0866-review`, `~/t-t0866-review`) are removed, the author's are untouched.
Details: this message; I did not write to the task files.
