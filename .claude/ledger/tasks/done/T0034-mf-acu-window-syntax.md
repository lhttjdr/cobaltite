---
id: T0034
title: "MF PREPROCESS\"window1\": source checks; ACU window characters"
owner: grammar-engineer
state: merged
priority: medium
size: S
estimate_h: 1.5
actual_min: 32
progress: 100
started: 2026-12-23 13:48
finished: 2026-12-23 15:05
worktree: ../koopa-rs-t0034-mf-window1-checks
branch: t0034-mf-window1-checks
depends: []
claims:
  - crates/cobaltite-cobol/**
  - crates/cobaltite-grammars/**
evidence: [BKUIUIWNSYS004 (VC 11.0), uiwnsy (SE 4.0 SP2), ACUCOBOL-GT 8.1.3 Reference Manual 6-148 6-149 6-151 6-155 6-158, Appendices H-58]
commits: [fabe45b36, b87975b2e, 91f31065e]
updated: 2026-12-23 15:05
---

## Brief

todo.md "Syntax of Micro Focus": check when the source is read that statements and EXIT PROGRAM are each alone on a line, fixed format, no COPY REPLACING or REPLACE, ANS85 (BKUIUIWNSYS004). Search other ACUCOBOL-GT manuals (manual-researcher) for the characters of BOXED, SHADOW, DISPLAY LINE/BOX and window colours.

## Time
- 2026-12-23 13:48 → 14:08 grammar-engineer (20 min)
- 2026-12-23 14:13 → 14:20 grammar-engineer (review fixes, 7 min)
- 2026-12-23 15:00 → 15:05 grammar-engineer (diagrams red, 5 min)

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-23 13:48 grammar-engineer: started in worktree koopa-rs-t0034-mf-window1-checks
- 2026-12-23 13:52 grammar-engineer: limits read in BKUIUIWNSYS004 (VC 11.0 ja) and uiwnsy (SE 4.0 SP2): alone on a line, no continued literal on those lines, fixed format only, no COPY REPLACING/REPLACE, ANS85 implied; column 73 nothing more in fixed format
- 2026-12-23 13:56 grammar-engineer: ACU 8.1.3 Reference Manual: BOXED = terminal line-drawing set else hyphens/vertical bars (6-148), DISPLAY LINE/BOX best mode (6-155, 6-158), SHADOW by SHADOW-STYLE config (6-151); colours of window = defaults for later statements, REVERSED affects all (6-148/149). Downloaded Appendices 8.1.3 (DOS_BOX_CHARS H-58) and UI Programming 8.1.3 (nothing); User's Guide (SCREEN 4.4.2) not in Wayback list
- 2026-12-23 14:00 grammar-engineer: new crates/cobaltite-grammars/src/window1.rs, called from Dialect::check (+ window1_ans85 over the directives in order); tests in crates/cobaltite-parser/tests/dialects.rs (unclaimed by others); first run 3 failures: test line past col 72, continued literal is several STRING tokens (fixed: per alphanumericLiteral node), DISPLAY kind by first word; rerun dialects 136/136
- 2026-12-23 14:06 grammar-engineer: EC2: cargo check --workspace --tests 0 warnings; golden full cobol85 510/510, cobol85_pp 459/459, 0 differ; nist (sampled) 5/5; -p cobaltite-semantics -p cobaltite-interp -p cobaltite-grammars 62 binaries 1250 passed 0 failed; rules manual_pages 3/3
- 2026-12-23 14:07 grammar-engineer: commit fabe45b36 in t0034-mf-window1-checks; target/tmp and release removed on EC2

## Result
- Diagrams fix (91f31065e, merge of main 1f379949a): diagrams_of_micro_focus was red (473 free-format window sentences hit the fixed-format check); harness now uses Dialect::without_layout_checks; window1 checks unchanged elsewhere. -p cobaltite-parser all 19 binaries 335/335, golden full green, check 0 warnings.
- Review round (b87975b2e): column 73 reported literally (any non-blank from column 73 on, sequence numbers too); COPY REPLACING/REPLACE found without preprocessing too; limits checked when window1 held at any point; outside window1+NOANS85 on the first word; tests _column_73_, _set_at_any_point_, _replacing_without_preprocessing_, _ans85_from_outside_; compatibility.md en/zh/ja updated. Tests: check 0 warnings, dialects 140/140, manual_pages 3/3, golden full 510/510 + 459/459.
- Commit fabe45b36 in branch t0034-mf-window1-checks (from main 589a9d66b).
- Strict mode checks the limits of BKUIUIWNSYS004 (uiwnsy of SE 4.0 SP2) with PREPROCESS"window1": DISPLAY WINDOW/BOX/LINE, CLOSE WINDOW, EXIT PROGRAM each alone on its lines (may span lines; period allowed); no alphanumeric literal continued over the end of their lines; fixed format only (free/variable reported once); no COPY REPLACING, no REPLACE; ANS85 not unset (NOANS85 or DIALECT"OSVS", on the directive after which both hold). Column 73: nothing to check in fixed format (identification area).
- Code: new crates/cobaltite-grammars/src/window1.rs; Dialect::check and new Dialect::window1_ans85 in dialects.rs; lib.rs.
- Tests (crates/cobaltite-parser/tests/dialects.rs): micro_focus_window1_statements_alone_bkuiuiwnsys004, _no_continued_literals_, _fixed_format_only_, _no_replacing_and_ans85_; micro_focus_has_the_window_syntax_with_window1 now in fixed format (long statements split over lines).
- Tests run on EC2: dialects 136/136; cargo check --workspace --tests 0 warnings; COBALTITE_GOLDEN=full golden cobol85 510/510 + cobol85_pp 459/459, 0 differ (no expectation changed); nist sampled 5/5; semantics+interp+grammars 62 binaries, 1250 passed, 0 failed; rules manual_pages 3/3.
- ACU search: characters of BOXED/SHADOW/DISPLAY LINE/BOX stay refused (terminal line-drawing set, DOS_BOX_CHARS, SHADOW-STYLE of ACU's runtime); colours of a window are told by ACU 8.1.3 pp. 6-148/6-149 (defaults for later statements, REVERSED for all) -> left as an open todo item (interp work). Record: docs/evidence.md#acu-window-characters (en/zh/ja); reference/acucobol/acucobol-gt-8.1.3-appendices.pdf added (README row, SHA256SUMS line; file placed in the main checkout's reference/).
- Docs: compatibility.md (en/zh/ja) screen of Micro Focus: limits list replaces "Not checked yet", refusal bullets cite the ACU findings; todo.md item rewritten to the open colour work; version tables unchanged (no support cell changes; window syntax row stays ◐). No diagram specs changed, no overview regeneration needed.
- Not tested in full: NIST only sampled (no COBALTITE_GOLDEN=full on nist), as briefed for task runs.

## Notes for others
- 2026-12-23 13:47 pm: dispatched from main 589a9d66b (parallelism raised; box has 128 vCPU, load ~10).
- 2026-12-23 14:08 grammar-engineer: progress 100 (all four limits + ACU search done, tests green); state review. Note: T0035 also claims crates/cobaltite-grammars/**; this commit touches dialects.rs (Dialect::check, new window1_ans85), lib.rs, new window1.rs, and crates/cobaltite-parser/tests/dialects.rs (window1 tests). Follow-up for PM: execute window colours per ACU 8.1.3 6-148/6-149 (interp, todo.md).
- 2026-12-23 14:09 pm: verified fabe45b36 (trailer, clean); to rules-reviewer. Follow-up T0330 (window colours in the interpreter).
- 2026-12-23 14:13 pm: review: 2 findings (moved test lost its valid assertion; REPLACE/COPY REPLACING unseen without preprocessing) and 3 doubts. PM decision on column 73: check it literally (non-blank from column 73 reported under window1, BKUIUIWNSYS004). Sent back with doubts 4 and 5 as tests/fixes.
- 2026-12-23 14:13 grammar-engineer: review fixes 1-5 from PM started
- 2026-12-23 14:18 grammar-engineer: review fixes: column 73 literal (IDENTIFICATION_AREA non-blank), replacing() walks tree + apart deduped, window1 held at any point (window1_directives), outside-directive objection put on first word (first run showed it on leading blanks), `with` asserts valid; first run 2 failures (test control had CLOSE WINDOW without window1; objection on blanks) fixed
- 2026-12-23 14:20 grammar-engineer: EC2: check --workspace --tests 0 warnings; parser dialects 140/140; manual_pages 3/3; golden full cobol85 510/510, cobol85_pp 459/459, 0 differ. Commit b87975b2e. State review.
- 2026-12-23 14:20 pm: b87975b2e verified; review fixes done (targeted); ready-to-merge.
- 2026-12-23 15:00 pm: dropped from batch 228: parser --test diagrams diagrams_of_micro_focus 473 failures (free-format window specs vs fixed-format check). Sent back; T0330 and T0321 (built on it) wait for the fix.
- 2026-12-23 15:00 grammar-engineer: PM: diagrams_of_micro_focus red (473, free-format window specs); fixing
- 2026-12-23 15:05 grammar-engineer: merged main 1f379949a (conflicts SHA256SUMS, evidence.md en/zh/ja: both kept); diagram harness parses with new Dialect::without_layout_checks (layout limits only; REPLACING/REPLACE/ANS85 still checked); test _without_layout_checks_; EC2: check 0 warnings, -p cobaltite-parser 19/19 binaries 335 passed 0 failed, golden full 510/510 + 459/459 0 differ. Commit 91f31065e. State review.
- 2026-12-23 15:05 pm: 91f31065e verified (all parser binaries green, golden full); ready-to-merge for batch 230 with T0330.
- 2026-12-23 15:47 pm: merged in batch 230 (main 56b187d37, pushed).
