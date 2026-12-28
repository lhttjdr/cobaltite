---
id: T0996
title: A line with only x"00" in column 1 makes the reader panic
short: 读取含空字节的行时崩溃
state: running
priority: high
size: S
estimate_h: 1
owner: runtime-engineer
worktree: ../koopa-rs-t0996-null-line
branch: t0996-null-line
depends: []
claims: [crates/cobaltite-core/src/data.rs, crates/cobaltite-cobol/src/sources/source_characters.rs, crates/cobaltite-cobol/src/sources/tokens.rs, tests of both]
progress: 70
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

## Time

- 2026-12-29 06:50 → 06:54 runtime-engineer (written, not built)

## Result

## Notes for others

- The graph does not tell the warning about x"00": `errors` and `warnings` of the unit are empty in manifest.json, where check warns (seen with the batch 292 binary, x"00" in column 8).
- `format` on main drops such an x"00" from the file; T0975 changes that. After both are merged, the format line of `a_line_with_only_null_guid_4b78f3d5` should check the bytes.

## Review 1

Return by reading; points under **T0996** in `tasks/T0983-cics-handle-abend-reset.md`, last review.
