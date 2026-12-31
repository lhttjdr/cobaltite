---
id: T0367
title: "UB module: files, CALL, copybooks (UFI, UCA, UCB)"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 2.0
actual_min: 0
progress: 0
state: todo
worktree: ../koopa-rs-t0367-ub-files-calls
branch: t0367-ub-files-calls
depends: T0359
claims: see item 9 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
kind: code
phases: [study, design, code, unit]
---

## Brief

Item 9 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time

## Log

- 2026-12-24 pm: created from T0356 split list.

## Result

## Notes for others
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.

- 2026-12-25: from T0430 (tasks/T0430-idxformat-external-followups.md): new plain "no page tells" refusals for EXTERNAL IDXFORMAT across programs (start of run and CALL); register them in files.toml when this task runs. T0416 IDXFORMAT refusals likewise.

- 2026-12-25: from T0430 review: Java check_external (crates/cobaltite-java/src/files.rs:275) refuses EXTERNAL files whose descriptions differ (now incl. IDXFORMAT); no test reaches it. Add one when migrating.
- 2026-12-25 07:42 pm: note from T0426 review: add tests for MF BY CONTENT/VALUE pass-on of an omitted-then-SET ADDRESS parameter and UCA002 at unguaranteed.
- 2026-12-25 07:52 pm: note: if T0380 makes the native runtime print unspecified warnings, the UCA001 compile refusal (emit.rs) can become warn-and-run; follow-up for T0367.
