---
id: T1296
title: Docs: thread documents stale after T1290 audit (execution, oo-micro-focus, methods, compatibility README)
short: 文档：线程相关旧话纠正（T1290 审计 Defects 7）
state: merged
priority: high
size: S
estimate_h: 1.5
owner: -
worktree:
branch:
depends: [T1290]
claims: []
progress: 100
updated: 2026-12-31 18:02
---

## Brief

Correct the user docs listed in design/threads.md Defects 7 after the T1290 audit: docs/using/execution.md:571-575 (thread sections), docs/dialects/compatibility/oo-micro-focus.md, docs/using/methods.md, docs/dialects/compatibility/README.md note 6 (line ~1003) — en/zh/ja same; conclusions only, page IDs from design/threads.md. Kind docs (phases: research/write/review).

## Log

- 2026-12-31 18:02 pushed with delivery 306 (main 73113778d).

## Time

## Result

## Notes for others
- 2026-12-31 15:54 pm: written with the docs of delivery 306 (d234f54e1, b306-docs).
- 2026-12-31 17:36 pm: a docs task without the four loops of code; its text was reviewed with the corrections of delivery 306 (rules-reviewer, d234f54e1) and its docs tests are green in the full test. It ships with 306 and is closed at the push.
