---
id: T0363
title: "UB module: OO runtime (UOO)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 4.0
actual_min: 0
started: 2026-12-24 07:00
updated: 2026-12-24 07:06
progress: 0
state: running
worktree: ../koopa-rs-t0363-ub-objects
branch: t0363-ub-objects
depends: T0359
claims: see item 5 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result)
---

## Brief

Item 5 of the split list in tasks/T0356-unspecified-behaviour-policy.md (Result); design in docs/unspecified-behaviour.md, rows in docs/unspecified-inventory.tsv (after T0356 merges).

User decisions 2026-12-24: one central module (registry, resolver, one diagnostic path); global default `refuse` plus per-rule overrides by code/name/prefix; `measured` only from GnuCOBOL (GC), Oracle Free, IBM MQ developer queue manager, else still refused; the 14 rules accepted today as open/assumed join the registry and are refused by default too (tests and examples that need them get an explicit override).

Every entry: test naming the manual pages searched; Rust/Java/native equal; docs en/zh/ja; compatibility.md where support changes.

## Time
- 2026-12-24 07:00 → (open) runtime-engineer

## Log

- 2026-12-24 pm: created from T0356 split list.
- 2026-12-24 07:06 runtime-engineer: started in koopa-rs-t0363-ub-objects (525ce317d). Read unspecified.rs, registry tests, design doc, 130 UOO rows. Findings: (1) the OO runtime has no policy at run time: ir::Program carries RunRules (Copy, no policy), native ProgramMeta the same; the policy must cross lowering (ir lib.rs field filled in lower.rs:617, which T0360 claims), and native Meta (llvm emit.rs:572, native meta.rs); (2) Java has its own class library in Cobol.java (crates/cobaltite-java/** claimed by T0029) and Unspecified.java is not wired into translated programs yet; (3) the 130 rows collapse to about 90 points (interp/native duplicates, same question at several methods).

## Result

## Notes for others
- 2026-12-24 06:59 pm: dispatched from main 525ce317d, code-only until the next box (user: start the box only when every task is blocked).
