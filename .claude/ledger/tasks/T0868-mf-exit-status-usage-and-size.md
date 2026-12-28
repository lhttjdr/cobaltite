---
id: T0868
title: Micro Focus - status of the run from GIVING of GOBACK, STOP RUN: usage of the item and RTNCODE-SIZE
short: 退出码的类型和大小
state: ready-to-merge
worktree: ../koopa-rs-t0868-status-of-run
branch: t0868-status-of-run
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.8
actual_min: 79
progress: 100
started: 2026-12-29 02:03
depends: [T0866]
commits: [f95df1046, 2128f2931, b3be9f827, 7f90e3797]
claims: [end of the run in cobaltite-ir, -interp, -native, -java; RTNCODE-SIZE]
---

## Brief

Found by the look at the case table of T0866 (probed with the debug binary, 2026-12-29):

1. In the first program `GOBACK GIVING RC` with S9(9) COMP is taken without a check, and `GIVING E` with X(4) 'ABCD' exits 65. FC06: the item has the type and usage which the system expects, normally S9(9) COMP-5. A CALL checks the usage, the end of the run does not: a silent wrong status. Settle X(4), COMP, COMP-3, DISPLAY and POINTER: refuse, register a point, or justify the conversion by a page. RETURN-CODE itself (COMP) and level 78 must go on.
2. `$SET P64 RTNCODE-SIZE"4"` with `GIVING R5` (S9(9) COMP-5) is refused ("has to have the 8 bytes"). By FC06 the size follows RTNCODE-SIZE (default 4, P64 sets 8: HRCDRHCDIR5S), so valid code is refused. Sizes 4 and 8, with and without P64.

Take care: point 1 may stop programs which run today; name them in the report and in the guide with a remedy.

## Cases

Pages: FC06 = HRLHLHPDFC06, F907 = HRLHLHPDF907, F908 = HRLHLHPDF908, F804 = HRLHLHPDF804, 5S = HRCDRHCDIR5S. All 32 versions of FC06 in reference/ were read: the item "must be of the type and usage that is expected by the operating system. Typically ... PIC S9(9) USAGE COMP-5", and "as if a MOVE statement had been executed". From 3.0 on (20 of them): "this declaration depends on the value of the RTNCODE-SIZE Compiler directive".
Two sizes: status of the run = RTNCODE-SIZE (2, 4, 8; the size of RETURN-CODE); system area for a caller = size of an address (F804), 4 or 8.
S = STOP RUN, G1 = GOBACK in the first program (also X with EXITPROGRAM"GOBACK"), GC/XC = GOBACK/EXIT PROGRAM when called. Every row in run, compiled, Java.

| # | Case | Expected | Source |
| --- | --- | --- | --- |
| 1 | S, G1: S9(9), 9(9) COMP-5, size 4 | its value | FC06 |
| 2 | S, G1: S9(4) COMP-5 with RTNCODE-SIZE"2"; S9(18) COMP-5 with "8", without P64 | its value; refused on main (4 bytes wanted) | FC06, 5S |
| 3 | S, G1: S9(9) COMP-5 with P64 RTNCODE-SIZE"4"; with P64 alone (UNIX) S9(18) COMP-5 | its value; the first is refused on main | FC06, 5S |
| 4 | S, G1: COMP-5 of another size than RTNCODE-SIZE (S9(9) with "2" or "8") | refused, the message names RTNCODE-SIZE; S9(9) with "2" runs on main | FC06 |
| 5 | GC, XC: size of the system area, whatever RTNCODE-SIZE | as today | F907, F804 |
| 6 | G where only one of the two sizes fits (P64 RTNCODE-SIZE"4": S9(9) or S9(18)) | runs where it fits; ends at the statement in the other role; neither fits: refused before the run | FC06, F907 |
| 7 | S, G1: COMP, COMP-3, DISPLAY, COMP-X, X, group, part of an item, with the bytes of the status | point UCA041: refused by default (S before the run, G when it is reached); unguaranteed: the MOVE of the page to COMP-5 | FC06 |
| 8 | the same with an item which MOVE cannot send to a number (pointer, floating point COMP-1: see code) | refused at every level | FC06 |
| 9 | GC, XC of the items of 7 | bytes, usage checked by the CALL: as today | F804 |
| 10 | RETURN-CODE itself, level 78, 0, ZERO, LENGTH OF | as today | FC06 |
| 11 | integer beyond the status (40000 with "2") or beyond the area | refused; G where only one role holds it: as row 6 | FC06, F907 |
| 12 | G1 ADDRESS OF: "an arbitrary returned value is set" | runs as today | F908 |
| 13 | no GIVING: RETURN-CODE of 2, 4, 8 bytes | unchanged | FC06 |
| 14 | X in the first program, ANSI | evaluates nothing, no point asked | F907 |
| 15 | remedy in the guide: S9(9) COMP-5 item, or MOVE to RETURN-CODE | runs, same status | FC06 |
| 16 | GIV018 (whole item, not COMP-5, first program) becomes row 7 | test | FC06 |

