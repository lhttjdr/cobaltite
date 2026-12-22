---
id: T0242
title: "LINE SEQUENTIAL line endings and COBOPT follow the configured platform, not the host machine"
owner: runtime-engineer
priority: high (MF 3.2J on Solaris downstream)
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0242-platform-line-endings
branch: t0242-platform-line-endings
depends: [T0241]
claims: [runtime LINE SEQUENTIAL writer/reader line endings, COBOPT reading, docs semantic-rules.md (3.2J section)]
evidence: [tasks/T0241-solaris-settings.md Result/Needs]
commits: []
updated: 2026-12-23
---

## Brief

From T0241: two behaviours depend on the machine Cobaltite runs on instead of the rules' `platform`: LINE SEQUENTIAL lines end in CR LF on Windows, and COBOPT is read only on UNIX. Make both follow the configured platform (unix → LF, COBOPT read; windows → CR LF per the MF pages), with the page IDs, tests for both platforms on any host, docs en/zh/ja (drop the "run on Linux" note from the 3.2J section). Check interp, LLVM native and Java.

## Time

## Log

- 2026-12-23 pm: created from T0241 Needs.

## Result

## Notes for others
- 2026-12-23 pm: dispatched (box down; write uncommitted). T0242 and T0243 may both touch crates/cobaltite-runtime/src/files.rs: T0242 only line endings / COBOPT, T0243 only MappingVersion.
