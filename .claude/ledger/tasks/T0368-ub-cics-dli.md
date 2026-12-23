---
id: T0368
title: "UB module: CICS and DL/I (UCI, UDL)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 4.0
actual_min: 0
progress: 15
state: running
worktree: ../koopa-rs-t0368-ub-cics-dli
branch: t0368-ub-cics-dli
depends: T0359
claims: see item 10 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
started: 2026-12-24 19:00
updated: 2026-12-24 19:45
---

## Brief

Item 10 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time
- 2026-12-24 19:00 → (open) runtime-engineer

## Log

- 2026-12-24 pm: created from T0356 split list.
- 2026-12-24 19:00 runtime-engineer: started; reading design doc, inventory UCI/UDL rows, unspecified.rs.
- 2026-12-24 19:45 runtime-engineer: classified the 55 rows. CICS TS 5.3 SC34-7402-00 itself settles OVERFLOW, SIGNAL, SESSBUSY, SYSBUSY (ignore), RTEFAIL, RTESOME (return control); CICS/MVS 2.1.2 SC33-0514-2 (1991) p.232 gives AEIH for ENDINPT and AEYY for NOTALLOC: implemented, the rest of UCI010 stays a point. SC33-0512-1 (1991) pp.84, 99 (INVREQ for a second READ UPDATE) does not settle the TOKEN case (UCI031), UCI032 or UCI033. Not points (codes retired): UCI008, 024, 025, 026, 028, 038 (memory limit of Cobaltite), UCI011, 012, UDL002, 003 (what the description does not tell), UCI027 (bytes of a load module). 44 points registered, none with a level that accepts. Run-time places decide without the policy of the program (no ir/meta plumbing: lower.rs is claimed by T0360); exact since no level accepts, pinned by a test. progress 15 (step 1 of 5: classify, registry, places, tests, docs).

## Result

## Notes for others
- 2026-12-24 06:59 pm: dispatched from main 525ce317d, code-only until the next box (user: start the box only when every task is blocked).
