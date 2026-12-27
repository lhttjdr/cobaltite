---
id: T0823
title: PL/SQL interpreter - a CLOB assigned to a VARCHAR2 gives a false PLS-00382
state: running
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.4
actual_min: 0
progress: 0
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
depends: []
claims: [assignments of cobaltite-plsql]
commits: []
---

## Brief

Found by reading only (report of T0783). Confirm by the PL/SQL Language Reference (implicit conversion table) and measure at both databases; correct assignment, limits (ORA-06502) and arguments alike.

## Time

- 2026-12-27 11:38 → (open) procobol-engineer (share of one session with T0819, T0823, T0824, T0825)

## Log

- 2026-12-27 11:38 pm: created from a report of this round.

## Result

## Notes for others
