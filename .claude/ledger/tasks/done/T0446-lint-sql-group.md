---
id: T0446
title: "Lint rule of group SQL (SQL0nn, lint.sql.<name>, source Oracle) from todo Pro*COBOL item 41"
owner: procobol-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 18
progress: 100
started: 2026-12-25 08:08
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0446-lint-sql-group
branch: t0446-lint-sql-group
depends: []
claims: [crates/cobaltite-lint/** (SQL group only)]
commits: [a0df966d7, 2984702b9]
finished: 2026-12-25 08:29
updated: 2026-12-25 08:29
---

## Brief

From docs/todo.md (section Pro*COBOL, item 41 (first)). Linter is goal 1 (docs/ai/ai-loop.md); ruff-like code, never reused; config/--rule/suppression by code, name or prefix; tests citing the Oracle page.

## Time
- 2026-12-25 08:08 → 2026-12-25 08:18 procobol-engineer (10 min)
- 2026-12-25 08:22 → 2026-12-25 08:29 procobol-engineer (8 min)

## Log

- 2026-12-25 pm: created from todo items without a task (user: 必须做).

- 2026-12-25 08:18 procobol-engineer: tree tokens do hold the identification area (Tag::IDENTIFICATION_AREA, FIXED), so no source text needed; rule matches them to execSQLStatement lines by resource+line.
- 2026-12-25 08:18 procobol-engineer: SQL008 lint.sql.identification-area (Oracle, info) in rules/sql.rs + RULES; test sql_identification_area_by_programmers_guide_805_page_3_2 (renamed from 8_0_5_3_2); docs lint.md + procobol-options.md en/zh/ja; todo item removed.
- 2026-12-25 08:18 procobol-engineer: EC2 -p cobaltite-lint 12/12 binaries ok (sql 5/5), check --workspace --tests 0 warnings, rules manual_pages 3/3, cli --test lint 11/11. Commit a0df966d7. progress 100 (all brief steps).

- 2026-12-25 08:29 procobol-engineer: review fixes (4 items) in 2984702b9: zh/ja anchors #comp5-与-format / #comp5-と-format; severity loop asserts exact [(7,73,want),(10,73,want)]; docs say the parser warns when END-EXEC itself passes col 72 (ProgramArea::cut_lines); EXEC ORACLE covered (execTextDataStatement ORACLE, and one-line directive whose rest of line is one COMMENT token: text from col 73 shown, place at the directive) with test sql_identification_area_of_exec_oracle_by_programmers_guide_805_page_3_2; message now says "identification area" (optional doubt). Citation is Programmer's Guide 8.0.5 page 3-2; tests renamed 805_page_3_2.
- 2026-12-25 08:29 procobol-engineer: EC2 -p cobaltite-lint 12/12 binaries ok (sql 6/6), check --workspace --tests 0 warnings, cli --test lint 11/11.

## Result

Commit a0df966d7 on t0446-lint-sql-group. New rule SQL008 `lint.sql.identification-area`, source Oracle, default info: non-blank text in columns 73+ of program-text lines of EXEC SQL blocks in fixed format (FORMAT=ANSI), one finding a line at col 73; notes when the text before reaches col 72 (word may be cut). Comment lines of a block and lines outside blocks excluded. Basis Pro*COBOL Programmer's Guide 8.0.5, 3-2. Tests: cobaltite-lint all pass, check 0 warnings, manual_pages, cli lint. Docs: docs/{,zh/,ja/}using/lint.md, using/input/procobol-options.md; todo item removed. Compatibility table unchanged (lint only, no support change). Not run: Oracle suites (not touched).

Review fixes in 2984702b9: EXEC ORACLE covered (statement and one-line directive), exact severity asserts, zh/ja anchors, END-EXEC parser warning stated in docs, message names the identification area. Tests: cobaltite-lint 12/12 binaries, check 0 warnings, cli lint 11/11.

## Notes for others
- 2026-12-25 08:18 pm: verified a0df966d7; default info accepted (columns 73+ often hold sequence numbers); review dispatched.
- 2026-12-25 08:22 pm: review must-fix (2) + should-fix (2) sent back to author.
- 2026-12-25 08:41 pm: review passed; ready-to-merge.
- 2026-12-25 10:00 pm: merged in batch 252 (main c5c3ee058).
