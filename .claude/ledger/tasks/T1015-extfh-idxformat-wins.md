---
id: T1015
title: Server Express 4.0: IDXFORMAT in extfh.cfg wins over the directive
short: extfh.cfg 的 IDXFORMAT 优先于指令
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: [T0695]
claims: [crates/cobaltite-runtime]
progress: 0
batch: 294
---

## Brief

In Server Express 4.0 the entry IDXFORMAT of extfh.cfg wins over the directive (page mgdirs); ours lets the directive win in every release. Row IXF-111 of design/cases/indexed-file-format.tsv (branch t0695-idxformat-21). Read the page of every release, then follow each. Found by reading, not tried.

## Log

## Time

## Result

## Notes for others
