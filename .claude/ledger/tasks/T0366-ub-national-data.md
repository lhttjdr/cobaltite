---
id: T0366
title: "UB module: national and data (UNC, UDT)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 3.0
actual_min: 0
progress: 0
state: todo
worktree: ../koopa-rs-t0366-ub-national-data
branch: t0366-ub-national-data
depends: T0359
claims: see item 8 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
kind: code
phases: [study, design, code, unit]
---

## Brief

Item 8 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time

## Log

- 2026-12-24 pm: created from T0356 split list.

## Result

## Notes for others
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
