---
id: T0168
title: "Formatter and LSP count source columns like the reader (bytes of --encoding where the dialect says so)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1
actual_min: 26
progress: 100
state: ready-to-merge
worktree: koopa-rs-t0168-format-lsp-bytes
branch: t0168-format-lsp-bytes
depends: [T0157]
claims: [apps/cobaltite-cli/src/format.rs, apps/cobaltite-lsp/src/text.rs offset_at]
evidence: [tasks/T0157-euc-kana-count-bytes.md Result: Dialect::counts_bytes for MF, IBM, GC, Pro*COBOL; formatter and LSP still count display width/characters]
commits: [dfd8005b0, d987d4013]
updated: 2026-12-22
---

## Brief

After T0157 the reader counts bytes of a non-UTF-8 --encoding for MF/IBM/GC/Pro*COBOL. The formatter (format.rs) and LSP offset_at (text.rs) still count display width or characters, so they can place text in another area than the reader. Use the same column function (Dialect::counts_bytes); tests with EUC half-width kana and Shift_JIS § × near columns 7/8/72; docs en/zh/ja where they describe columns.

## Time

- 2026-12-22 05:07 → 05:21 runtime-engineer (14 min)
- 2026-12-22 05:22 → 05:25 reviewer (3 min)
- 2026-12-22 05:26 → 05:35 runtime-engineer (9 min)

## Log

- 2026-12-22 pm: created from T0157 Open
- 2026-12-22 05:13 runtime-engineer: finding: LSP Place.column is position_in_line (characters; backend convert.rs location/message, index.rs), so offset_at counting characters is right; it gets a doc and an end-to-end test (server.rs definitions_after_euc_half_width_katakana_are_at_the_name) instead of a change. Formatter: width_in_columns -> width_in_source_columns(enc) where dialect counts_bytes (byte_encoding), format_bytes_with sets the thread reading encoding to its encoding (ReadingEncoding guard). Tests in apps/cobaltite-cli/tests/format.rs (EUC kana and Shift_JIS section and times signs at cols 7/72, MF/IBM/GC, control without dialect). Docs formatter.md + input.md en/zh/ja. Claims used beyond the brief: the two test files and docs (formatter.md, input.md line), no running task claims them.

- 2026-12-22 05:21 runtime-engineer: EC2: cli --test format 32/32, cli --test format_corpus 1 passed 1 ignored, -p cobaltite-lsp 2+13 passed, rules manual_pages 2/2, check --locked --workspace --tests 0 warnings. First run of the new format tests failed on a wrong input (line already past 72 by bytes); input fixed to start at column 8. Committed dfd8005b0. Progress 100 (code, tests, docs done).

- 2026-12-22 05:25 reviewer: review of dfd8005b0, verdict PASS with 3 small fixes, no wrong result found. Checked: token columns used by layout (Position::column) come from the LineSplitter column_rule (tokens.rs columns_for -> column_rule(..., counts_bytes) with the thread's byte_encoding) and ProgramArea::with_byte_columns, both built per parse inside the ReadingEncoding guard, so reader, token columns and layout widths count in the same encoding; guard drops on `?` and on unwind. LSP: backend places are position_in_line (characters: convert.rs:89/467, semantics.rs:271), offset_at counts chars, Text::position converts to UTF-16 (non-BMP right, unit test counts_utf_16_and_all_line_ends); no LSP change needed. Docs en/zh/ja agree, CJK spacing ok, pages cited in tests. Fix list: (1) formatter.md claims bytes "with Pro*COBOL" but no formatter test uses Pro*COBOL; the one case where it differs from the plain dialect (ILE + Pro*COBOL counts bytes, ILE alone does not; dialects.rs:3747) is untested: add ILE+Pro*COBOL (bytes) and ILE alone (Koopa widths) to the two format tests. (2) ReadingEncoding::drop restores source_encoding() of before, which may be the process value: the thread then stays pinned and ignores a later set_source_encoding; harmless now (only caller is the one-shot CLI, main.rs:1484/1492), but save/restore the thread-local value only (needs a thread getter in cobaltite-core) or state the limitation in the code. (3) ReadingEncoding::set silently goes on when set_thread_source_encoding fails (unknown label): the reader then uses the process encoding while decode_bytes_with fell back to UTF-8; refuse (Refusal::NotEncoded) instead. Doubts: free-format --width is now measured in bytes too for MF/IBM/GC in EUC/SJIS, formatter.md speaks only of margins 7/72; no project-mode test (session.formatting, per-file encoding) with a byte-counting character, though that is the path the guard newly fixes.

- 2026-12-22 05:30 runtime-engineer: fix round (review 05:25): (1) format tests also MF+Pro*COBOL and ILE+Pro*COBOL (bytes) and ILE alone (Koopa); (2) cobaltite-core thread_source_encoding(); ReadingEncoding saves/restores only the thread value; new test binary apps/cobaltite-cli/tests/format_encoding.rs (later set_source_encoding takes effect; thread value kept); (3) unknown encoding refused with NotEncoded, guard set before decoding (test an_unknown_encoding_is_refused). Doubts: formatter.md --width counted in bytes where the dialect counts bytes (en/zh/ja); project test the_command_with_a_project_counts_bytes_of_each_file (override per file: EUC-JP kana, Shift_JIS section/times). EC2: format 34/34, format_encoding 1/1, core lib 25/25, workspace check 0 warnings; golden full + lsp/semantics/interp running.

- 2026-12-22 05:35 runtime-engineer: golden full (release) 3/3 ok; -p cobaltite-lsp -p cobaltite-semantics -p cobaltite-interp 46 binaries, 967 passed, 0 failed. Committed d987d4013. Progress 100.

## Result

Done (dfd8005b0 on t0168-format-lsp-bytes):
- format.rs: layout counts with width_in_source_columns(enc), enc = byte_encoding() where Dialect::counts_bytes, else Koopa width; reflow, raw_spaced, lay_out_sentence get enc; format_bytes_with reads with its own encoding on the thread (ReadingEncoding guard, restored after).
- LSP: no code change needed. Place.column from the backend is position_in_line (characters), which offset_at counts; doc added; end-to-end test definitions_after_euc_half_width_katakana_are_at_the_name (server.rs).
- Tests: format.rs columns_are_bytes_of_euc_half_width_katakana_where_the_dialect_counts_bytes, columns_are_bytes_of_shift_jis_section_and_times_where_the_dialect_counts_bytes (MF, IBM, GC; control without dialect and in UTF-8), naming HRCDRHCDIRCH, HRLHLHINTR01U999, SC27-8713-03 p. 809, cobc 3.2.
- Docs en/zh/ja: formatter.md (encodings and widths, the line from the T0157 review), input.md (formatter line). compatibility.md unchanged: no dialect support changed.
Fix round (d987d4013): Pro*COBOL (MF+PRO, ILE+PRO) and ILE alone in both format tests; core thread_source_encoding(), guard restores only the thread value (test format_encoding.rs); unknown encoding refused (an_unknown_encoding_is_refused); project test with per-file encoding; formatter.md --width in bytes. Open: none.

## Notes for others

- From T0157 review (Log 04:42): also fix docs/formatter.md:92 (en/zh/ja) "counted as the compiler counts them".
- 2026-12-22 PM: fix round d987d4013 checked against the 05:25 review list (Pro*COBOL/ILE tests, thread getter, unknown-encoding refusal, project test, --width doc); golden full green per agent → ready-to-merge.
