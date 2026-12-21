---
id: T0165
title: "MF Strict mode cells: measure the ~770 known MF:nn flagged lines; ✔ only if pinned"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 28
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0165-mf-strict-coverage
branch: t0165-mf-strict-coverage
depends: [T0036]
claims: [crates/cobaltite-parser/tests/diagrams.rs (strict coverage), docs/{,zh/,ja/}compatibility.md Strict mode cells]
evidence: [tasks/T0036-mf-syntax-coverage-cells.md Needs: ~770 known `MF:nn flagged` lines while Strict mode cells for 3.0-12.0 say ✔]
commits: [3365eba88, e5708b2bb]
updated: 2026-12-22 05:01
finished: 2026-12-22 05:01
started: 2026-12-22 04:31
---

## Brief

The Strict mode cells of MF 3.0–12.0 say ✔ although the specs carry about 770 known `MF:nn flagged` lines. Measure strict coverage per version the way T0036 measured syntax (pinned counts in the diagrams test), and set the cells to ✔ only where complete; otherwise ◐ with the measured gap (en/zh/ja). Overlaps T0102/T0103 on diagrams.rs: run before them or coordinate via the ledger.

## Time
- 2026-12-22 04:31 → 04:47 grammar-engineer (16 min)
- 2026-12-22 04:47 → 04:56 reviewer (9 min)
- 2026-12-22 04:59 → 05:02 grammar-engineer (3 min)

## Log

- 2026-12-22 pm: created from T0036 Needs (possible inflated ✔)
- 2026-12-22 04:31 grammar-engineer: started; read T0036 Result and ledger README; worktree on db5ef01b5
- 2026-12-22 04:36 grammar-engineer: 808 known MF:nn flagged lines (75 reasons after resolving "the same") classified: 547 sourced (other page, rule, example, Cumulative Changes of the level), 19 elsewhere (analysis :: and pointers, cd-name), 242 gaps (no page of the level has it). BY REFERENCE left out reclassified sourced: general rule of CALL, HRLHLHPDF804 of 4.0-11.0 ("どの指定もないと、BY REFERENCE 指定があるものと想定される"), reason text extended. Specs marked `flagged (sourced)` / `(elsewhere)`; plain = gap.
- 2026-12-22 04:41 grammar-engineer: diagrams.rs: Exception::Sourced/Elsewhere, Known parse of `(...)` per outcome, struct Strict + MF_STRICT + Book.strict, tally per level once per sentence (3.0 and 4.0 share 19). EC2 diagrams: 19 539/169/74, 20 386/98/72, 21 347/138/44, 22 293/150/36, MF 103/68/9; all levels have gaps, so all ◐.
- 2026-12-22 04:45 grammar-engineer: docs compatibility.md note 4 table + 8 Strict cells ✔→◐ (en/zh/ja), compatibility-notes note-4 and 12.0 section drop ✔ (en/zh/ja), todo.md strict gaps paragraph, diagrams README. EC2: diagrams 9/9 (overview current), manual_pages 2/2, check --workspace --tests 0 warnings. Commit 3365eba88. progress 100 (all brief items done).
- 2026-12-22 04:56 reviewer: VERDICT changes requested (small). OK: code (Known parse, Strict tally once per level per sentence, MF_STRICT compare); counts (test = note 4 en/zh/ja = todo.md = commit msg; arithmetic and % right); Strict cells 3.0-12.0 all ◐ in 3 langs, no Strict ✔ left; spec edits marks-only (62 files identical after stripping the marks); no #[test] stolen. 28 sourced lines spot-checked against reference/micro-focus, 25 hold. Findings: (1) GUID-BAE7479C…@12.0.ebnf:30-33 `05 TYPE TO TN1` MF:19-22 sourced by GUID-40C97453, but that page has only `type MyType`, no TYPE TO, and the spec note says 12.0 adds TYPE TO (ENT) → 4 gaps; (2) HRLHLHPDFC49IMG@12.0.ebnf:9 `SUPPRESS ID8` MF:19: the rule `WHEN なしで指定した identifier-8` is in HRLHLHPDFC0G of 5.0+ only; the 3.0/4.0 pages have no SUPPRESS text → gap at 19 (lines 13/17 at MF:19 doubtful too); (3) GUID-53ED6D97…@3.0.ebnf:12 BY REFERENCE reason NOT extended as Log/commit msg claim, cites no HRLHLHPDF804 (rule verified in 5.0 HRLHLHPDF804: `…のどの指定もないと、BY REFERENCE 指定があるものと想定される`); (4) doubt: diagrams.rs:332 maps 10.0 to `MF`, so level 23 is never measured on its own though note 4 (compatibility.md:122/130) says levels 19 to 24. Fix 1-3, then MF_STRICT + note 4 (en/zh/ja) + todo.md counts.

