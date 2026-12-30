---
id: T1181
title: Hitachi execution: 9 slices after T1251 (arithmetic, lines, COMP, CALL, BY VALUE, line sequential, ACCEPT/DATE, SORT/MERGE, strings)
short: 日立执行规则：T1251 后的 9 片
state: review
priority: high
size: XL
estimate_h: 20.5
depends: [T0614, T1251]
claims: []
progress: 5
updated: 2026-12-31 07:34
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

- 2026-12-31 07:22 → 07:34 task-investigator (loop 0 study, PM corrections, feasibility return, 12 min)

## Log

- 2026-12-31 07:22 task-investigator: study studies/T1181.md written (95 lines): pages, code places, neighbours, affected, assumptions, 9 slices, 8 decisions. Found: T1251 (open, high, 7 h, rows HIT-070..170, design lines 7-13) overlaps the brief's moved points 3, 4, 5 and slices 3, 5, 10, 11; T1251 must come first; T1181 has no row-id range in row-ids.md (HIT 001-199 are T0614/T1251) — proposed HIT-200..359. Debug binary of 12-30 12:41 predates T0614, so binary probes show the old whole refusal. Remaining size about 17 h after T1251 (22 h if done now).
- 2026-12-31 07:35 feasibility-checker: study RETURNED; assumptions 1 proved, 2/4/6/8 open, 3/7 partly refuted, 5 refuted as stated; T1251 boundary contradicts slices 2/6/7 (HIT-113/114, 121, 154-159); slice 7 pages for CBLDATE/DATE not named; 16.5 h is XL and the task must be dispatched per slice; section 9 Checked of studies/T1181.md.
- 2026-12-31 07:36 feasibility-checker: second check RETURN (small residue): HIT-162 slice 3, HIT-165/166 slice 4, CBLDAY H 223 slice 7a; PM decision Java parity contradicts "or explicit Java refusal" and section 8 closed items still listed; task Brief says slices 3 to 12; assumption 2 open until trial before design.

- 2026-12-31 07:34 task-investigator: study revised after the PM decisions (D1 T1251 boundary, D2 depends [T0614, T1251], D3/D4 silent pages stay "not yet" unregistered with the guide, D6 records stay refused, D7 rows HIT 200-359; sub-ranges from 205) and after the feasibility return (6 points): superseded rows HIT-113/114, 121, 154..159 and T0614 HIT-003..005, 007..009, 010..013, 015 plus NOT_YET run.rs entries named; slice 7 split into 7a ACCEPT/DATE (pages H 219-223, CBLDATE H 222-223) and 7b SORT/MERGE; option table for assumption 5; Java WholeBinary little-endian in slice 3 (java/rules.rs:84, CobolDescription.java:2360); slice 1 raised to 4 h with untried code named; semantics reads five run rules; 9 slices, 20.5 h XL, each its own task after T1251, rows HIT 205-359; task title/size/estimate updated. study 119 lines; resubmitted for study review.

## Where it stands

Committed: none (ledger only). Study: studies/T1181.md (119 lines, revised after feasibility return of 2026-12-31), resubmitted. Next: study review; then slice tasks 1-8 (slice 1 arithmetic first, alone, after T1251). Open for PM: slice tasks, Java COMP, ACCEPT numbers key, options without key, D5 CALL scope, D8 numeric functions. Blocked: nothing.
