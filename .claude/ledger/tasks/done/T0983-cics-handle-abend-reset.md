---
id: T0983
title: CICS: HANDLE ABEND RESET after CANCEL reactivates the exit
short: CICS：HANDLE ABEND RESET
state: merged
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t0983-b294
branch: t0983-b294
depends: []
claims: [crates/cobaltite-description/src/cics/exec/control.rs, crates/cobaltite-java (CICS)]
progress: 100
started: 2026-12-29 06:23
updated: 2026-12-29 12:48
batch: 294
---

## Brief

Read, not run: after HANDLE ABEND CANCEL, RESET should reactivate the exit (SC34-7402-00, p. 315), but control.rs forgets it at CANCEL. Confirm with a program, correct in run, compiled and Java, rows and tests.

## Cases

design/cases/cics-handle-abend.tsv (CHA-001 to 015), design/cics-handle-abend.md, in the worktree.

## Log
- 2026-12-29 06:26 runtime-engineer: page confirmed (SC34-7402-00 p. 315, SC34-7401-00 p. 372); code (control.rs, used by run and compiled; Java refuses EXEC CICS), rows, tests and docs written, nothing compiled or run: no machine. Not committed: it is the index (staged) of the worktree, T0963 is what is not staged. progress by steps of the brief.
- 2026-12-29 08:59 runtime-engineer: review 1 done, all three points: `State::entered_exit` keeps the exit, inactive, when its program takes the level over (interp `abends`, native `next_in_level`); rows CHA-016 to 019, interp tests, compiled `cics-abend-exit-reset-ibm`, second example in the guide (en, zh, ja), design. Patch ~/.cobaltite/patches/batch294/t0983.patch on 6392beb6e, worktree ../koopa-rs-t0983-b293. Nothing compiled. To run: interp `--test cics`, cli `--test compile --test flow_trace`, rules `--test design_cases --test docs_contents --test manual_pages`.
- 2026-12-29 10:16 runtime-engineer: green on 6392beb6e, commit c36179a1a (branch t0983-b294), for a0189c6a992de3b58. i-0171194f330866786: check of the workspace without warnings; all of rules, description, native; interp cics; cli compile, flow_trace: 564 passed, 0 failed; precheck text finds nothing. flow/known.tsv has two lines more for the known gap that the graph has no way back into an exit.
- 2026-12-29 12:48 PM: closed, in main with c36179a1a. Left: CHA-014, an abend in a contained program with the exit of the program around it is refused as not supported (IBM CICS) (now in found.md).

## Time
- 2026-12-29 06:23 → 2026-12-29 06:26 runtime-engineer (writing; tests to come)
- 2026-12-29 08:58 → 2026-12-29 08:59 runtime-engineer (after review 1)
- 2026-12-29 09:20 → 2026-12-29 10:16 runtime-engineer (with T0963 and T1046: joint tree, tests)

## Result

HANDLE ABEND RESET makes the exit active again which CANCEL canceled or an abend used, also from inside the exit program. Commit c36179a1a. Java refuses EXEC CICS.

## Notes for others

- CHA-014: an abend in a contained program whose surrounding program has an active exit is refused; the page gives it to that exit. Not part of this task.
- 2026-12-29 06:36 pm: blocked: written, not compiled; the pool has reached the money of 2026-12-29. Next: test and commit T0983 first, then T0963 (grammar: golden full too).

## Review 1 (RETURN)

First review by reading only; nothing was compiled. "Tried" means the older binary in target/debug. All three tasks: RETURN. Paths are relative to each worktree.

**T0983: return** (the CANCEL/RESET rule for LABEL agrees with SC34-7402-00 p. 315 and SC34-7401-00 p. 372)
1. Must fix: RESET inside an exit PROGRAM does nothing, silently. PX, the exit program of PA, says RESET and then ABEND 'TWO2': the task ends (tried). Page 372 says CICS deactivates the exit on entry to "the exit routine or program", and RESET reactivates it at that logical level. Cause: the level's handles are dropped at `crates/cobaltite-interp/src/cics.rs:439` and `crates/cobaltite-native/src/cics.rs:525`; neither is changed by the diff. Needed: a fix in both, or a refusal, plus a row and a test for each way.
2. Must fix with 1: `design/cics-handle-abend.md` ("an abend goes there: stays"), `docs/execution/cics.md:238` and the guide (`docs/using/input/README.md`), each in en, zh and ja where translated, state the rule without that exception.
3. Should: `control.rs:160` changes a second result. If the surrounding program's exit was used up by an abend (not canceled), an abend in a contained program was refused and now goes to a higher level or ends the task. CHA-013 covers only CANCEL; add a row and a test.

