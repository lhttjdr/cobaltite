---
id: T0976
title: Lint: wrong findings of SQL005, DAT003 and the other rows of the audit
short: lint 误报与漏报
state: running
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t0903-audit-format-lint
branch: t0903-audit-format-lint
depends: [T0903, T0975]
claims: [crates/cobaltite-lint, design/cases/format-lint.tsv]
progress: 0
batch: 294
---

## Brief

The other defect rows and the 18 no-test rows of design/cases/format-lint.tsv (T0903). First SQL005, which reports EXEC SQL ... PERFORM CHECK-SQL and PERFORM UNTIL SQLCODE NOT = 0, and DAT003, which reports the STATUS item of START of a thread. FML-040 (FLW004) and FML-067 (FIL001): no page settles them; write down which reading is more useful to the reader of a lint report, with reasons, for the PM.

## Log

## Time

- 2026-12-29 05:49 → (open) runtime-engineer

## Result

## Notes for others
