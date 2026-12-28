---
id: T0858
title: Micro Focus - EXIT PROGRAM GIVING of a qualified name (FB OF FR) does not parse
short: EXIT PROGRAM GIVING
state: merged
worktree: ../koopa-rs-t0858-exit-giving-qualified
branch: t0858-exit-giving-qualified
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.4
actual_min: 40
progress: 100
started: 2026-12-29 00:01
depends: [T0707]
finished: 2026-12-29 02:02
commits: [15f75671a, 8ab68a231, 34afca91e]
updated: 2026-12-29 02:02
evidence: [HRLHLHPDF907, HRLHLHPDF911IMG, HRLHLHPDF908]
claims: [Cobol.kg exitStatement and returningPhrase, their tests]
---

## Brief

`EXIT PROGRAM GIVING FB OF FR` does not parse with MF:VC-2.3-U2, while `GOBACK GIVING FB OF FR` does (seen by the Java agent of T0707; cause not looked into). Start: Cobol.kg:6448 (exitStatement, exitGiving) and :6474 (returningPhrase). First check in the Micro Focus manual what may follow GIVING of EXIT PROGRAM; a test names the page. If valid: fix, and run it with run and Java. Grammar change: golden full.

## Time

- 2026-12-29 00:01 → 00:24 grammar-engineer (23 min)
- 2026-12-29 00:31 → 00:48 grammar-engineer (17 min, first return; the second is in the time of T0866)

## Log

- 2026-12-28 22:21 pm: created from the report on T0707 (Java).
- 2026-12-29 00:03 grammar-engineer: cause: returningPhrase tried `integer` first, whose integerConstant takes any name, so OF, (subscript) and (1:4) stayed unread. HRLHLHPDF907/HRLHLHPDF911IMG: identifier-1, ADDRESS OF identifier-2 or integer-1, same as GOBACK. Fixed the order (also the ACU form without GIVING, and GC, whose cobc 3.2 takes them); tests written, running. Progress by steps of the brief (fix 1/2, tests and golden left).
- 2026-12-29 00:24 grammar-engineer: pool i-07ff7ea71a070f35c (own folders, removed; machine left up): all green, committed 15f75671a.
- 2026-12-29 00:24 grammar-engineer: mishap: scratchpad/pool.sh was the same file name as T0862's script. T0862's version replaced mine while mine ran, so I started a second copy of its sync and tests on i-062e733718aeab4a7 (~/src-t0862, ~/t-t0862); I stopped the local side. One cargo test of cobaltite-description also ran in my worktree without the build lock.
- 2026-12-29 00:31 rules-reviewer: review of 15f75671a: RETURN. In a program that was not called, EXIT PROGRAM GIVING T(I) with I out of range stops run and native ("a subscript of T is 9, and has to be from 1 to 3", exit 3), Java goes on; HRLHLHPDF907, general rules of format 4: execution continues with the next statement. cobaltite-ir statements.rs:2273 lowers the operand (give_back) before End::Leave tests whether there is a caller; did not parse before this commit. Same commit: tests for a level 78 operand of EXIT PROGRAM and for native with a qualified/subscripted item. Level 78: run, check, uses, flow, layout, lint, graph equal with old and new grammar; run, native and Java give 42.
- 2026-12-29 00:48 grammar-engineer: return done, 8ab68a231: Condition::Called guards the operand; run, Java and native, called and not called. interp micro_focus 192 and mf_hostfd 12, java micro_focus 132 and mf_hostfd 13, native 399 programs and the HOSTFD ones: 0 failures; cargo check without warnings. In one earlier run of java micro_focus `two_files_on_one_path_refused_ufi024` failed once (files of run and Java differed) and passed in the next 3 whole runs and 2 single ones: cause not looked into, the machine was shared.
- 2026-12-29 01:02 rules-reviewer: second review, 8ab68a231 (by reading, nothing run): RETURN. The points of 00:31 are dealt with, and the changed expectations follow HRLHLHPDF907. New: Java still evaluates in a first program with parameters: goes_on guards only undefined_before, while reach_before and unknown_before (java statements.rs:232-235) still write Cobol.reach/Cobol.known, so EXIT PROGRAM GIVING L with L left out or short in the description ends Java, and run goes on. Missed before: EXITPROGRAM"GOBACK" is not read by Java (goes on, run ends); no test of it with an item in run, native or Java. UFI024 failure: not from this commit.
- 2026-12-29 02:02 grammar-engineer: second return done in T0866, commit 34afca91e; details and tests there. precheck of 34afca91e against 5623b411b: ok (651 s)
  commit ok, text ok, check ok, clippy ok, rules ok, tests ok
  cargo test -p cobaltite-rules --test dialect_questions --test docs_contents --test manual_pages --test unspecified --test old_names: 31 passed, 0 failed, 0 ignored (5 binaries)
  cargo test -p cobaltite-cli --lib --test compile: 42 passed, 0 failed, 0 ignored (2 binaries)
  cargo test -p cobaltite-interp --lib --test mf_hostfd --test micro_focus: 208 passed, 0 failed, 5 ignored (3 binaries)
  cargo test -p cobaltite-ir --lib: 4 passed, 0 failed, 0 ignored (1 binaries)
  cargo test -p cobaltite-java --lib --test messages_in_source_encoding --test mf_hostfd --test micro_focus --test pointers: 182 passed, 0 failed, 0 ignored (5 binaries)
  cargo test -p cobaltite-llvm --lib: 2 passed, 0 failed, 0 ignored (1 binaries)
  cargo test -p cobaltite-parser --test dialects: 196 passed, 0 failed, 0 ignored (1 binaries)
  cargo test -p cobaltite-semantics --test flow --test uses: 30 passed, 0 failed, 0 ignored (2 binaries)

## Result

Returns: 8ab68a231 (nothing is read without a caller) and 34afca91e (Java: parameters, EXITPROGRAM"GOBACK"; tests of ADDRESS OF). First commit:

Commit 15f75671a. EXIT PROGRAM GIVING/RETURNING takes an identifier with qualifiers, subscripts and reference modification, ADDRESS OF an identifier, or an integer; same operands as GOBACK. Also ACU and GC.
Tests: cargo check (without cobaltite-gui) no warnings; parser, kg, grammars, semantics, interp all green; Java `giv` tests of micro_focus and mf_hostfd 5/5; golden full 510/510, preprocessing 459/459, 0 differ. Not run: the rest of the Java tests, NIST, native.
Docs: none; no spec or list changed, and the diagram of HRLHLHPDF911IMG was marked supported already.
Open: see Notes for others.

## Notes for others

- GIVING with reference modification, E(1:4), parses but is refused by run and Java for GOBACK and EXIT PROGRAM alike ("not supported: E(1:4) after GIVING", cobaltite-ir statements.rs give_back). HRLHLHPDF907 allows identifier-1 of the right size: valid code refused.
- EXIT PROGRAM GIVING ZERO in strict MF is taken as a constant named ZERO, and check says "ZERO is not defined"; before this change too.
- EXIT PROGRAM GIVING ADDRESS X without OF is accepted at every level, while the picture HRLHLHPDF911IMG of 11.0 underlines OF; not changed.