Programs which run on main and stop: GOBACK GIVING of an item of 4 bytes which is not COMP-5 in the first program (row 7); S9(9) COMP-5 there with RTNCODE-SIZE"2" (row 4).

## Time

- 2026-12-29 02:03 → 02:22, 02:42 → 02:43 grammar-engineer (between them the return of T0866)
- 2026-12-29 03:10 → 03:39 grammar-engineer
- 2026-12-29 03:39 → 05:08 grammar-engineer (half counted here, half in T0884: an estimate)

## Log

- 2026-12-29 02:05 grammar-engineer: case table stands (16 rows). Refusal as a registered point UCA041, as the type is a rule of the page but its breach has no stated result.
- 2026-12-29 02:43 grammar-engineer: written, not committed, in the worktree on top of 869912824: lowering with two roles (area of a caller, status), UCA041 with its search, Java, tests (interp, Java, 7 compiled programs, the examples of the guide), docs in en/zh/ja, docs/using/status.md, design/giving.md, GIV016 to GIV020 changed and GIV040 to GIV046 new; also the compiled tests of GIV031 and GIV032 which review 1 of T0866 asked for.
  Run on the pool before the merge of 869912824: interp micro_focus 194 and micro_focus_conventions 28 ok; mf_hostfd one test failed on its own source, corrected since. Java: 5 tests in micro_focus and 2 in mf_hostfd failed, as the blocks of EXIT PROGRAM itself were left out; corrected since, not run. Compiled programs not run yet. Waits for a machine.
- 2026-12-29 03:11: machine i-0cd464944c086fd77; base is 0f9732ca3 (batch 291). Tests run after those of T0884 A.
- 2026-12-29 03:33: committed as f95df1046 on 0f9732ca3. Before the commit on i-0cd464944c086fd77: workspace check without warnings (without cobaltite-gui); ir, llvm, rules, interp, lint, cli compile, java micro_focus, mf_hostfd, pointers, unspecified, files_and_calls: 2260 passed, 0 failed, 7 ignored. Unspecified.java regenerated there, the same. T0889 (247fa695b) merged in the worktree, rows in the new form, design/giving.md joined; its check, commit and the precheck run.

- 2026-12-29 03:39: T0889 merged (2128f2931), precheck clean. From 03:10 half of the time is counted here, half in T0884.
- 2026-12-29 04:26: the four points of review 1 and the refusal before the run committed as b3be9f827. Its precheck against 0f9732ca3: one finding (line of UCA041 in the inventory), all else ok, 0 failed (rules 40 and 147, cli lib and compile 45, interp 239, ir 4, java 160, llvm 2, diagrams 14).
- 2026-12-29 04:45: review 2, both points written, not committed, tests run on i-0cd464944c086fd77: RETURN-CODE after GIVING is taken as without GIVING, in each size and for a caller too; the test runner is a caller (`Program::is_suite`, `lower_suite`), in the three ways, EXIT PROGRAM included. No MFUnit page says otherwise: GUID-338FFB06 only has "a code which is not 0", the examples give back binary-long, literals and RETURN-CODE. Also S9(9) COMP-5 with P64 at 2.3 in three ways and the sentence of the guide. Rows GIV-064 to GIV-069.
- 2026-12-29 05:08: **committed: 7f90e3797** (tip of t0868-status-of-run), both points of review 2 and both corrections (guide tests in interp and Java, the sentence of the guide with its two exceptions and the old results in suites). On i-0a94cfdbb3aaaaa7b: suites and status, run, compiled and Java: cli 10, java status 6, interp conventions and entries 39, rules 10, 0 failed. Found by the new test and corrected: compiled suites entered the test cases as called, so they gave raw bytes. Precheck runs.
- 2026-12-29 05:12: the precheck of 7f90e3797 against 0f9732ca3 was stopped on the word of the coordinator, as the full test of batch 292 covers it. Finished before that: commit, text, check, clippy and rules ok. **Its tests step did not finish.**

## Result

