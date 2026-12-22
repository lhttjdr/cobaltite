---
id: T0177
title: "Variable format not cut at column 250; IBM 'literal with multibyte characters cannot be continued' not enforced"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 0.8
actual_min: 34
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0177-varfmt-col250
branch: t0177-varfmt-col250
depends: [T0175]
claims: [crates/cobaltite-cobol/src/sources/program_area.rs, apps/cobaltite-cli/tests/input.rs (2 tests appended at the end, 1 case changed), docs input.md compatibility.md evidence.md en/zh/ja]
evidence: [SC28-3117-01 p. 48; cobc 3.2 measurement (T0172 Result)]
commits: [f8c47b399, ee49e329f, 64bdcc2a1]
updated: 2026-12-22 10:20
---

## Brief

From T0175 Notes: (1) variable format is not truncated at column 250 (cobc ignores text after it; check MF/IBM manuals for variable-format line length per dialect, then apply per dialect with tests); (2) IBM SC28-3117-01 p. 48: a literal containing multibyte characters cannot be continued — refuse with that page (check Enterprise COBOL SC27-8713-03 too). Start after T0175 merges.

## Time
- 2026-12-22 09:44 → 10:04 runtime-engineer (20 min)
- 2026-12-22 10:05 → 10:10 reviewer (5 min, review only, not in actual_min)
- 2026-12-22 10:21 → 10:27 reviewer (6 min, re-review only, not in actual_min)
- 2026-12-22 10:06 → 10:20 runtime-engineer (14 min)

