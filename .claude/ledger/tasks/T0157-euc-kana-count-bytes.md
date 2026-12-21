---
id: T0157
title: EUC half-width katakana counts bytes (drop the T0123 refusal; check the MF fixed-format reader)
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 24
progress: 100
state: ready-to-merge
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0157-euc-kana-bytes
branch: t0157-euc-kana-bytes
depends: [T0123, T0154]
claims: [crates/cobaltite-cobol/src/{util,program_area}.rs (source columns by bytes of --encoding), crates/cobaltite-rules/src/oracle.rs EUC refusal, crates/cobaltite-grammars/src/{pro_cobol,dialects,tokens}.rs, crates/cobaltite-parser/src/{tokens.rs,preprocessing/copy_include.rs,preprocessing/sql_include.rs} (columns_for), crates/cobaltite-backend/src/parser.rs (column_rule call), apps/cobaltite-cli/tests/input.rs, docs/{,zh/,ja/}{input,evidence,compatibility}.md]
evidence: [docs/evidence.md#euc-halfwidth-kana-columns (T0154, commit e00aea2d7, branch t0154-euc-kana): MF HRCDRHCDIRCH (FLAGEUC message 1092), HRLHLHINTR01U999, glossary HRLHLHGLOS01: a column is a byte; Pro*COBOL indirect evidence also bytes]
commits: [5a1525ad3, 3a9e7784a]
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
- 2026-12-22 04:16 → 04:35 procobol-engineer (19 min)
- 2026-12-22 04:35 → 04:42 reviewer (7 min, review only)

## Log
- 2026-12-22 03:45 procobol-engineer: started; reading worktree
- 2026-12-22 03:47 procobol-engineer: merged e00aea2d7 (T0154 evidence) as 5a1525ad3 (merge only, no code).
- 2026-12-22 03:48 procobol-engineer: finding: the MF fixed-format reader does NOT count bytes. ProgramArea (cobaltite-cobol/src/sources/program_area.rs) and LineSplitter positions use cobaltite-cobol/src/util.rs column_after / char_width_in_columns (Koopa display width: half-width kana 1, full width 2). So EUC half-width kana (2 bytes, 1 column) and Shift_JIS § ¨ ° ± ´ ¶ × ÷ (2 bytes, 1 column) differ from bytes. The fix at the source is in cobaltite-cobol (the reader under every dialect): the merge then needs golden full + -p cobaltite-semantics -p cobaltite-interp.
- 2026-12-22 03:50 procobol-engineer: PM asked to wrap up. Uncommitted, untested edit left in the worktree (crates/cobaltite-cobol/src/util.rs): byte_encoding() (source_encoding if not UTF-8), source_columns(c, enc) (bytes via cobaltite_core::util::encoded_length, Koopa width when unknown), width_in_source_columns, char_index_for_source_column; column_after takes an encoding; column_rule captures byte_encoding(); unit test source_columns_count_bytes_of_the_encoding. It does NOT compile yet: program_area.rs calls column_after with 4 args. Progress 25% (brief step 2 started, steps 1, 3, 4 open). No EC2 used.
- 2026-12-22 04:16 procobol-engineer: resumed; first per-dialect column evidence (IBM glossary, GC by cobc)
- 2026-12-22 04:20 procobol-engineer: dialect check: IBM 6.4 LR SC27-8713-03 glossary p. 809 "column: A byte position ... reference format line" -> bytes. GC: cobc 3.2 -std=default/mf/ibm, SJIS line 'B' at cols 68-70 shows "AB", EUC same line shows "A" -> bytes. Fujitsu 12.2 LR (reference format by "character position", bytes only said for data) and ACU 8.1.3 silent; ILE/RM/HITACHI/TANDEM/ISO not searched -> keep Koopa width. Progress 40%.
- 2026-12-22 04:30 procobol-engineer: claims extended (no running task claims them): crates/cobaltite-grammars/src/{dialects,tokens}.rs, crates/cobaltite-parser/src/{tokens.rs,preprocessing/copy_include.rs,preprocessing/sql_include.rs} (columns_for gets the dialect), crates/cobaltite-backend/src/parser.rs (one call), docs/{,zh/,ja/}{evidence,compatibility}.md. Design: Dialect::counts_bytes() = MF|IBM|GC or pro_cobol set; ProgramArea::with_byte_columns (set in Dialect::with_comments) and column_rule(.., bytes). oracle.rs: in non-UTF-8 Cobaltite's column = bytes, so only "across an area end" stays refused (new message), EUC kana refusal gone. Tests: input.rs fixed_format_columns_count_bytes_of_the_encoding (MF/IBM/GC SJIS "AB\nC", EUC "A\nC"), pro_cobol_columns_of_euc_and_shift_jis; dialects.rs columns_count_bytes_by_dialect. First EC2 run: cobol/rules/grammars green, input 20/21 (FUJITSU cannot run: no run rules -> replaced by unit test). Docs en/zh/ja input.md, compatibility.md, evidence.md. Progress 70%.
- 2026-12-22 04:33 procobol-engineer: EC2 final: check --workspace --tests 0 warnings; -p cobaltite-cobol/rules/grammars/parser all ok; cli --test input 21/21; -p semantics/interp 68 result lines, 0 failed; COBALTITE_GOLDEN=full --release golden 3/3; rules manual_pages 2/2 (cited_pages_are_tested ok). Committed 3a9e7784a. target/tmp and release removed, ec2.md line removed. State review.
- 2026-12-22 04:42 reviewer: verdict PASS with follow-ups for 3a9e7784a (no blocking bug). UTF-8 untouched (byte_encoding only for non-UTF-8), tabs unchanged, copybooks/SQL INCLUDE share the one global encoding and the dialect rule, JSON positions use position_in_line (characters) so unaffected. cobc 3.2 measured also with -std=cobol85/2002/2014/rm/mvs/bs2000/xopen/ibm-strict/mf-strict/rm-strict: all bytes (SJIS AB|C, EUC A|C). Follow-ups: (1) a multi-byte char across 72/73 or 6-8 outside EXEC SQL is silently kept in the earlier area (program_area.rs char_index_for_source_column), now also for EUC kana and SJIS §, no refusal/remark/test; (2) util.rs source_columns falls back to Koopa width when bytes unknown (EUC JIS X 0212 3-byte, U+FFFD): silent wrong columns for MF/IBM/GC outside literals; (3) no test for variable format, copybook or SQL INCLUDE byte columns; (4) docs/formatter.md:92 (en/zh/ja) still says columns are counted as the compiler counts, now false (T0168); (5) UTF-16 --encoding: neither bytes nor stated.

## Result

Done (3a9e7784a on t0157-euc-kana-bytes, on top of 5a1525ad3):
- Per dialect: MF bytes (HRCDRHCDIRCH, HRLHLHINTR01U999); IBM bytes (Enterprise COBOL 6.4 LR SC27-8713-03 glossary p. 809); GC bytes (cobc 3.2 measured, -std=default/mf/ibm); Pro*COBOL bytes (user decision). ILE, ACU, RM, FUJITSU, HITACHI, TANDEM, ISO: not found / not searched -> keep Koopa display width (recorded in evidence.md#euc-halfwidth-kana-columns).
- Reader: Dialect::counts_bytes(); ProgramArea::with_byte_columns (from Dialect::with_comments); column_rule(tab_length, tab_stops, bytes) for LineSplitter positions (parser columns_for gets the dialect, copybooks and SQL INCLUDE too; backend parser). util.rs byte_encoding / source_columns / width_in_source_columns / char_index_for_source_column.
- oracle.rs: in non-UTF-8 Cobaltite's column = bytes; EUC half-width refusal (T0123) gone; a character across an area end of a block stays refused with a new message; the dead bytes-IRECLEN branch merged.
- Tests: input.rs fixed_format_columns_count_bytes_of_the_encoding, pro_cobol_columns_of_euc_and_shift_jis; dialects.rs columns_count_bytes_by_dialect; util.rs source_columns_count_bytes_of_the_encoding; updated input_line_problems_by_counting and input_lines_by_the_columns_of_cobaltite.
- Docs en/zh/ja: input.md (encoding section, Pro*COBOL COMP5/FORMAT bullets), compatibility.md (Pro*COBOL line, MF DBCS characters), evidence.md (other dialects).
Open: the formatter (apps/cobaltite-cli/src/format.rs) and the LSP (apps/cobaltite-lsp/src/text.rs offset_at treats a column as one character; already off for full-width under Koopa width) do not use byte columns; ILE/RM/HITACHI/TANDEM/ISO manuals not searched; Fujitsu/ACU silent. Merge needs golden full (done on the branch) and semantics/interp (done).

## Notes for others
- 2026-12-22 PM: handed back at wrap-up, 25%. Re-estimated 2 h: the MF reader counts display width (cobaltite-cobol util.rs column_after), fix is in the reader of every dialect -> merge needs golden full + semantics/interp. Claims extended to pro_cobol.rs test (approved). Next round first check what IBM/GC say (IBM 6.4 glossary: column = byte; GC by cobc measurement) so the reader change is right for each dialect, not only MF. Formatter display width stays open. Uncommitted util.rs edit (does not compile) is in the worktree.
- 2026-12-22 PM: new round dispatched (EC2 restart approved by the user).
- 2026-12-22 PM: review PASS with follow-ups (04:42); ready-to-merge (core change: golden full at merge). Findings 1-3,5 -> T0169; finding 4 (formatter.md:92) -> T0168.
