---
id: T0222
title: Remove worktrees (and local branches) of merged tasks after batch 201
owner: pm
priority: 3
size: S
estimate_h: 0.2
actual_min: 10
progress: 100
state: merged
worktree:
branch:
depends: [T0211, T0216, T0218, T0219, T0221, T0135, T0152, T0133]
claims: [../koopa-rs-* worktrees of merged tasks]
evidence: []
commits: []
updated: 2026-12-22
---

## Brief

User approved 2026-12-22: after batch 201 is merged and pushed, remove the worktrees of tasks whose branch is merged into main (`git branch --merged main`), with `git worktree remove` (no --force on dirty trees: list dirty ones to the user instead), then `git worktree prune` and delete the merged local branches. Keep the worktrees of open tasks. Also delete their target dirs on EC2 only if the box is up anyway.

## Time

## Log

- 2026-12-22 pm: created (user: 可以，合完后清理已合并的工作树). 273 worktrees at creation.

## Result

## Notes for others
- 2026-12-22 20:58 pm: removed 264 clean worktrees of merged branches (and their branches); 11 left: 5 with uncommitted changes (docs-readable, pcw-run, t0156-reaches-format, t0164-level-control, todo-feedback), 4 detached (docs-readable-t, m86b, merge, parse-base), mf-diagrams-ed (not merged), t0144 (open task). Listed to the user.
