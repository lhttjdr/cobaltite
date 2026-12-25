---
id: T0520
title: "One-off: samecharset-table-interpreter (compiled) ran instead of being refused"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0455
claims: tests/oracle-refused (samecharset-table-interpreter), crates/cobaltite-description/src/sql (interpreter charset checks)
---

## Brief

In one full tools/oracle-test.sh run on the task slot (T0500 branch 3a66fa704, 2026-12-25 about 13:20), the oracle-refused program `samecharset-table-interpreter`, compiled, was not refused ("the Oracle client gave a text which is not UTF-8") and ran to exit 0, failing `refused_with_the_database`. Rerun 1/1 on main 633b12815 and on the branch, and cli oracle 18/18: not reproduced. A refusal that sometimes does not happen is a wrong-result defect. Find the source of non-determinism (environment such as NLS_LANG leaking between tests, test order, a cached build of the compiled program, a container state, hash-map order in the charset check). T0455 changes this charset area, so start after it merges. Details: tasks/T0500-ansi-dynamic-length-byte-order.md (Log).

Done: cause found and fixed with a test that would fail on the old behaviour, or, if it cannot be reproduced after a stress loop (e.g. 20 runs of that test and of the whole cli oracle suite), report the loop counts and close as not reproduced.

## Time

## Log

- 2026-12-25 pm: created from T0500 report.

## Result

## Notes for others
