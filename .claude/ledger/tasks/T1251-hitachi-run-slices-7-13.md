---
id: T1251
title: "Hitachi: commits 7 to 13 of T0614 (file keys, display, HITACHI executes)"
short: "日立执行规则：其余提交（7–13）"
state: open
priority: high
size: L
estimate_h: 7
depends: [T0614]
claims: []
progress: 0
updated: 2026-12-30 16:01
---

## Brief

Order: commit 8 (files.variable-contents = not-used) before 7. Passed design of T0614. Gap to close: with binary-byte-order = big-endian HITACHI runs BINARY-LONG with the lowest byte first without a word: the key must hold for every binary item or the program is refused, as the page says. Java refuses DISPLAY of signed items even where URR070 is accepted: correct or tell. Details in tasks/T0614.
- NOT <> could run as a logical NOT: 3021-3-605-60 p. 455 does not list <> among the operators whose NOT can be read in two ways (T0614).
- Row ids: HIT-070 to 170 are of this task, 171 to 199 of T0614 (confirmed by the PM).
- PM 2026-12-30: `run` tells Hitachi debugging lines too (they are comments there, the clause is only a note): a warning as in check; row with T1213 (design/debugging-lines.md).
