---
id: T0996
title: A line with only x"00" in column 1 makes the reader panic
short: 读取含空字节的行时崩溃
state: merged
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0996-on-293
branch: t0996-on-293
depends: []
claims: [crates/cobaltite-core/src/data.rs, crates/cobaltite-cobol/src/sources/source_characters.rs, crates/cobaltite-cobol/src/sources/tokens.rs, tests of both]
progress: 100
batch: 294
---

## Brief

crates/cobaltite-core/src/data.rs:393 panics for a line with only x"00" in column 1, in run and format (batch 292 build). Find what makes the empty or shifted range; the line is read or refused with its place. Tests at the reader for x"00" in column 1, 7, 8, 73, alone and with text, fixed, variable and free format, in run, check, format and graph. cobaltite-core: golden full.

## Cases

| Case | Expected | Source |
| --- | --- | --- |
| x"00" in column 1, 7, 8, 73; alone, before a tab, before text; fixed, variable, free | refused by run with the line, warning in check | GUID-4B78F3D5, option-effects.md |
| the same before a control character | read without the x"00" | GUID-4B78F3D5 |
| only x"00" on the line; LF, CR LF; first, last, two of them, whole file | an empty line, told; later lines keep their numbers | same |
| before x"1A" of EOF-1A; between the lines of a continued literal | told | GUID-F58A04C3 |
| NONULL-ESCAPE, GC | a character as others, not told | GUID-4B78F3D5 |
| run, check, lint, analyze, format on such a file | no panic | ours |
| REPLACE LEADING, TRAILING on a name of COPY PREFIXING, cut before, at, behind the length of the name in the copybook | the name replaced | HRLHLHCOMP02 |

## Log

- 2026-12-29 06:54 cause: `tokens::without` with every character left out makes a token with no range. Second panic of the same kind, on valid code: `subtoken_from` on a name of COPY PREFIXING, whose text is longer than its place (REPLACE LEADING ==LONGPREFA==, batch 292 binary). Both written with tests; uncommitted, not built. Copy: /tmp/claude-1000/s/124976812947/scratchpad/t0996/t0996.patch

- Review 1 answered, not built, not tested. Work goes on in koopa-rs-t0996-on-293 (6392beb6e, detached, staged): T0903 group (T0903, T0975, T0976: their table and pages cannot be taken apart) and T0996 on it. Patches in ~/.cobaltite/patches/batch294: t0996.patch (all, on 6392beb6e), t0996-only-on-t0903.patch (T0996 alone, for reading).
- Point 6: `outgrows_its_places` is gone. `tokens::put_around` gives each character put before or after a name a place, so every cut has its columns; `SourceBytes` counts a shared place once. Tests places_of_a_changed_name, put_around_keeps_the_places.
- Point 2: x"00" in the areas and in comments stays, as text it is refused with status 1 (format_keeps_a_null). Point 3: the manifest tells the warning with T0999 (its test has the line of only x"00" too), so T0999 needs T0996.
- Points 1, 4, 5: design/source-characters.md and design/cases/source-characters.tsv (SRL-001 to 007, CPN-001 to 003), FML-100, FML-101; compile and java; the literal; changed_names_of_copy in the three ways (file_cases.rs).
- With a machine: cargo check --tests; -p cobaltite-core -p cobaltite-cobol -p cobaltite-parser; CLI line_endings, format, format_corpus, file_cases, lint; golden full; -p cobaltite-semantics -p cobaltite-interp -p cobaltite-lint; design_cases, manual_pages, every_form, docs_contents.
- 2026-12-29 12:48 PM: closed, in main with 832f1be6c, 50e726f71.

## Time

- 2026-12-29 06:50 → 06:54 runtime-engineer (written, not built)
- 2026-12-29 08:58 → 09:07 review 1

## Result

## Notes for others

- The graph does not tell the warning about x"00": `errors` and `warnings` of the unit are empty in manifest.json, where check warns (seen with the batch 292 binary, x"00" in column 8).
- `format` on main drops such an x"00" from the file; T0975 changes that. After both are merged, the format line of `a_line_with_only_null_guid_4b78f3d5` should check the bytes.

## Review 1

Return by reading; points under **T0996** in `tasks/T0983-cics-handle-abend-reset.md`, last review.

## State on 2026-12-29 09:30

T0903, T0975, T0976 and T0996 are one commit, 832f1be6c on 6392beb6e, in ../koopa-rs-t0996-on-293. precheck ok.

## Review of 832f1be6c answered: 2026-12-29 10:22

Commit 50e726f71 on 832f1be6c, in ../koopa-rs-t0996-on-293.

- T0976: WITH TEST AFTER only tests behind what the PERFORM executes (SQL005, FIL001; in line and of paragraphs): FML-102, 103. Whole names outside literals: FML-104. FLW004 says "end of the program" for the last paragraph: FML-106.
- T0975: lines of an EXEC block and lines which begin with `$` stay out of column 1 in free format: FML-105.
- T0996: design/source-characters.md section 5 and the comment of the test say what the test asserts. Not based on T0999: with it, `analyze` tells the warning, and the sentence can say so.
- Tests on the pool: `-p cobaltite-lint`, `-p cobaltite-cli --test format --test format_corpus --test format_encoding --test line_endings --test lint --test lint_cics --test lint_file --test lint_names --test lint_scope`, `-p cobaltite-rules --test design_cases --test docs_contents --test manual_pages`, `-p cobaltite-core -p cobaltite-cobol -p cobaltite-parser`: 58 result lines, 720 passed, 1 failed, which was a wrong expectation in the new test of FML-105. Corrected: `--test format` 57 of 57. `cargo check --workspace --tests`: no warnings. Golden full: not run, comes with the batch.
