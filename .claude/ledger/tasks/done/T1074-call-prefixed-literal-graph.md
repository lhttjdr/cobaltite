---
id: T1074
title: Graph and check: CALL of a literal with a prefix (c"SUB", X"..", Z"..") has no program name
short: 图：带前缀字面量的 CALL 没有程序名
state: merged
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1074-call-prefix
branch: t1074-call-prefix-literal
depends: [T0965]
claims: [crates/cobaltite-semantics/src/calls.rs]
progress: 100
batch: 295
---

## Brief

calls::unquoted does not know the prefixes C, X, Z: run calls the program, the graph and check do not tell its name. Tell it, or say unknown. Rows and tests; the X"91" kind of library numbers must stay as it is.

## Cases

GRF-079 to 086 (graph), LIB-149 (check). Expected names from the pages; `run` of 2026-12-29 00:53 as second witness: z"SUB", X"535542", an item with VALUE z"SUB" or MOVE X"535542" and a constant with z"SUB" all call SUB. That build has no control literals.

## Log

- 10:40 Code, tests, rows and docs written; only rustfmt's syntax check, never compiled. Waits for a machine.
- 2026-12-29 11:20 Committed as 938f819da on batch294 (0c0a57342): on the old base 0657ed1d4 `fall_through` of cobaltite-lint fails without this change too, and batch294 has its correction. The list of tests in Result on the new base: check with 0 warnings; 40 binaries, 557 passed, 0 failed. precheck of 938f819da against 0c0a57342: ok (commit, text, check, clippy, rules, tests).

## Time

- 2026-12-29 10:34 → 10:40 runtime-engineer

## Result

Not committed, as not tested: worktree on 0657ed1d4, copy in `~/.cobaltite/patches/batch295/t1074.patch`.

- calls.rs: `name_in`, `characters_in`, `written_name`; also for ENTRY, and for items and constants which hold such a literal. FORMAT stays 23.
- To run: `-p cobaltite-semantics -p cobaltite-graph -p cobaltite-lint`; `-p cobaltite-cli --test graph_cases --test graph --test calls --test library_routines --test check_for --test lint`; `-p cobaltite-rules --test design_cases --test manual_pages --test docs_contents`; check; commit; precheck 0657ed1d4.
- Affected: no program runs otherwise. Graph: more CALLS and PASSES, less `call-target`; X"535542" with CHARSET"EBCDIC" is now unknown. check: CAL003 and the remarks on arguments for these CALLs, no CAL001.

## Notes for others

- `run`: PROGRAM-ID z"SUB" and ENTRY z"E1" are found by no CALL (the null stays in the name, or the prefix does); PROGRAM-ID c"SUB" keeps its prefix too (`written_name` in ir/lower.rs).
- Prototype checks (prototypes.rs, called_as.rs) use `unquoted`: by reading, a CALL of z"SUB" is not compared with its prototype.
- backend/index.rs (language server) does not know ENTRY c"E1".

## Review 1 (PASS)

T1074: PASS by reading, on condition that it compiles and its tests pass. T0960: PASS by reading, commit 06c4c4e13. Nothing was built or run by me except small trials for T1074 with main's older binary. I changed nothing.

**T1074** (worktree koopa-rs-t1074-call-prefix on 0657ed1d4, uncommitted, never compiled)
No blocking finding.
- Names: the trimming of spaces and NULs and the numbers such as X"91" agree with `called_name` of cobaltite-rules. FORMAT staying 23 fits its own rule. The docs say the same in en, zh and ja.
- Trials with the older binary: for MF, "EN", "E2", x"4532" and z"E2" all reach `ENTRY X"4532"`, so the ENTRY rule is right. IBM and GC take X"535542" and refuse z"SUB".
- An item whose only value is NULs is not lost without a word: a CALL without any name still gets `call-target` (crates/cobaltite-graph/src/calls.rs:33). I found no test for it in the patch.

Notes, none holds it up:
1. An MF hexadecimal literal with an odd number of digits is valid (HRLHLHCLANU014F001), but `hexadecimal` passes `OddDigits::Refused`, so the name is unknown. That is told, not wrong. The list of reasons in docs/ai/graph-export/README.md (en, zh, ja) does not name it.
2. prototypes.rs and called_as.rs still use `unquoted`, so by reading a CALL of z"SUB" is not compared with its prototype. The author names this under Notes for others; it needs a task.
3. Still to run: the author's list in the task file (Result).

**T0960** (06c4c4e13, the tip after 2871c11e6; worktree clean)
The commit's changed lines are the same as the diff I read. All nine points of review 1:
1. Subscript evaluated once: corrected (`held_place`, also for a binary item stored in two steps). CALLS-383, Java and compiled tests.
2. Numeric-edited item: the message has the GOBACK, the name and the bytes, as in run. CALLS-384/385. The guide says that such a program now stops.
3. National-edited item: the refusal is tested at its place. CALLS-386, guide in three languages.
4. End of the statements: the position is now in the IR, so run, compiled and Java name the same place. CALLS-387, HRLHLHCPRO01U958. docs/translation/java.md is corrected in three languages.
5. SEARCH ALL: in the test and in CTL-187.
6. Compiled: cases returning-edited-ibm and returning-end-mf.
7. `leftAt` with a program that calls itself: saved before the inner CALL and given back after it. CALLS-388, with a test.
8. zh and ja introduction: no longer worded as history.
9. Commits not each tested: still open. The author says 2871c11e6 is red in file_cases (`every_row_has_its_program`), so take the branch only up to 06c4c4e13, never to 2871c11e6. aba5c5566, 617760a25 and 07aca54e7 are not known to be green either.

No new finding. The new CALLS and CTL numbers clash with neither main, batch294 nor batch294-docs.

Test state, from the task file and not checked by me:
- Green before the stop: error_positions 5, files_and_calls 26, ir, interp, llvm, native, and cli up to three_ways except file_cases. The task file names no run of the commit itself.
- Must run before the merge: file_cases (corrected, not run again), unit_test and the later cli tests, the other java suites, three_ways in full, precheck.
- The IR change gives every program's end a position. In three_ways and in expected outputs, look for a `0:0` that is now a real place.

The task file still calls the corrections "uncommitted"; its Result needs the commit id and the test counts.
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
