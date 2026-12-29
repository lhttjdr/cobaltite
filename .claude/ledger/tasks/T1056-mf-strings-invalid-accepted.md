---
id: T1056
title: Strings and functions - invalid forms accepted
short: 字符串与函数：非法写法未报
state: review
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t0892-audit-strings-functions
branch: t0892-audit-strings-functions
depends: [T0892]
claims: [crates/cobaltite-semantics (STRING, UNSTRING, functions)]
progress: 80
batch: 294
---

## Brief

From the audit T0892 (tasks/T0892-*.md, section Defects, with causes and lines; rows in design/cases/strings-functions.tsv of koopa-rs-t0892-audit-strings-functions). Accepted though the pages forbid them: STRING into a group, COUNT IN without DELIMITED BY, REVERSE of a number, a POINTER too small for the receiver. An error of check and run for the MF dialects at the levels whose page says so; docs tell who is affected.

## Log

## Time

- 2026-12-29 09:23 → 09:31 runtime-engineer

## Result

Errors of check, and so refusals of run, compile and Java: check.string.receiver, .pointer, .delimited, .argument, for Micro Focus alone by the rule run.string-operands. Guide docs/using/strings-functions.md with a tested example, STF-034, 067, 198, 220, 257 to 260, 293 to 304.
Review: the guide and the design name the editions read; a function of the user named TRIM or REVERSE is not checked (`functions_of_the_user_named_as_intrinsic_ones_hrlhlhpdf71a_guid_9de0bf67`); IBM is in the tests of the functions; no history in the guide.
STF-303 (unsettled): a COMP-5 or COMP-X pointer of 9s which gets more digits than its picture stops the run.

## Notes for others
