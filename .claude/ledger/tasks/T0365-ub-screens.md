---
id: T0365
title: "UB module: screens (USC); GC rows measured with cobc"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 3.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0365-ub-screens
branch: t0365-ub-screens
depends: T0359
claims: see item 7 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
---

## Brief

Item 7 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time

## Log

- 2026-12-24 pm: created from T0356 split list.

## Result

## Notes for others
- 2026-12-24 06:59 pm: dispatched from main 525ce317d, code-only until the next box (user: start the box only when every task is blocked).
