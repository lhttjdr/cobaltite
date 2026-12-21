---
id: T0157
title: EUC half-width katakana counts bytes (drop the T0123 refusal; check the MF fixed-format reader)
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 5
progress: 25
state: blocked back
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0157-euc-kana-bytes
branch: t0157-euc-kana-bytes
depends: [T0123, T0154]
claims: [crates/cobaltite-cobol/src/{util,program_area}.rs (source columns by bytes of --encoding), crates/cobaltite-rules/src/oracle.rs EUC refusal, crates/cobaltite-grammars/src/pro_cobol.rs refusal test, apps/cobaltite-cli/tests/input.rs, docs/{,zh/,ja/}input.md]
evidence: [docs/evidence.md#euc-halfwidth-kana-columns (T0154, commit e00aea2d7, branch t0154-euc-kana): MF HRCDRHCDIRCH (FLAGEUC message 1092), HRLHLHINTR01U999, glossary HRLHLHGLOS01: a column is a byte; Pro*COBOL indirect evidence also bytes]
commits: [5a1525ad3 (merge of T0154 e00aea2d7 only)]
updated: 2026-12-22
---

## Brief

T0154 found that Micro Focus columns count bytes and Pro*COBOL's indirect evidence agrees, so an EUC half-width katakana (2 bytes) takes 2 columns: byte count and area count never differ. User decision (count bytes of --encoding) applies.

1. Drop the EUC half-width katakana refusal added in T0123 (8203f8dd7; oracle.rs, `moved` / area check) and count its bytes like any other character.
2. Check that the MF fixed-format reader counts bytes of `--encoding` for columns 7/8/72/73; if not, fix it at the source (that may touch grammars/core: say so, merge then needs golden full).
3. Tests naming HRCDRHCDIRCH and HRLHLHINTR01U999: an EUC line whose half-width katakana pushes text past byte 72, so that text is ignored as columns 73–80; the same line in Shift_JIS stays in area B. Both for Pro*COBOL and an MF fixed-format source.
4. Docs en/zh/ja: input.md sentence on EUC half-width kana; cite docs/evidence.md#euc-halfwidth-kana-columns (merge T0154's e00aea2d7 into this branch first, so the anchor exists).

Done: related tests green on EC2, check --tests 0 warnings, committed, state review.

## Time

- pm 2026-12-22: 5 min (brief)
- 2026-12-22 03:45 → 03:50 procobol-engineer (5 min)

## Log
- 2026-12-22 03:45 procobol-engineer: started; reading worktree
- 2026-12-22 03:47 procobol-engineer: merged e00aea2d7 (T0154 evidence) as 5a1525ad3 (merge only, no code).
- 2026-12-22 03:48 procobol-engineer: finding: the MF fixed-format reader does NOT count bytes. ProgramArea (cobaltite-cobol/src/sources/program_area.rs) and LineSplitter positions use cobaltite-cobol/src/util.rs column_after / char_width_in_columns (Koopa display width: half-width kana 1, full width 2). So EUC half-width kana (2 bytes, 1 column) and Shift_JIS § ¨ ° ± ´ ¶ × ÷ (2 bytes, 1 column) differ from bytes. The fix at the source is in cobaltite-cobol (the reader under every dialect): the merge then needs golden full + -p cobaltite-semantics -p cobaltite-interp.
- 2026-12-22 03:50 procobol-engineer: PM asked to wrap up. Uncommitted, untested edit left in the worktree (crates/cobaltite-cobol/src/util.rs): byte_encoding() (source_encoding if not UTF-8), source_columns(c, enc) (bytes via cobaltite_core::util::encoded_length, Koopa width when unknown), width_in_source_columns, char_index_for_source_column; column_after takes an encoding; column_rule captures byte_encoding(); unit test source_columns_count_bytes_of_the_encoding. It does NOT compile yet: program_area.rs calls column_after with 4 args. Progress 25% (brief step 2 started, steps 1, 3, 4 open). No EC2 used.

## Result

Handed back unfinished (wrap-up of the round). Committed: only 5a1525ad3 (merge of T0154). Remaining plan:
1. program_area.rs: field `encoding: Option<String>` = util::byte_encoding() in new(); advance() passes it; the cheap_tabs paths use width_in_source_columns / char_index_for_source_column.
2. oracle.rs input_line_problems: for non-UTF-8 drop `one(column, byte)` (the area check keeps only a character across an area end by bytes); new message without "as Cobaltite reads"; update input_line_problems_by_counting (EUC kana case now empty) and the assertion in cobaltite-grammars/src/pro_cobol.rs input_lines_by_the_columns_of_cobaltite (the '§' "moved" case still refused as across 72/73, message text changes).
3. input.rs tests: Pro*COBOL `EXEC SQL DELETE FROM T WHERE NAME =` pad 50, 'ｱｱｱｱｱｱ', "OR X=2" at SJIS columns 67-72 (EUC 73-78, dropped); MF: `MOVE 'ｱｱｱｱｱｱ' TO K` pad 55, `DISPLAY 'A'` cols 56-66, `'B'` cols 68-70, next line `DISPLAY 'C'.` → SJIS "AB\nC\n", EUC "A\nC\n". Name HRCDRHCDIRCH, HRLHLHINTR01U999.
4. input.md en/zh/ja paragraph at "Columns, IRECLEN and ORECLEN count bytes" and the encoding section: the reader counts bytes of a non-UTF-8 --encoding for MF and Pro*COBOL; cite evidence.md#euc-halfwidth-kana-columns. Open point to state: the formatter (apps/cobaltite-cli/src/format.rs) still uses display width.
Remaining estimate: about 1 h active plus one EC2 run (cobol, rules, grammars, cli input, check), then golden full at merge.

## Notes for others
- 2026-12-22 PM: handed back at wrap-up, 25%. Re-estimated 2 h: the MF reader counts display width (cobaltite-cobol util.rs column_after), fix is in the reader of every dialect -> merge needs golden full + semantics/interp. Claims extended to pro_cobol.rs test (approved). Next round first check what IBM/GC say (IBM 6.4 glossary: column = byte; GC by cobc measurement) so the reader change is right for each dialect, not only MF. Formatter display width stays open. Uncommitted util.rs edit (does not compile) is in the worktree.