- 2026-12-22 05:01 grammar-engineer: review fixes: TYPE TO at 19-22 gaps (GUID-40C97453 has only TYPE type-name); C49 SUPPRESS ID8 without WHEN at 19 gap (lines 9, 17; WHEN-less rule only on HRLHLHPDFC0G of 5.0+, checked in reference 3.0/4.0), line 13 (with WHEN) stays sourced with its own reason (SUPPRESS level 18, Cumulative Changes p. 84; before: accepted of GUID-846684AB); BY REFERENCE reason really replaced (script had rejoined the old fields). Note 4 en/zh/ja reworded to measured levels (19-22, MF for 10.0-12.0; 23 not measured apart). EC2: diagrams 9/9, manual_pages 2/2, check 0 warnings. MF_STRICT 19 539/166/77, 20 386/97/73, 21 347/137/45, 22 293/149/37, MF 103/68/9. Commit e5708b2bb.

## Result
- Round 2: e5708b2bb (review fixes, see Log 05:01); counts below superseded: 19 539/166/77, 20 386/97/73, 21 347/137/45, 22 293/149/37, MF 103/68/9.
- 3365eba88 in t0165-mf-strict-coverage (on T0036 db5ef01b5): strict mode of MF levels measured and pinned (MF_STRICT in crates/cobaltite-parser/tests/diagrams.rs; printed "strict mode of Micro Focus <level>").
- Classification of 808 known flagged lines: 547 `flagged (sourced)`, 19 `flagged (elsewhere)`, 242 plain gaps (234 at levels 19+, 8 at partial 16-18). Per level (checks/exceptions/gaps, a sentence once per level): 19 539/169/74, 20 386/98/72, 21 347/138/44, 22 293/150/36, MF (10.0-12.0) 103/68/9.
- Strict mode cells 3.0-12.0: ✔ → ◐ (en/zh/ja), note 4 table; compatibility-notes no longer claims 12.0 ✔. Gaps listed in todo.md (Syntax of Micro Focus): JVM-only managed syntax of 12.0/9.0 at earlier levels, INSPECT OR at 19-20, ADD without TO at 20+, IMPLEMENTS without period, CONTENT in SUPPRESS (IBM), 5.0 drawings at 19, FD STATIC/VOLATILE at 19.
- FLAG checks not counted (dialects of FLAG, not levels); IBM/Fujitsu known flagged lines not classified (no by-level strict there).
- Tests (EC2): -p cobaltite-parser --test diagrams 9/9 (overview_is_current ok, no regeneration), cobaltite-rules manual_pages 2/2, cargo check --workspace --tests 0 warnings.
- diagrams.rs changes for T0102/T0103: Book gained `strict`; Exception gained Sourced, Elsewhere; spec edits that change flagged outcomes must update MF_STRICT and note 4 (en/zh/ja).

## Notes for others
- 2026-12-22 PM: use the rule decided in T0036 Log (2026-12-22 PM): sourced known:/flagged decisions are not gaps; only real gaps keep ◐.
- 2026-12-22 04:47 grammar-engineer → PM/T0102/T0103: T0165 edited 62 spec files under crates/cobaltite-parser/tests/diagrams/mf (T0036 claim, task in review; only `flagged` → `flagged (sourced|elsewhere)` and one reason text) and docs/todo.md (new strict-gaps paragraph; one phrase of the "Strict mode" item in T0102's section). Specs changing flagged outcomes must now update MF_STRICT + compatibility.md note 4 (en/zh/ja).
- 2026-12-22 PM: review 04:56 changes requested (TYPE TO gaps, SUPPRESS level 19, BY REFERENCE reason); PM decision on finding 4: reword note 4 to measured levels, no level-23 measurement. Sent back; T0167 told to merge the new tip.
- 2026-12-22 PM: round 2 e5708b2bb checked against the 04:56 review (TYPE TO gaps, SUPPRESS 9/17 gaps at 19, BY REFERENCE reason cites HRLHLHPDF804 — verified in the file, note 4 wording); ready-to-merge (next batch, with T0167).
