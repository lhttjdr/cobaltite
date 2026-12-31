---
id: T1213
title: "check, lint and analyze read debugging lines as comments even WITH DEBUGGING MODE (MF, IBM, GC)"
short: "check/lint/流程图：WITH DEBUGGING MODE 时调试行被当注释"
state: doing
priority: high
size: S
estimate_h: 2
sprint: 306
from_sprint: 303
depends: []
claims: []
progress: 75
updated: 2026-12-31 14:07
branch: t1213-debugging
worktree: koopa-rs-t1213-debugging
kind: code
phases: [study, design, code, unit]
---

## Brief

OLC-082. A valid program gets 'problem: X is not defined', and the graph lacks those lines. The parser takes them as text only with its option executing. Found by T1196. Decide: how COPY, D lines in copybooks, $SET and the compile option change it.

## Time

- 2026-12-30 14:20 → 14:48 task-investigator (both tasks in one session)
- 2026-12-30 15:03 → 16:07 feasibility-checker as internal-designer (with a pause by the usage limit)
- 2026-12-30 16:23 → 16:48 feasibility-checker as internal-designer, round 2 (both tasks in one session)
- 2026-12-30 16:51 → 16:59 feasibility-checker as internal-designer, round 3 (both tasks)
- 2026-12-30 17:07 → 17:36 parser-engineer (code)
- 2026-12-30 17:44 → 17:54 parser-engineer (code, round 2)
- 2026-12-31 13:05 → (open) runtime-engineer (code, after review round 2: words, merge main, tests, precheck)

## Log

- 2026-12-30 14:48: study in studies/T1213.md, 96 lines of table, 20 points; check, lint and graph read D lines as comments because only `executing` sets the source stage; valid files of two programs are refused by run too (MF, IBM); web not searched (EXEC SQL, slice 3). Hand-over: decisions D1 to D5 of the study.
- 2026-12-30 15:02: feasibility-checker: study passed for slice 1; the clause ends with the program that has it, ir/debugging.rs:97 is a second place; Db2 has a page for D lines in SQL; section 9 of the study.
- 2026-12-30 16:07: design of slices 1 and 2 handed in, 658b13786 in t1213-debugging: design/debugging-lines.md, 55 rows DBL; programs with expected results in selfcheck/T1213-programs.txt; docs tests green. New beside the study: COPY and REPLACE in column 8 of a D line are refused today; RM/COBOL runs D lines of a second program.
- 2026-12-30 16:48: design round 2 handed in: missing dimension "what COPY and REPLACE change or hold in pseudo-text"; end of the clause by the name of its program; causes W1 to W4; 81 rows; 36fbd7932; docs tests green.
- 2026-12-30 16:59: design round 3: units of the owner's name are counted, forms of the name, W4 by kind; DBL-041 to 046; 907218f74; docs tests green.
- 2026-12-30 17:07: P29 (DBL-047) and the web search in docs/evidence/micro-focus.md; 83f15aaea; docs tests green. Design finished, for the coder.
- 2026-12-30 17:36: code of slices 1 and 2 written, staged in the worktree and NOT committed, as no test of the program has run; patch in selfcheck/T1213-logs/code-written.patch. cargo check --tests of 9 crates: no error, no warning (check-local.log); docs tests 11/11 (docs-code.log). Tests in apps/cobaltite-cli/tests/debugging_lines.rs (73 programs of the table in their dialects, 13 functions), cobaltite-parser/tests/debugging.rs, LSP server.rs. The collected run: selfcheck/T1213-pool.sh, then commit and precheck 83f15aaea.
- 2026-12-30 17:36: places where the design is silent or wrong; the code does what the design says there, nothing was filled:
  - G1 A comment line behind the last statement of a program without END PROGRAM is outside its node `sourceUnit` in the tree, so `lines_of` does not see it: with a clause which REPLACE makes, such a last line is dropped without a word (W2, T1 and T3 miss it). main does the same: REPLACE ==XM== BY ==WITH DEBUGGING MODE==, a last line `D DISPLAY "D".` runs, shows M, status 0. Proposal: count the comment lines behind a unit which has no end marker as its own.
  - G2 W4 is chosen where a unit before has the clause, also when that one ended rightly and REPLACE takes the clause out of this unit itself: the refusal is right, its cause and remedy are not.
  - G3 The stage knows METHOD-ID as owner of a clause, the tree part has only `sourceUnit`: the clause in one method and a debugging line in another one gives W2 with a false cause. The program is invalid (HRLHLHPDF202 (ED 2.1 en): no Configuration Section in a method).
  - G4 T2 for a copybook alone says "depends on the program" with Hitachi too, where the option decides.