`GOBACK` of the program which runs first and `STOP RUN` give the system an item or integer of the size of the status, not of an address: from 3.0 on the size is that of `RTNCODE-SIZE`; earlier releases do not name the directive there and take S9(9), and 8 bytes with 64 bits. An item which is not `COMP-5`, or is `COMP-5` with decimals or `P`, is `UCA041`: refused before the run by default, a `MOVE` to `COMP-5` with `unguaranteed`. `RETURN-CODE` after GIVING is as without GIVING, in every size. The runner of `cobaltite test` is a caller: no UCA041, the result is a `MOVE` of the item. The same in run, compiled programs and Java.

This stops programs which ran before (an item of 4 bytes which is not `COMP-5`, in the first program) and changes results in test suites (decimals, `EXIT PROGRAM`). docs/using/status.md (en, zh, ja) says who is affected, old and new, and what to do; its examples are tested.

Tests before the commit of 7f90e3797: see the log, 05:08. Its precheck is not complete (stopped, see the log); the last complete one is that of b3be9f827 (one finding, the inventory line, corrected in 7f90e3797).

## Notes for others

## Added by the PM

- design/giving.md is missing (only the case table exists): write it here, with the points of T0858 and T0866.
- GIV018 (GOBACK of a whole item which is not COMP-5, first program) has no test.
- From the review of T0866: `S9(7)V99 COMP-5` 1.50 exits 150, `S9(8)P` 50 exits 5, all three ways: `is_comp_5` (statements.rs:2282) does not look at the scale. HOSTFD with the file not open, first program, `GOBACK GIVING FR(1:4)`: run and compiled say "not supported", Java UFI039.

## Review 1 (RETURN)

T0868 review of f95df1046 + merge 2128f2931: **RETURN** (read only, branch not built; "main" results are from the existing debug binary).

Must change:
1. **The size rule ignores the release (confirmed)**, `crates/cobaltite-ir/src/statements.rs:2275,2310` (`self.return_code.size` at every level). HRLHLHPDFC06 names RTNCODE-SIZE only in VC 3.0+ and most ED books from 3.0 (VS2017) on. VC 2.3 U2, ED 2.1-2.3, ED 3.0/4.0 (not VS2017), SE and NX only say "typically S9(9) COMP-5", with the size of the area set by the operating environment. `$SET RTNCODE-SIZE"2"` + `GOBACK GIVING` S9(9) COMP-5 runs on main with `MF:VC-2.3` (exit 6). It now stops, citing a page which does not say so there. Decide by level: keep S9(9) there, or register a point. Add rows and tests at 2.3 and 3.0, and say it in design, guide and execution.md (3 languages).
2. **Wrong message, UCA041 hidden (confirmed by reading)**, `statements.rs:2331`. If the item misses the caller's size and is also UCA041, only the caller's text is given. Example: `RTNCODE-SIZE"2"`, S9(4) COMP, GOBACK in the first program. It is refused before the run with "has to have the 4 bytes of the system area", without the code, though `unguaranteed` accepts it. Following the message leads to the 2-byte refusal. P64 with `RTNCODE-SIZE"4"` and S9(9) COMP is the same. This contradicts GIV-018 and the docs ("when it is reached"), and the guide's table lacks the message. The Java test covers only `unguaranteed`: add the default and `measured`.
3. **GIV-040 says compiled "yes" without a compiled test**; its Java test has only `unguaranteed`. Add STOP RUN with a non-COMP-5 item, default and `unguaranteed`, compiled, and the default in Java. `giving-part-status-mf.shows` and `hostfd-status-part-mf.shows` should also name UCA041.
4. **GIV-046 "the run ends with the number" is not tested for the guide's programs**, `micro_focus_conventions.rs:~509`: only "done" is compared, never status 4, and only in run. The guide's command and TOML block are not run either. Check the status in all three ways.

In order: refusing a non-COMP-5 item is supported by every edition read (type and usage "expected by the operating system"). The merge lost no row (48 on both sides, new form) and no rule of design/giving.md. Apart from 1 and 2, en, zh, ja, inventory and totals agree. I found no run/compiled/Java difference by reading.

For the PM to decide: GOBACK in the first program refuses only when reached, so output, files and SQL are already done. The guide says so and main does it for parts and pointers, but it now hits whole COMP items. All three ways know the first program at the start, so refusing before the run looks possible.
Later: with `unguaranteed`, `decide` runs when lowering, so a program that is only called also gets the UCA041 warning; "no point is asked" (GIV-045, unspecified-behaviour.md) is then not true.
Proposed line for cases.md: "A rule from a sentence that only later editions have: a row at the last release without it."

## Review 2 (RETURN)

