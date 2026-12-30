---
id: T0683
title: Micro Focus - cblproto.cpy (piece H)
short: cblproto.cpy
state: planned
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.5
depends: [T0679]
batch: 301
---

## Brief

Piece H, not sized yet: programs that COPY cblproto.cpy. Look first at what may be shipped (licence) and what the pages list.

Evidence, files and page IDs: tasks/T0657-mf-program-prototypes-callconv.md, Result. Points P1 to P8 are registered with a code and tested where they occur. Docs in three languages.

## Log

- 2026-12-26 12:42 pm: created from the split of T0657.

## Notes for others

- 2026-12-29 11:23 manual-researcher: research done, no code. Rows MLF-120 to 139 in `design/cases/rules-to-code.tsv`, types in `design/rules-to-code.md`, evidence `micro-focus.md#mf-cblproto-copybook`, commit ecfaad248 on t0997-mf-research. Neither the files of Micro Focus nor those of GCC may be shipped; an own copybook is written from the pages (22 elementary types, 21 groups). Defect seen on the way with the debug build of 2026-12-29 00:53: COPY "cblproto.cpy" before a program without preprocessing gives "1:8: not supported:  is not a program" (MLF-122), and check misreads the PROGRAM-ID behind it (MLF-123). Size: M, not S.
