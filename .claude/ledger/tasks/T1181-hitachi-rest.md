---
id: T1181
title: Hitachi execution: slices 3 to 12 (device names, COMP, signed DISPLAY, line sequential, CALL, BY VALUE, ACCEPT, SORT, other files, strings)
short: 日立执行规则：其余 10 片
state: open
priority: high
size: L
estimate_h: 17
depends: [T0614]
claims: []
progress: 0
updated: 2026-12-30 13:10
---

## Brief

Slices 3 to 12 of studies/T0614.md with its section 8. Order: 3, 4, 5 first. Each slice becomes its own task when it is given out.

## Moved here from T0614 (2026-12-30, studies/T0614.md, sections 2, 3 and 6)

In this order, before slices 3 to 12:

1. Arithmetic, about 2 h: a new value of `run.arithmetic` by tables 5-2 to 5-4 (H 87, 88): `**` with a literal has I1 x L and D1 x L digits; a factor 1 adds none; refused by name: an exponent which is no literal from 1 to 30, a divisor with P left of the point. Programs `feas/a1.cbl`, `r2/lit1.cbl`, `divp.cbl`, `pw.cbl`, `pf.cbl`.
2. Lines, about 1.5 h: ADVANCING, POSITIONING, LINAGE with X'0D' after the record (H 137, a picture; 214); nothing assumed without ADVANCING (H 199, 954; X 459 against it).
3. `stdin`, `stdout`, `stderr` as files (H 125, 127, 129), about 0.5 h.
4. `CBLD_<name>` with SAMENDIO and SAMAADV (H 183, 184, 954), about 0.5 h.
5. With the slice for SORT: a missing file with FILE STATUS goes on (H 131, 247); after a USE procedure too.
