---
id: T1060
title: Pro*COBOL blocks behind a tab missed in IBM and GnuCOBOL
short: 制表符后的 EXEC SQL 可能漏掉
state: review
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t1060-exec-tabs
branch: (detached, on the snapshot of the files tree with t0958.patch)
depends: [T0957]
claims: [crates/cobaltite-cobol (compiler_directives.rs)]
progress: 80
batch: 294
---

## Brief

Found by reading in T0957: exec_after in compiler_directives.rs counts characters, not columns, so an EXEC SQL block behind a tab may be missed where the dialect keeps tabs (IBM, GC). Try it first with a small program; count by columns as procedure_after does; rows and tests for each dialect.

## Cases

design/cases/procobol-lines.tsv, PCL-001 to PCL-012 (in the patch).

## Log

- 09:10 tried with the old main binary: default dialect, IBM and GC ran a block behind a tab without a word (one line, two tabs, split block, INCLUDE); MF refused it with USQ052, but took `EXEC` alone behind a tab with `SQL` on the next line. Corrected by columns; written, only parsed by rustfmt, not compiled.

## Time

- 2026-12-29 09:05 → 09:10 runtime-engineer

## Result

Patch /home/demo/.cobaltite/patches/batch294/t1060.patch, on t0958.patch (tree e61bf2b22 in ../koopa-rs-t1060-exec-tabs). Not compiled, not tested: waits for a machine.

## Notes for others
