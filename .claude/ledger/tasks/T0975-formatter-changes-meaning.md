---
id: T0975
title: Formatter: member names after ::, text of EXEC blocks, x"00" in literals and text behind x"1A" are kept
short: 格式化工具改变程序含义的 4 处
state: review
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: ../koopa-rs-t0903-audit-format-lint
branch: t0903-audit-format-lint
depends: [T0903]
claims: [crates/cobaltite-format, design/cases/format-lint.tsv]
progress: 95
batch: 294
---

## Brief

Rows FML-020, 021, 023, 029, 030 of design/cases/format-lint.tsv (branch t0903-audit-format-lint, 543f23736): cobaltite format silently changes a program. Expected results are in the rows; details in tasks/T0903 (Defects). Each gets a test which runs the program before and after.

## Cases

Existing check: `shape` of the tree before and after. Its gaps: spaces are left out everywhere (EXEC), --case folds every word, and what the reader takes away before the parser is in neither tree.

| Case | Expected | Source |
| --- | --- | --- |
| EXEC SQL, CICS, HTML behind an accepted sentence on its line, with a comment line inside; with --width 40; two EXEC in the line; END-EXEC followed by another sentence | the text of each line of the block is the same, spaces included | formatter.md, EXEC |
| `S::Close()`, `S::Length`, `type System.IO.File::Delete`, `::` at the end of a line and the member on the next, NAME OF X::Length; upper and lower | member name as written, keywords changed | formatter.md; 6xX_eDqbHyb7NUoFcytpIg (VC 11.0 en) |
| x"00" before x"01", x"1A", x"00", a printable character; NONULL-ESCAPE; from $SET and from outside | the bytes stay; run gives the same, or the same refusal | GUID-4B78F3D5 (VC 11.0 ja) |
| x"00" before a tab, which the reader makes spaces | refused, says the line | the same |
| x"00" outside a literal | bytes stay, or refused | the same |
| x"1A" with EOF-1A behind the last sentence, alone on its line, at the end of the file, escaped before it; with NOEOF-1A; platform not known | what is behind it stays, byte for byte | GUID-F58A04C3 (VC 11.0 ja) |
| double-byte space with CONVSPACE NODBSPACE in a literal and between words | stays | HRCDRHCDIR26 (VC 11.0 ja) |
| a result with other spaces in EXEC, another case of a name, a lost control character | not written, the message says so | rule of the PM |
| run, compiled, Java | the program after it is the same source: run before and after is enough | |
| second formatting | same bytes | formatter.md |

## Log

- 2026-12-29 05:49 Code, tests, docs (en, zh, ja), table and page are written; nothing is built, tested or committed, as no machine is up. Changed: apps/cobaltite-cli/src/format.rs, crates/cobaltite-parser (parse_as_written), crates/cobaltite-cobol/src/sources/source_characters.rs, one field in crates/cobaltite-grammars/src/dialects.rs. A file with x"00" before a tab is now refused; it was written without the x"00" before. Progress 70 %: build, tests, format_corpus, precheck are left.
- 2026-12-29 06:15 Main (3f53c385f) merged as a7705ad2c. Built and tested alone: format 48, format_corpus, format_encoding, parser micro_focus 23, cobol, grammars, design_cases, manual_pages, docs_contents: all passed. Commit 2a079697e.

## Time

- 2026-12-29 05:43 → 05:49 runtime-engineer (written, not built)
- 2026-12-29 06:02 → 06:15 runtime-engineer

## Result

Commit 2a079697e in t0903-audit-format-lint, on main 3f53c385f.

## Notes for others
