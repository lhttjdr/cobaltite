---
id: T0961
title: run - an error after a method called by the class library has the wrong position
short: run：类库回调后错误位置不对
state: blocked
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0961-position-after-method
branch: t0961-position-after-method
depends: [T0887]
claims: [crates/cobaltite-interp]
progress: 70
batch: 294
actual_min: 7
---

## Brief

After a method which the class library called (Dictionary "atPut", detect), an error of the next statement has the position of the END of that method; Java names the INVOKE, which is right (T0887, defect 43: oo-dictkeys-mf, oo-iterators-mf). Compiled programs too: check. Done when the lines are gone from `differences.tsv`.

## Log

- 2026-12-29 08:25: written, **not compiled, not tested, not committed** (no machine). Patch ~/.cobaltite/patches/batch294/t0961.patch, on 6392beb6e.
  - Cause: run executed the INVOKE again within the end of the method which came back, so with the position of that end; compiled code jumped back to the INVOKE without telling its position. It is so for every repeat: initialization of a class, ask, iterate, sort, "finalize", signal.
  - Correction: run goes back to the block of the INVOKE and executes only its end again (`Frame::again` is that block, `Machine::repeats`); compiled `cbl_at` after the label `again`. Java was right in all six cases (seen with main's old binary).
  - T0960 changes Java only (what GOBACK GIVING gives back stays at the GOBACK in run): no overlap in code. T1025: conflicts by hand in interp `leave` (T1025 has `invoke_again(invoke)` there: call it in `run_at` where this patch has `self.invoke(invoke)` for `repeats`), in the literal of Machine and in objects.rs.

## Time

- 2026-12-29 08:18 → 08:25 grammar-engineer

## Result

Rows CALLS-540 to 544; tests invoke-again-position-{init,sort,finalize,signal}-mf in the three ways, .shows of oo-dictkeys-mf and oo-iterators-mf with the position; 2 lines less in differences.tsv. Affected: only the line and column of these messages.

## Notes for others
