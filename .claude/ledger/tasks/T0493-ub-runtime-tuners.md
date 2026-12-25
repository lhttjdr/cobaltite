---
id: T0493
title: "UB: UDI053-058 run-time tuners (configuration.rs, COBCONFIG in Java)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 2
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0361
claims: crates/cobaltite-runtime configuration.rs, Java runtime config, rules directives.toml UDI053-058
---

## Brief

Left over from T0361 (tasks/T0361-ub-arith-display.md, Result/Open): UDI053-058: configuration.rs reads 11 tuners without a policy; Java does not read COBCONFIG. Move onto the central unspecified registry (literal decide("CODE"), refuse by default, tests at default and non-default level, Rust/Java/native equal, docs en/zh/ja, inventory).

## Time

## Log

- 2026-12-25 pm: created from the T0361 report.

## Result

## Notes for others
