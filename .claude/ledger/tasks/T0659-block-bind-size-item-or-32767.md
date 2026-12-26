---
id: T0659
title: Pro*COBOL - size of OUT and IN OUT binds in a block, the item's or 32767 (text and RAW)
state: planned
priority: medium
owner: procobol-engineer
size: S
estimate_h: 0.5
depends: [T0526]
---

## Brief

Text binds (T0551, T0571) and RAW binds (T0526) of a PL/SQL block are declared with 32767 bytes, not the item's size. Inside the block a value longer than the item can then be assigned and read back, where a bind of the item's size may give ORA-06502. The end result is refused if too long, but what the block does in between can differ. No page found yet.

- Take the answers of the probe of T0526 (both sizes) and search the pages (Pro*COBOL chapter on PL/SQL, OCI bind of maximum size, readmes).
- If they differ and no page settles it: a registered point. If the item's size is right: change the binds, run, compiled, Java.

## Log

- 2026-12-26 11:16 pm: created from the review of T0526.
