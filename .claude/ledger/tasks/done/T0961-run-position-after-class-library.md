---
id: T0961
title: run - an error after a method called by the class library has the wrong position
short: run：类库回调后错误位置不对
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0961-position-after-method
branch: join-calls-294
depends: [T0887]
claims: [crates/cobaltite-interp]
progress: 100
batch: 295
actual_min: 7
---

## Brief

After a method which the class library called (Dictionary "atPut", detect), an error of the next statement has the position of the END of that method; Java names the INVOKE, which is right (T0887, defect 43: oo-dictkeys-mf, oo-iterators-mf). Compiled programs too: check. Done when the lines are gone from `differences.tsv`.

## Log

- 2026-12-29 08:25: written, **not compiled, not tested, not committed** (no machine). Patch ~/.cobaltite/patches/batch294/t0961.patch, on 6392beb6e.
  - Cause: run executed the INVOKE again within the end of the method which came back, so with the position of that end; compiled code jumped back to the INVOKE without telling its position. It is so for every repeat: initialization of a class, ask, iterate, sort, "finalize", signal.
  - Correction: run goes back to the block of the INVOKE and executes only its end again (`Frame::again` is that block, `Machine::repeats`); compiled `cbl_at` after the label `again`. Java was right in all six cases (seen with main's old binary).
  - T0960 changes Java only (what GOBACK GIVING gives back stays at the GOBACK in run): no overlap in code. T1025: conflicts by hand in interp `leave` (T1025 has `invoke_again(invoke)` there: call it in `run_at` where this patch has `self.invoke(invoke)` for `repeats`), in the literal of Machine and in objects.rs.

- 2026-12-29 09:06 Joined (05); points 6 to 8 of the review are so in the joined tree. worktree koopa-rs-join-calls-294, patches in ~/.cobaltite/patches/batch294/join-calls/joined/; not compiled.
- 2026-12-29 12:48 PM: closed, in main with 1fc04a392.

## Time

- 2026-12-29 08:18 → 08:25 grammar-engineer
- 2026-12-29 08:29 → 10:20 grammar-engineer (the joined tree of nine tasks, together; here a share of it)

## Result

Rows CALLS-540 to 544; tests invoke-again-position-{init,sort,finalize,signal}-mf in the three ways, .shows of oo-dictkeys-mf and oo-iterators-mf with the position; 2 lines less in differences.tsv. Affected: only the line and column of these messages.

In the joined tree (branch join-calls-294, commit 1fc04a392): Joined.

## Notes for others

## Review 1 (PASS)

T0961: PASS, by reading; no must-fix. The new code was not built or run by me. I ran and compiled the four new test programs with the older main binary: all four gave the position of the method's end (26:12, 41:12, 41:12, 52:12) in both ways. The .shows want 15:12, 24:12, 25:12 and 31:12, so the tests do fail without the fix.
1. Ways to go on: class initialization, "hash"/"equal", iterate, sort, "finalize" and signal all store the block of the INVOKE. `run_at` skips the operations of that block and executes only its end, so nothing is done twice.
2. Nested INVOKEs: each frame has its own `again`. The nested `run_at` calls (opentp1.rs:336, testing.rs:92) are not reached from inside an INVOKE before its block is stored, and `repeats` is taken at the next block, so neither can go wrong.
3. An error inside a method, or in a method that an exception handler runs, keeps the position of that method's own block.
4. Compiled: `cbl_at` directly after the label `again` is right. Rows CALLS-540 to 544 fit their tests (run, compiled, Java). The two lines taken from differences.tsv are exactly those of oo-dictkeys-mf and oo-iterators-mf, whose .shows now name the INVOKE (89:12, 138:12).
5. Minor: no row has an error after "equal" (544 has "hash" and "detect"). It is the same line, asking.rs:200, so this need not hold up the merge.
6. Merge with T1025: the note is right for run, but not enough. `End::Invoke(invoke) if repeats` calls `invoke_again(invoke)`, `next` keeps `invoke(invoke)`, and `leave` keeps T0961's `repeats = true` with the block, not T1025's call.
7. Add to the note for emit.rs, `Gen::invoke`: T1025's search for the RETURNING item stays before the label `again`, and T0961's `cbl_at` comes directly after it. Every `Frame` literal needs `invoke_held` too.
8. After the merge run invoke-returning-asked-mf, invoke-returning-subscript-mf and invoke-again-position-* together, in the three ways.
