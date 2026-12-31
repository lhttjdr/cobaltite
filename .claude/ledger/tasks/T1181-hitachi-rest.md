---
id: T1181
title: Hitachi execution: 9 slices after T1251 (arithmetic, lines, COMP, CALL, BY VALUE, line sequential, ACCEPT/DATE, SORT/MERGE, strings)
short: 日立执行规则：T1251 后的 9 片
state: blocked
wait_reason: "第 1 部分已完成，其余 9 部分还没立项"
priority: high
size: XL
estimate_h: 20.5
sprint: 306
depends: [T0614, T1251]
claims: []
progress: 5
updated: 2026-12-31 13:05
kind: code
phases: [study, design, code, unit]
---

## Brief

9 slices of studies/T1181.md section 7 after T1251 (design lines 7-13, rows HIT-070..170): 1 arithmetic (first and alone), 2 lines/LINAGE and SAMENDIO/SAMAADV, 3 binary/COMP with new Java little-endian WholeBinary, 4 CALL/CANCEL/names, 5 BY VALUE/pointers, 6 LINE SEQUENTIAL, 7a ACCEPT/DATE (CBLDATE, CBLDAY), 7b SORT/MERGE going on with FILE STATUS, 8 strings/functions/ODO. 20.5 h, XL; each slice becomes its own task when given out; rows HIT 205-359 (row-ids.md:240). T1251 lands first (depends [T0614, T1251]).
PM decisions (2026-12-31): where the Hitachi pages are silent the refusal stays "not yet" (unregistered, the guide tells), rows with pages where they settle; Java COMP parity (little-endian WholeBinary), not refusal; `-NumAccept` and options without a key stay without one and what depends on them is refused not yet; relative/indexed/variable records stay refused; D5/D8 pages only.

## Moved here from T0614 (2026-12-30, studies/T0614.md, sections 2, 3 and 6)

Moved from T0614 (kept as record; mapped to T1251 and the slices of studies/T1181.md section 7):

1. Arithmetic, about 2 h: a new value of `run.arithmetic` by tables 5-2 to 5-4 (H 87, 88): `**` with a literal has I1 x L and D1 x L digits; a factor 1 adds none; refused by name: an exponent which is no literal from 1 to 30, a divisor with P left of the point. Programs `feas/a1.cbl`, `r2/lit1.cbl`, `divp.cbl`, `pw.cbl`, `pf.cbl`.
2. Lines, about 1.5 h: ADVANCING, POSITIONING, LINAGE with X'0D' after the record (H 137, a picture; 214); nothing assumed without ADVANCING (H 199, 954; X 459 against it).
3. `stdin`, `stdout`, `stderr` as files (H 125, 127, 129), about 0.5 h.
4. `CBLD_<name>` with SAMENDIO and SAMAADV (H 183, 184, 954), about 0.5 h.
5. With the slice for SORT: a missing file with FILE STATUS goes on (H 131, 247); after a USE procedure too.


## Time

- 2026-12-31 07:22 → 07:51 task-investigator (loop 0 study, PM corrections, two feasibility returns, pool trial, 29 min)

## Log

- 2026-12-31 07:22 task-investigator: study studies/T1181.md written (95 lines): pages, code places, neighbours, affected, assumptions, 9 slices, 8 decisions. Found: T1251 (open, high, 7 h, rows HIT-070..170, design lines 7-13) overlaps the brief's moved points 3, 4, 5 and slices 3, 5, 10, 11; T1251 must come first; T1181 has no row-id range in row-ids.md (HIT 001-199 are T0614/T1251) — proposed HIT-200..359. Debug binary of 12-30 12:41 predates T0614, so binary probes show the old whole refusal. Remaining size about 17 h after T1251 (22 h if done now).
- 2026-12-31 07:35 feasibility-checker: study RETURNED; assumptions 1 proved, 2/4/6/8 open, 3/7 partly refuted, 5 refuted as stated; T1251 boundary contradicts slices 2/6/7 (HIT-113/114, 121, 154-159); slice 7 pages for CBLDATE/DATE not named; 16.5 h is XL and the task must be dispatched per slice; section 9 Checked of studies/T1181.md.
- 2026-12-31 07:36 feasibility-checker: second check RETURN (small residue): HIT-162 slice 3, HIT-165/166 slice 4, CBLDAY H 223 slice 7a; PM decision Java parity contradicts "or explicit Java refusal" and section 8 closed items still listed; task Brief says slices 3 to 12; assumption 2 open until trial before design.