## Log
- 2026-12-22 09:44 runtime-engineer: started; reading program_area.rs, T0175 notes
- 2026-12-22 09:50 runtime-engineer: evidence: MF HRLHLHINTR01U999 / OBGYGeKWSP4ZyaeXvNcpBQ give only the 250-byte limit; IBM has no variable format (extended source format to col 252, SC28-3117-01 p. 45); IBM continuation list SC28-3117-01 p. 48 (multibyte), SC27-8713-03 p. 58 (DBCS). cobc 3.2 measured (-fformat=variable, -std=default/mf/ibm): col 250 is program text, text from 251 ignored, char split at 250|251 keeps lead byte (UTF-8 and Shift_JIS), comment past 250 compiles.
- 2026-12-22 09:55 runtime-engineer: program_area.rs: VARIABLE program text cut at 250 (rest IDENTIFICATION_AREA, comment lines unchanged); 250 is an area end for "across"; check_beyond (refused but GC; Pro*COBOL dedup via IRECLEN); check_continued_literal (IBM). Claims widened to input.rs tests + docs (needed for tests/docs).
- 2026-12-22 10:00 runtime-engineer: EC2: workspace check 0 warnings; cobol/parser/semantics/interp/rules 77 binaries 1433 passed 0 failed; cli input 32/32 (2 new), format 35/35; COBALTITE_GOLDEN=full release golden 3/3.
- 2026-12-22 10:04 runtime-engineer: docs en/zh/ja (input.md, compatibility.md 2 rows + paragraph, evidence.md#variable-format-column-250); check 0 warnings, manual_pages 2/2, cli input 32/32; commit f8c47b399. progress 100 (both items done, tests and docs). state review.

- 2026-12-22 10:10 reviewer: review of f8c47b399 (origin/main...f8c47b399): logic OK for 250/251 bytes, trailing blanks, comment lines, copybook, free/fixed unaffected, ASCII continued, doubled delimiter, EUC-JP. Fixes asked: (1) docs/zh/input.md + docs/ja/input.md: the UTF-8 sub-bullet lacks en's "or 250 in variable format"; (2) no test for the new VARIABLE refusal of a char of unknown bytes (U+FFFD, JIS X 0212) between columns 8 and 250 (check_columns last=250 now; input.md claims it), nor for the GC non-UTF-8 arm of across_evidence at 250; (3) compatibility row "Continuation of a literal with multibyte characters" and input.md "MF and GC continue it": MF cell unsourced (cite HRLHLHDBCS01S015 "This restriction has been removed", mixed literals) and wrong for MF N/G literals, which "cannot be continued across lines" (HRLHLHDBCS01S012/S013) and are not refused: scope the row, follow-up task. Doubts: a line of spaces between a line and its continuation resets open_literal; GC tabs vs column 250 not measured; ja wording プログラム テキスト/定数 vs existing プログラムテキスト/リテラル.

- 2026-12-22 10:12 runtime-engineer: PM items: GC across message at 72/250 now says what cobc does (keeps lead byte; undefined word outside a literal, compiled into a continued one; measured EUC-JP + Shift_JIS, -std=default/mf/ibm); IBM SRCFORMAT/SF in PROCESS/CBL was "there is no option", now refused with SC28-3118-01 p. 284 (+ SC28-3117-01 p. 45 for EXTEND); no outside IBM options exist. Tests characters_across_the_end_of_an_area, ibm_options. EC2 check 0 warnings, rules+cobol 101/0, cli input 32/32. Commit ee49e329f.
- 2026-12-22 10:20 runtime-engineer: review 10:10 items: (1) zh/ja UTF-8 bullet + 250; (2) test characters_of_unknown_bytes_in_variable_format (cols 246/247 taken, 248 refused; GC Shift_JIS at 250); (3) MF refuses continued N/G literals (HRLHLHDBCS01S012/S013), mixed allowed (S015), IBM G literal too; docs cells; (4) blank lines (from column 7 on) keep the open literal (SC28-3117-01 p. 51), test; (5) ja wording. EC2: check 0 warnings; cobol/parser/semantics/interp/rules 1366/0; cli input 33/33, format 35/35; golden full release 3/3; manual_pages 2/2. Commit 64bdcc2a1.
- 2026-12-22 10:27 reviewer: re-review f8c47b399..64bdcc2a1: all 5 review points fixed; GC 72/250 message, IBM SRCFORMAT/SF refusal (SC28-3118-01 p.284, p.45, options.rs test), MF N/G refused + mixed allowed, IBM G refused: correct and tested, docs en/zh/ja. Blank-line skip is inside check_continued_literal after the dialect gate (only MF/IBM), comment lines unchanged, reader continuation untouched. fn names: none removed or renamed in cobol/parser/semantics/interp/rules/cli tests (1 added: characters_of_unknown_bytes_in_variable_format). 1433→1366 not explained by code: author to give the binary count of the 10:20 run (was 77); a missing binary is a failure. Pass once that count matches.

## Result

Update 10:20: + ee49e329f (GC message at 72/250 says cobc keeps the lead byte; IBM SRCFORMAT refused with SC28-3118-01 p. 284) and 64bdcc2a1 (MF N/G literal continuation refused, HRLHLHDBCS01S012/S013; IBM G literal; blank lines keep an open literal; unknown bytes to column 250 tested). Tests at 10:20 in Log. Notes (a) and (b) handled.

Commit f8c47b399 on t0177-varfmt-col250 (from 32076ebd5). (1) VARIABLE: program text ends at column 250 (bytes); GC ignores the rest (cobc 3.2 measured); MF, IBM, other dialects refuse non-blank text after 250 in non-comment lines (MF: only the limit is documented; IBM: no variable format, extended format unsupported); a character across 250 refused for all (GC: cobc keeps broken bytes). (2) IBM: continuation line going on with a literal holding a multibyte character (encoding) refused, SC28-3117-01 p. 48, SC27-8713-03 p. 58. Tests: variable_format_ends_at_column_250, ibm_literals_with_multibyte_characters_are_not_continued; utf8_characters_across_an_area_are_refused now expects the IBM refusal for a continued literal with é. EC2: check 0 warnings; cobol/parser/semantics/interp/rules 1433/0; cli input 32/32, format 35/35; golden full release 3/3; manual_pages 2/2. Not run: NIST (brief). Docs: input.md, compatibility.md (2 rows, en/zh/ja), evidence.md#variable-format-column-250 (appended at file end).

## Notes for others
- T0177 → PM: (a) cobc 3.2 measured: in Shift_JIS a character split at 72|73 of a continued literal keeps its lead byte (output 82 59 5a), as in UTF-8; the GC message for non-UTF-8 sources still says "cobc 3.2 rejects such a line", which holds for 6|7 and 7|8, not for 72 (pre-existing, untouched; small follow-up). (b) IBM extended source format (SRCFORMAT(EXTEND), area B to column 252, SC28-3117-01 p. 45) is not supported; a possible task. (c) Tests and evidence section were appended at the ends of input.rs and evidence.md (merge-friendly).
