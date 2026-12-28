---
id: T1025
title: Micro Focus: INVOKE ... RETURNING of a part, and a part whose length is known only at run time
short: MF：INVOKE RETURNING 部分引用
state: running
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree:
branch:
depends: [T0936]
claims: [crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-llvm, crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

INVOKE ... RETURNING T(2:3) is refused, though the class library of Personal COBOL 1.1 uses it 8 times; CALL ... RETURNING T(2:N) with N known only at run time is refused as not yet (GIV-087). Allow both by the pages T0936 found, in run, compiled and Java, with rows for N out of range, N changed by the called program, and objects.

## Log

## Time

## Result

## Notes for others
