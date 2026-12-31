---
id: T0379
title: "UB: inventory and migrate the remaining ~140 'no page tells' OO refusals"
owner: runtime-engineer
priority: medium
size: M
estimate_h: 3.0
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: T0363
claims: crates/cobaltite-runtime/src/objects*, crates/cobaltite-rules/unspecified/objects.toml, docs/unspecified-inventory.tsv (UOO rows)
kind: code
phases: [study, design, code, unit]
---

## Brief

T0363 registered 85 OO points (UOO). About 140 more refusals in the OO files that say no page tells are neither in docs/unspecified-inventory.tsv nor routed through the registry (see T0363 Result). Inventory them, register real points (codes never reused), route them through Registry::decide, test each place, docs en/zh/ja. The Java class library part (Cobol.java, java objects.rs UOO013) waits for T0029's claim to end.

## Time

## Log

- 2026-12-24 pm: created from T0363's Open item.

## Result

## Notes for others
- 2026-12-24 09:42 pm: from T0363 review: Cobol.java ~67 OO refusal texts bypass Unspecified (Java ignores policy, old texts); java cross-check compares only stdout+FAILED. Include when T0029 claim ends.
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
