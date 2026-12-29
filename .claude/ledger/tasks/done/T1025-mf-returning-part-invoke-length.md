---
id: T1025
title: Micro Focus: INVOKE ... RETURNING of a part, and a part whose length is known only at run time
short: MF：INVOKE RETURNING 部分引用
state: merged
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1025-part-after-returning
branch: join-calls-294
depends: [T0936]
claims: [crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-llvm, crates/cobaltite-java]
progress: 100
actual_min: 25
batch: 295
---

## Brief

INVOKE ... RETURNING T(2:3) is refused, though the class library of Personal COBOL 1.1 uses it 8 times; CALL ... RETURNING T(2:N) with N known only at run time is refused as not yet (GIV-087). Allow both by the pages T0936 found, in run, compiled and Java, with rows for N out of range, N changed by the called program, and objects.

## Log

- 2026-12-29 07:58: written on top of T0884 and T0936, **not compiled, not tested, not committed** (no machine). Patch ~/.cobaltite/patches/batch294/t1025-on-t0936.patch, applies to 6b97c66f2 after t0884-review1.patch and t0936-on-t0884.patch (checked). Only syntax, the shape of the case table and the parsing of the new programs were checked; most expected outputs are worked out by hand from the pages.
- 2026-12-29 08:11: review 1 done in a fourth patch, ~/.cobaltite/patches/batch294/t1025-review1-on-t1025.patch (after t0884-review1, t0936-on-t0884, t1025-on-t0936; the four in order give the tree of the worktree). **Not compiled, not tested.** Waits for a machine.
  - Point 1: the item after RETURNING of INVOKE is found once: `Frame::invoke_held` (run), before the label `again` (compiled), `held_for_invoke` (Java). Rows GIV-109 to 111; tests invoke-returning-asked-mf, invoke-returning-subscript-mf in the three ways. The old binary puts the value into the wrong element in both programs (the second one in Java too).
  - Point 2: unspecified-behaviour.md (3 languages); UCA022 at the CALL also at `unguaranteed` and `measured`, GIV-114.
  - Points 3 to 7: GIV-112, 113, texts in the Java tests, execution.md, oo-micro-focus.md. PIC N is refused by Java, so GIV-113 is run and compiled.

- 2026-12-29 09:06 Joined (03). worktree koopa-rs-join-calls-294, patches in ~/.cobaltite/patches/batch294/join-calls/joined/; not compiled.
- 2026-12-29 12:48 PM: closed, in main with 99a3c62c3. Left: note: INVOKE with RETURNING under convention 1024 stays refused, told.

## Time

- 2026-12-29 07:41 → 07:58 grammar-engineer (from 07:41 to 07:49 also the second review of T0884)
- 2026-12-29 08:03 → 08:11 grammar-engineer (review 1)
- 2026-12-29 08:29 → 10:20 grammar-engineer (the joined tree of nine tasks, together; here a share of it)

## Result

- Evidence: docs/evidence/README.md#part-after-returning. MF: the page of INVOKE has no rule against a part (HRLHLHPDF90D, HRLHLHCLANU045F005). IBM: "Must not be reference-modified" (LR 6.4 p. 364), still refused, now with the page.
- A length known only at run time (GIV-087): start and length are evaluated once, before the CALL or INVOKE. Out of the item, longer than the system area (UCA022, CALL only) or another size than what is given back ends the run before the program is entered.
- INVOKE ... RETURNING of a part: methods of the program and of the class library; run, compiled, Java. Rows GIV-095 to GIV-108.
- library-refusals.txt: 89 to 81 lines, by reading; the 8 are "a part of ... cannot be after RETURNING". To be confirmed by the pcw test, which can show other refusals behind them.
- execution.md (en, zh, ja): giving-rm is not executed; RM/COBOL is refused for URR042 and run.pointers.

Affected: Micro Focus, `INVOKE ... RETURNING T(I)` where the initialization of the class, or a "hash" or "equal" in COBOL which the class library asks, changes `I`: the value goes to the element of before the INVOKE, earlier to the one of after it (run, compiled, Java). docs/using/returning.md (en, zh, ja), example tested as invoke-returning-subscript-mf. Parts: none, they were refused before.

Open: with the convention 1024 INVOKE with RETURNING stays refused.

