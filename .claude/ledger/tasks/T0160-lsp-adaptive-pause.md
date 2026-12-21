---
id: T0160
title: LSP: shorter or adaptive wait before analysis (PAUSE 250 ms)
owner: runtime-engineer
priority: low
size: S
estimate_h: 0.3
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0148]
claims: [cobaltite-lsp PAUSE]
evidence: [tasks/T0148-lsp-edit-latency.md Result; docs/performance.md "Language server: latency per edit"]
commits: []
updated: 2026-12-22
---

## Brief

After T0158 the 250 ms wait is 54% of latency at 3k. Shorten or make it adaptive; measure.

## Time

## Log

- 2026-12-22 pm: created from T0148 recommendations

## Result

## Notes for others
