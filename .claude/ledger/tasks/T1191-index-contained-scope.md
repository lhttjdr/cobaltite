---
id: T1191
title: "Index: find and export follow the scope of contained programs"
short: "索引：把够不到的内含程序记成已知调用"
state: review
priority: high
size: S
estimate_h: 2.5
depends: []
claims: []
batch: 304
branch: t1191-index
progress: 70
updated: 2026-12-30 21:15
---

## Brief

studies/found-2026-12-30.md section 2, No. 5, with G7 (section 4).

## Time

- 2026-12-30 18:12 → 2026-12-30 18:25 task-investigator (T1187 and T1191 in one session, 13 min in all)
- 2026-12-30 18:26 → 2026-12-30 18:48 feasibility-checker and design (T1187 and T1191 in one session)
- 2026-12-30 18:54 → 2026-12-30 19:08 design, return 1 (T1187 and T1191 in one session)
- 2026-12-30 19:10 → 2026-12-30 20:15 engineer, code
- 2026-12-30 20:15 → 2026-12-30 21:15 engineer, code, return 1 (with waits for the local queue)

## Log

- 2026-12-30 18:25: study in studies/T1191.md; `known` is right as documented, `found`, external.csv and find path are wrong; semantics already has the answer (calls::within); 2 slices, 2.5 h against 2; draft of the points.
- 2026-12-30 18:48: study checked (section 9) and passed; design in 9ba84f44b (t1187-graph): index.md, cases/index.tsv, 30 rows; found: a new column makes export refuse the folder of an earlier version (Made::Shape).
- 2026-12-30 18:56: return answered in 216a11914: P16 (two whole first rows), P17 (IDX-035 to 037), P18 (IDX-033, 034 and a limit), P19 (values; GnuCOBOL does not find a contained program in other letters: IDX-032). Submitted again.
- 2026-12-30 19:45: code, tests, docs written, staged in koopa-rs-t1191-index (branch t1191-index from batch303-try 5c24400ea, design cherry-picked), nothing committed. calls.rs: only Call::step (public), Local::found, within. No FORMAT or FORM raised. Rows added beyond the design: IDX-038 (find copybooks A/B), 039 (class around a method), 040 to 042 (limits), 043 (separate program in the file of the CALL), 044 (find path with OUTER/INNER twice). New guide page docs/using/contained-calls.md.
- One pool command: `/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh any /home/demo/Workspaces/koopa-rs-t1191-index "$(cat ~/.cobaltite/scratch-moved/T1191/pool.sh)"` (tests of the rows, tsc of the desktop, time of export for IDX-030).
- 2026-12-30 20:15: cargo check on this machine: semantics, api, backend, project and lsp showed no error or warning before the time limit; cobaltite-cli (lib and tests) not finished, second run did not get a place in 30 minutes and was stopped. Docs tests green before the last two rows of the guide table and IDX-043, 044. Handed over for the code review, state staged and not run.
- 2026-12-30 20:37: design corrected for P20 to P22 (index.md, IDX-045 to 057; 050 to 052 without a test, 057 a defect "not yet"). The premise of P21 was wrong: the entry in headers has the space too, so entry_name drops it and check and the graph change. Docs tests green. Trials and model: selfcheck/T1191-logs/design-trials-3.log, rule-against-rows.log.
- 2026-12-30 21:15: return 1 answered (P20 to P22, B1 to B3, C1 to C4); graph FORMAT 28; `find callers A/B` finds a program named so (IDX-042). Compiles in the pool without a warning, docs 11/11, submitted. The tests wait for the review.
- 2026-12-30 21:21: PAUSED (user's wish). Code review round 2 passed; cargo check of 7 crates clean, docs 11/11.
  - Uncommitted: the whole diff is staged in /home/demo/Workspaces/koopa-rs-t1191-index on f17d741d8 (tree f1845ec1946f). No commit of mine. No stash left.
  - Running in the pool: the unit test, command in ~/.cobaltite/scratch-moved/T1191/pool.sh, log ~/.cobaltite/scratch-moved/T1191/unit-1.log (its last line is `exit <code>` when it ended). Not read to the end; if that line is missing and no run goes on, run it again.
  - Next: read the log (FAILED, panicked, error:, Skipped; gui_texts must not skip); the two times of time.sh at its end (before, after) are the figure of IDX-030: put it into the row and set its state; correct what is red.
  - Then: copy the green log to selfcheck/T1191-logs/unit.log, commit (trailer Claude Opus 5.6), precheck.sh with base f17d741d8, gate.py submit T1191 unit.
  - At the merge: FORMAT 28 is one number for the batch; old_base_format_is_refused keeps one sentence with the reasons of all tasks.