- 2026-12-30 17:36: differs from the design: the refusal stands in errors_of_gaps (syntax.rs) in place of check_debugging_lines, so prototypes and units without a PROCEDURE DIVISION tell it too; comment-entries are left out by the stage; row DBL-070 corrected (`uses` has the receiver of ADD as set alone). design/debugging-lines.md is changed with it and needs the look of the reviewer.
- 2026-12-30 17:40: designer on G1 to G4, design files changed in the worktree, unstaged. G1: a line is of the unit of the last word of program text before it (DBL-048, 049, 091 to 093). G2: W4 names both causes, without the words of one kind (DBL-094; 044, 045, 054, 062). G3: methodDefinition is a unit too (DBL-095). G4: T3 for a copybook with Hitachi (DBL-096), T2 says "source". Programs: selfcheck/T1213-programs-2.txt. The coder's three changes are right.
- 2026-12-30 17:54: code round 2, staged, NOT committed, nothing of the changed program has run. G1 to G4 as designed; review points 1 to 6. The stage counts a line when the next one is asked for, and COPY, -INC/++INCLUDE and EXEC SQL INCLUDE take the rest of their line out before the copybook (comes_again, before_copybook). DebuggingLines is made once for a file, so nothing is walked per method. Rows DBL-097 to 108 are mine (097 SQL comment in column 8; 098 to 101 rest of the line; 102, 103 comment-entry; 104 W4 behind END PROGRAM without a name; 105 to 108 $IF, >>IF); design lines: step 3, DebuggingLines, the list of changes. 92 programs in debugging_lines_cases.txt. cargo check --tests of 8 crates: no error, no warning; docs tests 11/11. Time of main: selfcheck/T1213-logs/time-main.log; that of the branch comes with the pool script (T1213-time.sh). Patch and pool script renewed.
- 2026-12-30 17:57: words of code review 2 corrected (Hitachi in the guide in en, zh, ja and in the design; what DebuggingLines::of does); docs tests run again (docs-code.log); patch renewed, staged, not committed.
- 2026-12-31 13:05: merged origin/main 118f80ca7 (not next: next d1f24ca23 is an ancestor of main) into t1213-debugging; conflicts resolved keeping both sides (micro-focus evidence, other-results guides en/zh/ja, graph-export en/zh/ja, semantics/lib.rs); docs tests green locally (11/11). Pool run started on i-0b8cc9d134862b408 (waiting for a slot); round 2 words already corrected at 17:57. Remaining: timing figure in design, commit, precheck, submit.

## Notes for others

- For the batch with T0614 (Hitachi runs): once both are merged, `run` takes debugging lines of a program with the clause as comments (Hitachi reach is Nothing), and only check, lint, the editor and analyze tell it (T3). Today no Hitachi program runs, so nothing is silent now. Whoever is merged second needs a row for it, and a decision whether `run` tells it.
- 2026-12-31 14:07: first pool run (branch+merge, old cases, machine i-0093...) found red tests: interp test expected old W4 words (fixed); debugging_lines_cases 15 faults: 3 ISO cases used GOBACK a statement ISO 1985 lacks (EXIT PROGRAM now); 5 Hitachi message expectations short and DBL-060 missing X/P1 findings (guide x3, rows, cases fixed); class-first and FUNCTION-ID Java known not yet (columns no, `--- not yet` per way in the test; DBL-060); a_base test changed manifest version only, not unit key (now mutates key). Design rows DBL-025/026/037/043/060/077/095/096 updated. Waiting for the old run to end to rerun changed tests, timing figure, commit and precheck.
