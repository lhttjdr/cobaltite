---
id: T0359
title: "UB module: module, registry, resolver, config, check/run JSON, generated Unspecified.java"
owner: runtime-engineer
priority: high
size: M
estimate_h: 4.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0359-ub-registry
branch: t0359-ub-registry
depends: T0356
claims: see item 1 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
---

## Brief

Item 1 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time

## Log

- 2026-12-24 pm: created from T0356 split list.

## Result

## Notes for others
- 2026-12-24 05:10 pm: dispatched from t0356-unspecified-policy 2f65b93b1 (user: item 1 high).
