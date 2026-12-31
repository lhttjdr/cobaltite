---
id: T0494
title: "UB: UAR009-011 run-time undefined results under the policy (Rust, Java, native)"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 2
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: T0361
claims: runtime arithmetic undefined-result texts (Rust, Java, native), rules arithmetic.toml UAR009-011
kind: code
phases: [study, design, code, unit]
---

## Brief

Left over from T0361 (tasks/T0361-ub-arith-display.md, Result/Open): UAR009-011: run-time undefined results; Rust, Java and native share the texts, so the policy must be asked at run time. Move onto the central unspecified registry (literal decide("CODE"), refuse by default, tests at default and non-default level, Rust/Java/native equal, docs en/zh/ja, inventory).

## Time

## Log

- 2026-12-25 pm: created from the T0361 report.

## Result

## Notes for others
- 2026-12-30 04:24 pm: takes over T0492 (tasks/done/T0492-ub-strict-mode-policy.md): One refusal outside the policy; same work as T0494.
