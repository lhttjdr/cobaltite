---
id: T0961
title: run - an error after a method called by the class library has the wrong position
short: run：类库回调后错误位置不对
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0961-position-after-method
branch: t0961-position-after-method
depends: [T0887]
claims: [crates/cobaltite-interp]
progress: 0
batch: 294
---

## Brief

After a method which the class library called (Dictionary "atPut", detect), an error of the next statement has the position of the END of that method; Java names the INVOKE, which is right (T0887, defect 43: oo-dictkeys-mf, oo-iterators-mf). Compiled programs too: check. Done when the lines are gone from `differences.tsv`.

## Log

## Time

## Result

## Notes for others
