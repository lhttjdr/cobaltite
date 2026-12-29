---
id: T0370
title: "UB module: PL/SQL refusals review (UPL)"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: merged
worktree: ../koopa-rs-t0370-ub-plsql
branch: t0370-ub-plsql
depends: T0359
claims: see item 12 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
updated: 2026-12-30 04:24
---

## Brief

Item 12 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time

## Log

- 2026-12-24 pm: created from T0356 split list.

## Result

## Notes for others
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
- 2026-12-30 04:24 pm: done already, found by the backlog check (studies/backlog-1.tsv): 5 of 5 UPL rows registered; crates/cobaltite-rules/tests/unspecified_sql.rs:283-349, cobaltite-interp/tests/sql/cases.rs:3690-3763, apps/cobaltite-cli/tests/oracle.rs:2363 (upl001). What else is unsettled in PL/SQL is refused as "not supported yet", 2 places name no page (run.rs:7967, 8186).
