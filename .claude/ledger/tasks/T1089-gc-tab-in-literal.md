---
id: T1089
title: GnuCOBOL: a tab in an ordinary literal is kept, cobc 3.2 pads it
short: GC：普通字面量里的制表符应补空格
state: ready-to-merge
priority: medium
size: S
estimate_h: 1
actual_min: 37
commits: [632f64092, 71003ab04, 1ec8cc133]
owner: grammar-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1070-t1089
branch: t1070-t1089
depends: [T1060]
claims: [crates/cobaltite-cobol]
progress: 100
batch: 302
---

## Brief

VALUE "A<TAB>B" gives X"41202042" in cobc 3.2 (tab stops of 8, --tab-length); we keep x"09". Measure the other places too (comments do not matter), correct in the reader for GC, rows, tests in three ways.

## Log
- 2026-12-30 13:10 task-investigator: study: true in main. The padding is there and gives what cobc gives; only the condition of Pro*COBOL is in the way. 1 h, points written. studies/T1089.md.

- 2026-12-30 14:00 HAND-OVER 632f64092 in t1070-t1089, base f31079017. precheck of 864cc53db: all steps ok but the_table_has_the_cases (words of three rows); corrected, and the order of the rows after it; that and the changed tests are green on 632f64092 (122 passed), which differs from 864cc53db only in design/cases/move-arithmetic.tsv and the title of NUM-716. Golden full 0 differ (510, 459 files), semantics and interp green, results: 0 of 48093 programs changed. three_ways::no_other_program_of_the_tests_has_text_before_it is red in main too (T1177).
- 2026-12-30 14:29 HAND-OVER after return 1, 71003ab04 in t1070-t1089. 1 (P11): EXEC blocks with a tab behind the first text of a line stay as written, GC and MF, FML-142, FML-143. 2 (P12): RM/COBOL and Hitachi make spaces by their manuals as ACUCOBOL-GT does: SRL-022 to 024 are defects, not corrected here; NetCOBOL keeps the tab; X3.23-1985 and IBM: nothing found; docs/evidence/README.md#tabs-in-a-source. 3: header of gc_tabs.rs. precheck of 71003ab04 against 632f64092: ok, 0 of 48093 results changed.
- 2026-12-30 22:47 java-engineer: full run of batch 302 red in unit_test::every_jvm_is_started_without_a_performance_file because gc_tabs.rs started javac and java without -XX:-UsePerfData; fixed in 1ec8cc133. On the pool: unit_test test green (1 passed), gc_tabs 9 passed.

## Time
- 2026-12-30 13:11 → 2026-12-30 14:00 java-engineer (25 min, half of a session shared with the other of T1070 and T1089)
- 2026-12-30 14:10 → 2026-12-30 14:29 java-engineer (10 min, half of a shared session, return 1)
- 2026-12-30 22:44 → 2026-12-30 22:47 java-engineer (2 min, half of a session shared with T1089)

## Result
A tab in a source of GC is spaces up to its stop, in literals too, by --tab-length or --tab-stops, with and without Pro*COBOL; the formatter tells the lines of the literals in which it writes spaces, for GC and MF (it changed MF literals without a word). Rows SRL-010 to 021, FML-017; guide, formatter, compatibility (en, zh, ja).

## Notes for others
- 2026-12-30 14:14 pm: the five crates whole on 632f64092 (crates.log): green, as the unit review asked; so unit passed (ae371b27aaa2fec2b), to be recorded after the code.
- One case for `format --renumber` on an EXEC block with a tab (from the unit review of T1089): with the integration cases of batch 302.
