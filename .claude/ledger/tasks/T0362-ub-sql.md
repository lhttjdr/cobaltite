---
id: T0362
title: "UB module: EXEC SQL (USQ), measured on Oracle Free where possible"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 4.0
actual_min: 0
progress: 0
started: 2026-12-24 07:00
updated: 2026-12-24 07:00
state: running
worktree: ../koopa-rs-t0362-ub-sql
branch: t0362-ub-sql
depends: T0359
claims: see item 4 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
---

## Brief

Item 4 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time
- 2026-12-24 07:00 → (open) procobol-engineer

## Log

- 2026-12-24 pm: created from T0356 split list.
- 2026-12-24 07:12 procobol-engineer: started. Read design, module, 50 USQ rows. No transport of the policy to run time exists yet (T0359 did static only): plan Sql::unspecified (levels other than refuse of the USQ points, resolved at lowering from Rules::unspecified, serde default) -> description decide(code, s); Java reads it from the statement JSON. Classified: points SQL (SQLLIB/precompiler), ORACLE (database answers, measurable: USQ006/007/008/013), IBM (USQ029), MF OpenESQL (USQ033/044/046/047); duplicates merged (009-011 -> 001-003, 040 -> 039, 042 -> 038); not points: 016/021/022/023/024/025/026/036/045/049 (user gives encoding or description, implementation limit, user decision). CobolSql.java is also in T0357 claims; T0357 worktree has no change there and the brief allows it.

## Result

## Notes for others
- 2026-12-24 06:59 pm: dispatched from main 525ce317d, code-only until the next box (user: start the box only when every task is blocked).
