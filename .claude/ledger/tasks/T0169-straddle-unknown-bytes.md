---
id: T0169
title: "Source columns: refuse a character across 6-8 / 72-73 outside EXEC SQL and characters of unknown byte count (MF/IBM/GC); tests for variable format, copybook, SQL INCLUDE"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 85
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0169-straddle-bytes
branch: t0169-straddle-bytes
depends: [T0157]
claims: [crates/cobaltite-cobol/src/{util,program_area}.rs, crates/cobaltite-parser/src/parser.rs and crates/cobaltite-backend/src/parser.rs (reporting ProgramArea problems), apps/cobaltite-cli/tests/input.rs (new tests), docs/{,zh/,ja/}{input,compatibility,evidence}.md encoding paragraphs]
evidence: [tasks/T0157-euc-kana-count-bytes.md Log 04:42 review findings 1-3, 5]
commits: []
updated: 2026-12-22
---

## Brief

From the T0157 review: (1) a multi-byte character across column 72/73 or 6-8 outside EXEC SQL is silently put in the earlier area (util.rs:172, program_area.rs extract) — refuse it (or find what the manuals say) with a test; (2) characters with unknown byte count (EUC-JP JIS X 0212, U+FFFD) fall back to display width for MF/IBM/GC (util.rs:156-163) — refuse; (3) tests for variable format, byte columns in a copybook and in SQL INCLUDE, a display-width dialect end to end; (5) UTF-16 --encoding: byte_encoding returns Some but counts neither bytes nor docs (util.rs:147) — decide and test. Also list in docs which GC -std values were measured (reviewer measured cobol85, cobol2002, cobol2014, rm, mvs, bs2000, xopen, ibm-strict, mf-strict, rm-strict: all bytes). Golden full at merge.

## Time
- 2026-12-22 05:07 → (open) runtime-engineer

## Log

- 2026-12-22 pm: created from the T0157 review

- 2026-12-22 05:22 runtime-engineer: started (worktree at 0f708df39 = main 5e2c3fcc1 + ledger commit). Evidence: GC measured (cobc 3.2, -std=default/mf/ibm, local MSYS2): EUC テ split at 72/73 in program text -> cobc error ('X is not defined' / 'continuation character expected'); split at 6/7 -> 'invalid indicator at column 7'; in a comment line at 72/73 -> compiles and runs; -fformat=variable counts bytes too (EUC ｱｱｱ* is a comment line, Shift_JIS not). IBM 6.4 LR SC27-8713-03 p. 58 (Continuation lines): DBCS words and literals with DBCS characters cannot be continued; no page on a character split at 72. MF: HRLHLHDBCS01S015, OC 4.1 prnals (editor only); SOURCE-ENCODING UTF16 (GUID-8D8BB85B) silent on columns. Design: ProgramArea::problems() reported like SourceCharacters problems (error and not executed when executing, else warning): (1) non-blank char across 6|7, 7|8, 72|73 (72 not in comment lines), any dialect; (2) char of unknown byte count before the last area end in a byte dialect; (5) UTF-16 + fixed/variable in a byte dialect refused. Claims extended (both parser.rs for reporting, input.rs tests, docs encoding paragraphs; no running task claims them). Progress 15% (evidence done; code, tests, docs open).

- 2026-12-22 05:29 runtime-engineer: code: ProgramArea::problems/check_columns, util::is_utf16, both parser.rs report them like SourceCharacters problems; tests input.rs byte_columns_in_copybooks_includes_and_variable_format, characters_across_the_end_of_an_area, characters_of_unknown_bytes_in_the_areas, fixed_format_in_utf_16, util utf_16_of_either_byte_order. EC2: check --workspace --tests 0 warnings; -p cobaltite-cobol ok; cli --test input 25/25 (after fixes: COPY/SQL INCLUDE need -I ., RM has no run rules so RM is checked by layout). Progress 55% (code+tests done; wider tests, docs open).

- 2026-12-22 05:35 runtime-engineer: EC2: -p semantics/interp/parser/backend/grammars 70 result lines, 1 failed: parser issues github_30_full_width_characters (Koopa issue 30: U+3000 across 7|8 now gives the straddle warning). Changed that test to expect exactly that warning on the two straddling lines and nothing else (parse still valid, no errors, nothing skipped). Golden full --release 3/3 ok. check 0 warnings; manual_pages 2/2. Docs en/zh/ja: input.md (GC -std list, copybooks/INCLUDE/variable, the three refusals), compatibility.md row, evidence.md#characters-across-the-end-of-an-area. Progress 85%; running -p cobaltite-cli/lsp/backend.

## Result

## Notes for others