**T0963: return**
1. Must fix: the renumbering ordered at 06:51 is not done. The worktree still has UAR014 to 016 and NUM-309 to 322; T0916 (775de3eff) owns UAR014, UAR015 and NUM-297 to 313. Change `bitwise.rs`, `calls.rs`, `arithmetic.toml`, `Unspecified.java`, the three test files, both design files, the evidence, the inventory, and `unspecified-behaviour.md` and `using/bitwise.md` in three languages.
2. Must fix: `crates/cobaltite-ir/src/bitwise.rs`, `bitwise_not`, refuses too much. `B-NOT (A B-OR B)` gets "no data item … there is none", but HRLHLPDF603S002 says the inner result is "a temporary data item the size of the largest item used", so its size is told. This blocks the usual mask `F B-AND B-NOT (M1 B-OR M2)`. Carry the size through bitwise results; keep the point for literals and + - * /. The interp test pins `N B-AND B-NOT (N B-OR 1)` as refused; the guide table says the same. A literal larger than the item needs its own row.
3. Must fix: the remedy in `docs/using/strict.md` (en, zh, ja), CALL of `CBL_AND`, `CBL_NOT` and so on, does not run here: "there is no program "CBL_AND"" (tried, CBL_NOT too). Say so, or give one that runs, with a tested example.
4. Must fix: the run-time refusal of a negative computed operand (`negative_bits_text` in `calls.rs`, `Cobol.bits` in Java) is tested only at the default level (NUM-316). Add a non-default level in run, compiled and Java.
5. Must fix: "more than 127 bits" (`calls.rs` TOO_MANY_BITS, `Cobol.java` bitsOf) has no test. Reach it, e.g. with the product of two 8-byte items, or make it an internal error.
6. Should: the example printed in the 6.0 to 11.0 pages in `reference/` (`n2 b-or n1`, n1 DISPLAY) is refused. The evidence names only 11.0 and 12.0. Correct the releases, add a row with that example, and name it in the guide.
7. Should: the guide tests only the COMP remedy; try each table row. `- B-NOT A` is refused too, and there parentheses should help: `- (B-NOT A)`. The guide does not say so.
8. Minor: an item with P gets "may have decimals", which is false for `9P`; reword.

**T0996: return** (cause and both corrections look right; both panics seen on the older binary)
1. Must fix: no design. The diff has no row in `design/cases/` and no page in `design/`; the case table is only in the task file.
2. Must fix: `apps/cobaltite-cli/tests/line_endings.rs`, last lines: the `format` check ignores exit status and file, and only looks for "panicked". `format` drops such an x"00" without a word (tried with one at the end of a text line: file rewritten, exit 0). A file with a NUL-only line panicked before and so was safe; this fix probably exposes it to that loss. Merge T0975 first or together, and assert status and bytes.
3. Must fix: `analyze` does not tell the x"00" warning. The test asserts `errors == []` and passes over that. Tell it in the manifest, or add a `defect` row and a task.
4. Must fix: only `run` is tested for the refusal; `compile` and `java` panicked too (tried). Add both.
5. Should: the literal continued across the x"00" line checks only the warning; assert its text. The PREFIXING cases also need one program that runs in the three ways.
6. Doubt: `data.rs`, `outgrows_its_places`, looks at the whole token. If a prefixed name is joined with other text and cut again (`replacing.rs`, 640 and 716), every part gets all places, so columns in messages may shift. SUFFIXING and JOINING did not panic before (tried, 4 forms); add rows with a position check.

Proposed for cases.md: "A rule on an exit or handler: LABEL and PROGRAM each, also from inside the exit"; "A remedy that names a library routine: does Cobaltite run it?"; "A panic removed from a command that writes files: what does it write now?"
Not checked: whether anything compiles, warnings, golden and NIST. `precheck.py text main` printed nothing in either worktree. No comparison with vendor compilers was added.