In the joined tree (branch join-calls-294, commit 99a3c62c3): Joined. Guide: third example (INVOKE) in returning.md, tested in run, compiled and Java.

## Notes for others

## Review 1 (RETURN)

**T1025: RETURN, 2 must-fix. CALL is right by reading; INVOKE evaluates start and length again after a class-library callback.**
**T0884: my must-fix is met** (GIV-092, 093, the guide in 3 languages, `execution.md`, `design/giving.md`).
By reading the patch; nothing compiled. Runs marked (run) used the old main binary. Compile, related tests, the pcw test and precheck are still needed.

**Must-fix**
1. **INVOKE: start and length are not always those of before the INVOKE, and Java differs.**
   - Cause: when a library method asks a COBOL method ("hash", "equal"), or a class is initialized first, the INVOKE is executed again.
     - `crates/cobaltite-interp/src/objects.rs`, `invoke`: `invoke_held` is computed anew on each entry, before `ask_again`.
     - `crates/cobaltite-llvm/src/emit.rs`, `invoke`: `self.place(to)` stands after the label `again`.
     - Java computes the area once, before `send`.
   - (run) Dictionary with COBOL keys and X(3) data, `INVOKE D "at" USING K1 RETURNING E(I)`; "hash" adds 1 to the EXTERNAL item I. `run` gives `---abc------`, Java `abc---------`.
   - So the defect exists on main for subscripts. By reading, T(J:N) takes the same path. This contradicts GIV-102, 103 and 105. If "hash" makes J wrong, the run ends after the method was entered.
   - To do: hold the values on the first entry and keep them with the waiting INVOKE (nested INVOKEs overwrite `invoke_held`); in compiled programs find the item before `again`. Do it for subscripts of whole items too, or give that a task. Add a row and a test in three ways.
   - Program: `/tmp/claude-1000/s/124976812947/scratchpad/t1025r/whole.cbl`.
2. **`docs/unspecified-behaviour.md:656` (and zh, ja) is now wrong.** It says `UCA022` "is refused before the run, whatever the `CALL` calls". With T(J:N) it is refused at the CALL, and not at all if the program is not found (GIV-096). The new run-time place is tested only at the default level; the rule wants a non-default one too (as `refused_at` in `micro_focus_conventions.rs`).

**Right by reading**
- CALL: start and length are evaluated once, before the program, in run, compiled and Java. Out of range, UCA022 and wrong size end the run before the program is entered. ON EXCEPTION comes first.
- The IR refactoring (`given_size`, `not_of_size`) keeps the old results for the other dialects.
- Pages: HRLHLHPDF90D has no rule against a part; its "no more than 8 bytes" for identifier-9 is recorded in the evidence. IBM LR 6.4 p. 364 is quoted correctly.
- (run) `giving-rm` is refused for URR042 and `run.pointers`, as the corrected RM text says.
- `library-refusals.txt`: exactly the 8 lines on parts are gone, 81 are left. Only the pcw test can show whether other refusals appear behind them.

**Minor**
3. Objects and typed items: no row or test for a part when the method gives an object reference or a number ("size"). By reading both are refused. `associtn.cbl` 405 and 412 do this (`"finalize"` returning `instancedata(i:...)`), so they are lowered now but would stop at run time. Say so in `oo-micro-focus.md`.
4. `collectn.cbl` 1280 and 1284 take a part of `lnkRealString pic x` beyond its 1 character, so they also stop when run ("is not within"). Same sentence.
5. GIV-105 has "yes" for Java, but the Java test checks only `FAILED`. By reading, Java's text comes from `Area.part`: "(8:4) is not within 10 characters", without T. Correct the message or the row; the Java tests of GIV-104 and 106 do not check the text either.
6. `execution.md` (en, zh, ja), bullet on parts: two sentences in a row say that IBM does not allow a part (p. 364, p. 323). Make them one.
7. No test of a national item with a run-time length (characters against bytes) in run and compiled.

**Proposed line for cases.md**
- An INVOKE is executed again after a class is initialized and after each method the class library asks. What counts "before the INVOKE" is tested with a "hash" or "equal" in COBOL that changes it, in run, compiled and Java.

## Review 2 (2026-12-29, pass by reading)

Both points met. Text: review of T0940. Metadata version at the merge with T0940: 39.