- 2026-12-31 07:34 task-investigator: study revised after the PM decisions (D1 T1251 boundary, D2 depends [T0614, T1251], D3/D4 silent pages stay "not yet" unregistered with the guide, D6 records stay refused, D7 rows HIT 200-359; sub-ranges from 205) and after the feasibility return (6 points): superseded rows HIT-113/114, 121, 154..159 and T0614 HIT-003..005, 007..009, 010..013, 015 plus NOT_YET run.rs entries named; slice 7 split into 7a ACCEPT/DATE (pages H 219-223, CBLDATE H 222-223) and 7b SORT/MERGE; option table for assumption 5; Java WholeBinary little-endian in slice 3 (java/rules.rs:84, CobolDescription.java:2360); slice 1 raised to 4 h with untried code named; semantics reads five run rules; 9 slices, 20.5 h XL, each its own task after T1251, rows HIT 205-359; task title/size/estimate updated. study 119 lines; resubmitted for study review.

- 2026-12-31 07:48 task-investigator: second check residues fixed: HIT-162 added to slice 3 supersedes, HIT-165/166 to slice 4, HIT-090 clarified (stays "Runs", not superseded, rechecked with CBLDAY rows); CBLDAY H 223 named in section 2 and slice 7a; PM decisions rewritten in section 8 (all closed: per-slice tasks, slice 1 alone first; Java COMP parity, no refusal option; -NumAccept and options without key refused not yet; D5/D8 pages only); task Brief updated. Trial run in pool i-07b1f5893076ae67f (scratch patch reverted, worktree clean, nothing committed; log ~/.cobaltite/scratch-moved/T1181/trial.log): new run.arithmetic="hitachi" accepted; unit test shape_hitachi_trial passes (table 5-2 chain Form{4,0} vs generic {5,0}); lit1 GT GT (H 87); a1 A5 105101005, B7 107213535 (H 88); pw AN 105000000 (H 89). Assumption 2 proved for chain+literal; divisor P, 0**0/negative and division literal remain design rows for slice 1. Study 129 lines (101 non-empty); resubmitted for study review.

- 2026-12-31 07:51 task-investigator: third check residue fixed: trial re-run with full output in ~/.cobaltite/scratch-moved/T1181/trial.log (76 lines, 15,864 bytes): header/machine, test name operands::trial_hitachi::shape_hitachi_trial ... ok, RUN A (default, URR070 refusal for a1/pw; lit1 GT GT) and RUN B (URR070=unguaranteed: a1 A5 105101005 B7 107213535, lit1 GT GT, pw AN 105000000); scratch patch reverted, t1181 worktree clean, nothing committed. Trial record added to studies/T1181.md section 9. Resubmitted for study review.

## Where it stands

Committed: none (ledger only; t1181 worktree clean). Study: studies/T1181.md (third check residue fixed, full trial log recorded in section 9), resubmitted. Next: study review; then T1251, then slice tasks (slice 1 arithmetic alone first). Open: none for the PM on this study. Blocked: nothing.
- 2026-12-31 07:53 feasibility-checker: PASS: full trial log verified (shape_hitachi_trial ok; RUN B a1 A5 105101005/B7 107213535, lit1 GT GT, pw AN 105000000 then division by zero; RUN A stops at URR070); residues fixed; selfcheck/T1181-points.md P1-P12 written; slice 1 4 h alone after T1251.
- 2026-12-31 13:05 pm: wake.py: umbrella; slice T1251 passed and in next; remaining 9 slices: PM to create tasks.
