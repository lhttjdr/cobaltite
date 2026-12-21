---
id: T0168
title: "Formatter and LSP count source columns like the reader (bytes of --encoding where the dialect says so)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0157]
claims: [apps/cobaltite-cli/src/format.rs, apps/cobaltite-lsp/src/text.rs offset_at]
evidence: [tasks/T0157-euc-kana-count-bytes.md Result: Dialect::counts_bytes for MF, IBM, GC, Pro*COBOL; formatter and LSP still count display width/characters]
commits: []
updated: 2026-12-22
---

## Brief

After T0157 the reader counts bytes of a non-UTF-8 --encoding for MF/IBM/GC/Pro*COBOL. The formatter (format.rs) and LSP offset_at (text.rs) still count display width or characters, so they can place text in another area than the reader. Use the same column function (Dialect::counts_bytes); tests with EUC half-width kana and Shift_JIS § × near columns 7/8/72; docs en/zh/ja where they describe columns.

## Time

## Log

- 2026-12-22 pm: created from T0157 Open

## Result

## Notes for others

- From T0157 review (Log 04:42): also fix docs/formatter.md:92 (en/zh/ja) "counted as the compiler counts them".
