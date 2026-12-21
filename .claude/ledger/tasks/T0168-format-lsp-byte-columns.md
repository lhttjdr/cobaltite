---
id: T0168
title: "Formatter and LSP count source columns like the reader (bytes of --encoding where the dialect says so)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1
actual_min: 33
progress: 100
state: review
worktree: koopa-rs-t0168-format-lsp-bytes
branch: t0168-format-lsp-bytes
depends: [T0157]
claims: [apps/cobaltite-cli/src/format.rs, apps/cobaltite-lsp/src/text.rs offset_at]
evidence: [tasks/T0157-euc-kana-count-bytes.md Result: Dialect::counts_bytes for MF, IBM, GC, Pro*COBOL; formatter and LSP still count display width/characters]
commits: [dfd8005b0]
updated: 2026-12-22
---

## Brief

After T0157 the reader counts bytes of a non-UTF-8 --encoding for MF/IBM/GC/Pro*COBOL. The formatter (format.rs) and LSP offset_at (text.rs) still count display width or characters, so they can place text in another area than the reader. Use the same column function (Dialect::counts_bytes); tests with EUC half-width kana and Shift_JIS § × near columns 7/8/72; docs en/zh/ja where they describe columns.

## Time

- 2026-12-22 05:07 → 05:40 runtime-engineer (33 min)

## Log

- 2026-12-22 pm: created from T0157 Open
- 2026-12-22 05:13 runtime-engineer: finding: LSP Place.column is position_in_line (characters; backend convert.rs location/message, index.rs), so offset_at counting characters is right; it gets a doc and an end-to-end test (server.rs definitions_after_euc_half_width_katakana_are_at_the_name) instead of a change. Formatter: width_in_columns -> width_in_source_columns(enc) where dialect counts_bytes (byte_encoding), format_bytes_with sets the thread reading encoding to its encoding (ReadingEncoding guard). Tests in apps/cobaltite-cli/tests/format.rs (EUC kana and Shift_JIS section and times signs at cols 7/72, MF/IBM/GC, control without dialect). Docs formatter.md + input.md en/zh/ja. Claims used beyond the brief: the two test files and docs (formatter.md, input.md line), no running task claims them.

- 2026-12-22 05:39 runtime-engineer: EC2: cli --test format 32/32, cli --test format_corpus 1 passed 1 ignored, -p cobaltite-lsp 2+13 passed, rules manual_pages 2/2, check --locked --workspace --tests 0 warnings. First run of the new format tests failed on a wrong input (line already past 72 by bytes); input fixed to start at column 8. Committed dfd8005b0. Progress 100 (code, tests, docs done).

## Result

Done (dfd8005b0 on t0168-format-lsp-bytes):
- format.rs: layout counts with width_in_source_columns(enc), enc = byte_encoding() where Dialect::counts_bytes, else Koopa width; reflow, raw_spaced, lay_out_sentence get enc; format_bytes_with reads with its own encoding on the thread (ReadingEncoding guard, restored after).
- LSP: no code change needed. Place.column from the backend is position_in_line (characters), which offset_at counts; doc added; end-to-end test definitions_after_euc_half_width_katakana_are_at_the_name (server.rs).
- Tests: format.rs columns_are_bytes_of_euc_half_width_katakana_where_the_dialect_counts_bytes, columns_are_bytes_of_shift_jis_section_and_times_where_the_dialect_counts_bytes (MF, IBM, GC; control without dialect and in UTF-8), naming HRCDRHCDIRCH, HRLHLHINTR01U999, SC27-8713-03 p. 809, cobc 3.2.
- Docs en/zh/ja: formatter.md (encodings and widths, the line from the T0157 review), input.md (formatter line). compatibility.md unchanged: no dialect support changed.
Open: Pro*COBOL not tested separately in the formatter (counts_bytes covers it via MF). Restoring a reading encoding which came from the process sets it on the thread (same value).

## Notes for others

- From T0157 review (Log 04:42): also fix docs/formatter.md:92 (en/zh/ja) "counted as the compiler counts them".
