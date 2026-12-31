---
id: T1381
title: Java and run end a program differently: random test control, seed 3001, program F3026: Java goes on to LIMIT, run ends
short: Java 与 run：PERFORM 重入时结束位置不同
state: todo
priority: medium
size: S
estimate_h: 2
owner: -
worktree:
branch:
depends: []
claims: []
progress: 0
batch: -
---

## Brief

Found by the random tests of delivery 308 with new seeds; the same on main (2027-01-01, log main-random-control.log). COBALTITE_SEED=3001 COBALTITE_FUZZ=60 cargo test -p cobaltite-java --test random -- --exact control. Look first at the note AGAIN (cobaltite-java lib.rs): a PERFORM which is executed again before it has come back, where the interpreter does as Enterprise COBOL and Java as GnuCOBOL: is the note missing here, or is it another difference.

## Log

## Time

## Result

## Notes for others
- 2027-01-01 00:08 pm: program kept in ~/.cobaltite/scratch-moved/T1381/F3026.cbl (P0 performs P1, which goes back into P0: a PERFORM entered again).
