---
id: T0659
title: Pro*COBOL - size of OUT and IN OUT binds in a block, the item's or 32767 (text and RAW)
state: running
worktree: ../koopa-rs-t0570-plsql-bind-sizes
branch: t0570-plsql-bind-sizes
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.5
depends: [T0526]
updated: 2026-12-26 15:28
---

## Brief

Text binds (T0551, T0571) and RAW binds (T0526) of a PL/SQL block are declared with 32767 bytes, not the item's size. Inside the block a value longer than the item can then be assigned and read back, where a bind of the item's size may give ORA-06502. The end result is refused if too long, but what the block does in between can differ. No page found yet.

- Take the answers of the probe of T0526 (both sizes) and search the pages (Pro*COBOL chapter on PL/SQL, OCI bind of maximum size, readmes).
- If they differ and no page settles it: a registered point. If the item's size is right: change the binds, run, compiled, Java.

## Time
- 2026-12-29 00:11 → (open) procobol-engineer

## Log

- 2026-12-26 11:16 pm: created from the review of T0526.
- 2026-12-26 15:13 procobol-engineer: procobol-engineer (T0526, Oracle Database Free 23.26.4): answers of the probe a_raw_bind_of_a_block_t0526. A bind of the item's 4 bytes which the block gives 5: RAW is ORA-06502 (raw variable length too long), also when the block replaces the value by one of 4 afterwards; RAW(32767) reads 5 back, no error. Text VARCHAR2(4) with NLS_LANG=JA16SJIS at AL32UTF8: no error, reads 5 (PL/SQL has more room, USQ056). VARCHAR2(8191): reads 5. So the two sizes differ, and the item's size contradicts 'PL/SQL does not raise an exception' (26, 6.1.3.2).
- 2026-12-26 15:28 procobol-engineer: correction to the text part of the line above (VARCHAR2(4) of the probe is 4 characters, so 5 bytes fitted): a text of one byte more than the bind has is ORA-06502 (character string buffer too small) where NLS_LANG is the set of the database (17 bytes into 16, AL32UTF8), as for RAW; with NLS_LANG=JA16SJIS at AL32UTF8 (9 bytes into 8) no error, the block reads 9. Pinned by a_raw_bind_of_a_block_t0526; docs/evidence/sql.md#procobol-raw-bind-of-a-block-t0526.

