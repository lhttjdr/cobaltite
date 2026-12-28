---
id: T0984
title: Micro Focus: VALUE OF FILE-ID with a literal in ASSIGN is ignored, the wrong file is written
short: MF：VALUE OF FILE-ID 被忽略，写错文件
state: planned
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree:
branch:
depends: []
claims: [crates/cobaltite-semantics (files), crates/cobaltite-interp, crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

Silent wrong result: VALUE OF FILE-ID of an ordinary file with a literal in ASSIGN is ignored and the file named in ASSIGN is written. HRLHLHPDF40S says that FILE-ID counts (message COBCH1658-E, overrides). Rows TABLE-180, 198, 199 touch it. Run, compiled, Java; guide: who is affected (another file is written).

## Log

## Time

## Result

## Notes for others
