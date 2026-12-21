---
id: T0165
title: "MF Strict mode cells: measure the ~770 known MF:nn flagged lines; ✔ only if pinned"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 16
progress: 100
state: review
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0165-mf-strict-coverage
branch: t0165-mf-strict-coverage
depends: [T0036]
claims: [crates/cobaltite-parser/tests/diagrams.rs (strict coverage), docs/{,zh/,ja/}compatibility.md Strict mode cells]
evidence: [tasks/T0036-mf-syntax-coverage-cells.md Needs: ~770 known `MF:nn flagged` lines while Strict mode cells for 3.0-12.0 say ✔]
commits: [3365eba88]
updated: 2026-12-22 04:46
finished: 2026-12-22 04:46
started: 2026-12-22 04:31
---

## Brief

The Strict mode cells of MF 3.0–12.0 say ✔ although the specs carry about 770 known `MF:nn flagged` lines. Measure strict coverage per version the way T0036 measured syntax (pinned counts in the diagrams test), and set the cells to ✔ only where complete; otherwise ◐ with the measured gap (en/zh/ja). Overlaps T0102/T0103 on diagrams.rs: run before them or coordinate via the ledger.

## Time
- 2026-12-22 04:31 → 04:47 grammar-engineer (16 min)
- 2026-12-22 04:47 → (open) reviewer

## Log

- 2026-12-22 pm: created from T0036 Needs (possible inflated ✔)
- 2026-12-22 04:31 grammar-engineer: started; read T0036 Result and ledger README; worktree on db5ef01b5
- 2026-12-22 04:36 grammar-engineer: 808 known MF:nn flagged lines (75 reasons after resolving "the same") classified: 547 sourced (other page, rule, example, Cumulative Changes of the level), 19 elsewhere (analysis :: and pointers, cd-name), 242 gaps (no page of the level has it). BY REFERENCE left out reclassified sourced: general rule of CALL, HRLHLHPDF804 of 4.0-11.0 ("どの指定もないと、BY REFERENCE 指定があるものと想定される"), reason text extended. Specs marked `flagged (sourced)` / `(elsewhere)`; plain = gap.
- 2026-12-22 04:41 grammar-engineer: diagrams.rs: Exception::Sourced/Elsewhere, Known parse of `(...)` per outcome, struct Strict + MF_STRICT + Book.strict, tally per level once per sentence (3.0 and 4.0 share 19). EC2 diagrams: 19 539/169/74, 20 386/98/72, 21 347/138/44, 22 293/150/36, MF 103/68/9; all levels have gaps, so all ◐.
- 2026-12-22 04:45 grammar-engineer: docs compatibility.md note 4 table + 8 Strict cells ✔→◐ (en/zh/ja), compatibility-notes note-4 and 12.0 section drop ✔ (en/zh/ja), todo.md strict gaps paragraph, diagrams README. EC2: diagrams 9/9 (overview current), manual_pages 2/2, check --workspace --tests 0 warnings. Commit 3365eba88. progress 100 (all brief items done).

## Result
- 3365eba88 in t0165-mf-strict-coverage (on T0036 db5ef01b5): strict mode of MF levels measured and pinned (MF_STRICT in crates/cobaltite-parser/tests/diagrams.rs; printed "strict mode of Micro Focus <level>").
- Classification of 808 known flagged lines: 547 `flagged (sourced)`, 19 `flagged (elsewhere)`, 242 plain gaps (234 at levels 19+, 8 at partial 16-18). Per level (checks/exceptions/gaps, a sentence once per level): 19 539/169/74, 20 386/98/72, 21 347/138/44, 22 293/150/36, MF (10.0-12.0) 103/68/9.
- Strict mode cells 3.0-12.0: ✔ → ◐ (en/zh/ja), note 4 table; compatibility-notes no longer claims 12.0 ✔. Gaps listed in todo.md (Syntax of Micro Focus): JVM-only managed syntax of 12.0/9.0 at earlier levels, INSPECT OR at 19-20, ADD without TO at 20+, IMPLEMENTS without period, CONTENT in SUPPRESS (IBM), 5.0 drawings at 19, FD STATIC/VOLATILE at 19.
- FLAG checks not counted (dialects of FLAG, not levels); IBM/Fujitsu known flagged lines not classified (no by-level strict there).
- Tests (EC2): -p cobaltite-parser --test diagrams 9/9 (overview_is_current ok, no regeneration), cobaltite-rules manual_pages 2/2, cargo check --workspace --tests 0 warnings.
- diagrams.rs changes for T0102/T0103: Book gained `strict`; Exception gained Sourced, Elsewhere; spec edits that change flagged outcomes must update MF_STRICT and note 4 (en/zh/ja).

## Notes for others
- 2026-12-22 PM: use the rule decided in T0036 Log (2026-12-22 PM): sourced known:/flagged decisions are not gaps; only real gaps keep ◐.
- 2026-12-22 04:47 grammar-engineer → PM/T0102/T0103: T0165 edited 62 spec files under crates/cobaltite-parser/tests/diagrams/mf (T0036 claim, task in review; only `flagged` → `flagged (sourced|elsewhere)` and one reason text) and docs/todo.md (new strict-gaps paragraph; one phrase of the "Strict mode" item in T0102's section). Specs changing flagged outcomes must now update MF_STRICT + compatibility.md note 4 (en/zh/ja).
