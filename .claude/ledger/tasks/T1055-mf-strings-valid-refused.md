---
id: T1055
title: Strings and functions - valid forms refused or wrong
short: 字符串与函数：合法写法被拒
state: running
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree: ../koopa-rs-t0892-audit-strings-functions
branch: t0892-audit-strings-functions
depends: [T0892]
claims: [crates/cobaltite-interp (UNSTRING, functions), crates/cobaltite-java (functions)]
progress: 0
batch: 294
---

## Brief

From the audit T0892 (tasks/T0892-*.md, section Defects, with causes and lines; rows in design/cases/strings-functions.tsv of koopa-rs-t0892-audit-strings-functions). NUMVAL-F('1.5E3') gives 1500 though the page wants a sign in the exponent (STF-196). Refused though valid: a fraction as start or length (STF-112), UNSTRING into COMP, COMP-3, COMP-5, NUMVAL and NUMVAL-C with DECIMAL-POINT IS COMMA, functions E and PI (their pages give the value). UAR012 gets the level unguaranteed that runs SQRT and the like for MF (the policy: every registered point has it); refused stays the default.

## Log

## Time

- 2026-12-29 08:48 → 08:55 runtime-engineer (reading, probes)
- 2026-12-29 09:02 → 09:06 runtime-engineer (reading, code written as a script, not applied)
- 2026-12-29 09:15 → runtime-engineer

## Result

## Notes for others
