---
id: T1022
title: Micro Focus library: byte-stream files
short: MF 库例程：字节流文件
state: review
priority: high
size: S
estimate_h: 6
owner: runtime-engineer
worktree:
branch:
depends: [T1020]
claims: [crates/cobaltite-runtime, crates/cobaltite-java]
progress: 20
batch: 294
---

## Brief

CBL_CREATE_FILE, CBL_OPEN_FILE, CBL_READ_FILE, CBL_WRITE_FILE, CBL_CLOSE_FILE, CBL_FLUSH_FILE, with file handles, offsets, flags, deny modes and return codes of the pages; the restriction of --input and the folder rules of run hold here too. Research, case table, then run, compiled and Java; data flow; compatibility tables.

## Log

## Time

## Result

## Notes for others

- 2026-12-29 (manual-researcher): cases ready in `design/cases/mf-library-byte-streams.tsv` (45, 17 unsettled), page `design/mf-library-byte-streams.md`, evidence `#mf-library-byte-streams`; commit 3d366d563 in `t0997-mf-research`. To decide: a read at or over the end of the file (the example of the manual does it for its last block), and access-mode 2 of CBL_CREATE_FILE (page: must be 0; its example passes 2).

### Decisions (PM, 2026-12-29)

- CBL_CREATE_FILE: access-mode 0 (page) and 2 (example of the same page) run, others are refused.
- A read over the end runs, as the example of the vendor does it: the bytes there are given, and RETURN-CODE is marked as not known: a look at it is a registered point, refused by default.
- A read that begins at or behind the end: the same mark, the buffer is left.
