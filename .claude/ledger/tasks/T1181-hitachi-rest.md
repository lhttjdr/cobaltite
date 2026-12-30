---
id: T1181
title: Hitachi execution: slices 3 to 12 (device names, COMP, signed DISPLAY, line sequential, CALL, BY VALUE, ACCEPT, SORT, other files, strings)
short: 日立执行规则：其余 10 片
state: review
priority: high
size: L
estimate_h: 17
depends: [T0614, T1251]
claims: []
progress: 100
updated: 2026-12-31 07:35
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


## Time

- 2026-12-31 07:22 → 07:45 task-investigator (loop 0 study and PM corrections, 23 min)

## Log

- 2026-12-31 07:35 task-investigator: study studies/T1181.md written (95 lines): pages, code places, neighbours, affected, assumptions, 9 slices, 8 decisions. Found: T1251 (open, high, 7 h, rows HIT-070..170, design lines 7-13) overlaps the brief's moved points 3, 4, 5 and slices 3, 5, 10, 11; T1251 must come first; T1181 has no row-id range in row-ids.md (HIT 001-199 are T0614/T1251) — proposed HIT-200..359. Debug binary of 12-30 12:41 predates T0614, so binary probes show the old whole refusal. Remaining size about 17 h after T1251 (22 h if done now).

## Where it stands

Committed: none (ledger only). Study: studies/T1181.md (97 lines), updated for PM decisions D1-D4, D6, D7. Next: study review, then feasibility-checker. Open: D5 (CALL scope) and D8 (numeric functions) for the PM; row conflict HIT 200-204 (T1257 vs T1181). Blocked: nothing.