T0868, second look at b3be9f827 (tip not moved, tree clean): **RETURN**. By reading only; precheck counts still missing. The four points are closed in run, compiled and Java; two other places are wrong.

Must change:
1. **`GIVING RETURN-CODE` is refused with `RTNCODE-SIZE"2"` (missed before)**, `crates/cobaltite-ir/src/statements.rs:2334-2380`. `return_code()` (`rules.rs:11`) keeps the 2-byte register as `Binary`/`WholeBinary`, so `is_comp_5` is false. From 3.0 on, STOP RUN and GOBACK in the first program give UCA041. Before 3.0 its 2 bytes also miss `status_sizes` [4]. The guide (3 languages) says `RETURN-CODE` is not affected, GIV-002 has it as `ok`, and GUID-82574520 shows `goback returning return-code`. HRLHLHPDFC06 describes this MOVE for a run without GIVING, so take the register as it is there. Test sizes 2, 4 and 8, at 2.3 and 3.0, in all three ways; GIV-002 is tested only at size 4.
2. **`cobaltite test`: Java differs from run and compiled (difference missed before; the new check widens it)**. The interpreter (`testing.rs:50` calls `start`) and `compile::build` now refuse a whole suite that has `goback returning` a non-COMP-5 item in any test case. Java counts the suite as called (`calls.rs:263`), so `starts(0)` is false: no refusal, no warning, and the test case gets the bytes. Decide whether the runner is a caller or the system, do the same in all three, and add a row, a test for each way and a line in `mfunit.md`.

Closed:
- Point 1: level 19 is the right border by the pages; 2.3 and 3.0 are tested in all three ways.
- Point 2: the message has UCA041 and the caller's size; default, `measured` and `unguaranteed` are tested.
- Points 3 and 4: STOP RUN is tested compiled and in Java; the guide's programs end with 4 in all three, and its command and TOML are run.
- Nothing runs before a refusal, and a program that is only called is no longer warned.
- The guide says who is affected, alike in en, zh and ja, apart from the `RETURN-CODE` claim in 1.

May follow separately:
- S9(9) COMP-5 with P64 at 2.3 (the usual 64-bit case, newly accepted) is tested only in run, by output; add the exit status, compiled and Java.
- The guide could say that a `GOBACK GIVING` which is never reached also stops the first program; exit code 3 for Java has no test.
- For cases.md: "A rule on items: also the special registers, in each size a directive gives them", and "What refuses the first program: also `cobaltite test`, in all three ways."

## Review 3 (RETURN)

T0868, third look (uncommitted diff on b3be9f827, by reading only; I have not seen test counts): **RETURN** for two small corrections. Both points themselves are right.
Must change:
1. Two guide tests will panic. status.md now has 4 `cobol` blocks and one more output block, but only compile.rs:1304 was adapted. Still on the old patterns: /home/demo/Workspaces/koopa-rs-t0868-status-of-run/crates/cobaltite-interp/tests/micro_focus_conventions.rs:794 (3 sources) and :796 (2 messages), and /home/demo/Workspaces/koopa-rs-t0868-status-of-run/crates/cobaltite-java/tests/micro_focus.rs:436 (3 sources).
2. docs/using/status.md:96 (zh:100, ja:100) says "nothing in this page stops a test case", which is not true. An item of the wrong size refuses the whole suite (GIV-069, exit 36, a message about the size of the system area). `STOP RUN GIVING` of an item which is not COMP-5 is still UCA041 there (`roles.called` is false), and the runner refuses STOP RUN in a test case anyway. Limit the sentence to the usage of the item after GOBACK / EXIT PROGRAM, and name both exceptions.
Point 1, RETURN-CODE, is right: as without GIVING (GUID-82574520, HRLHLHPDFC06, HRLHLHPDF907). Tests: sizes 2/4/8 at 2.3 and 3.0, first program and caller, in run, compiled and Java.
Point 2, the runner as a caller, is right (HRLHLHPDF804, GUID-338FFB06). Tests in every way: COMP, COMP-3, decimals, letters, pointer, ADDRESS OF, EXIT PROGRAM with and without GIVING.
Beside it: I found nothing else broken. The callers of the changed signatures in crates/ and apps/ are all adapted, and dropping the GUID-82574520 exemption fits, as a test now names the page.
Guide and `Affected`: en, zh and ja agree, but do not give the old result in suites. Say that EXIT PROGRAM went on to the next statement and that decimals gave the raw bytes (5.99 as 599).
May follow: a row and test for STOP RUN GIVING of a non-COMP-5 item in a suite.
With 1 and 2 corrected and the related tests green in the three ways (both guide tests included), it needs no further look from me.
