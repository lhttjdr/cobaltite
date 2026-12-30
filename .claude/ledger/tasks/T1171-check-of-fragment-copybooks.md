---
id: T1171
title: check of a folder is red for a copybook that is only a part of an entry
short: check：只有半条描述的 COPY 文件报错
state: running
priority: high
size: S
estimate_h: 1
owner: grammar-engineer
worktree: ../koopa-rs-t1171-copybook-alone
branch: t1171-copybook-alone
depends: []
claims: []
progress: 60
batch: 301
actual_min: 28
started: 2026-12-30 12:26
finished: 2026-12-30 12:54
commits: [707dea593]
updated: 2026-12-30 12:54
---

## Brief

One rule: a copybook which cannot be read alone is no fault of the project. `check` of a folder with NAMEPIC.cpy (only `PIC X(20).`) ends with 1, "Could not parse NAMEPIC.cpy", also with -I and as a project; the program with it is right (case 57 of it/B298.md). source-units.md says that nothing is told of a .cpy.

## Cases of the second commit: the other readers

Forms: P = NAMEPIC.cpy; F = NAMEPIC.cbl in a folder of copybooks; O = NAMEPIC.cbl outside of one; U = a source unit with an error in a .cpy. "Alone" is the text of `check.syntax.copybook-part`.

| Reader | P, F today | P, F expected | O, U (today and expected) |
| --- | --- | --- | --- |
| format, format --check, --project | "not formatted, as it cannot be parsed", counted, status 1 | the file is left and named with "alone", counted as not formatted; no reason for status 1 | refused, status 1 |
| unknown | two messages, "1 failed to parse", status 1 | one line with "alone", counted apart, status 0 | refused, status 1 |
| detect | "Failed", status 1 | a line of its own, "Parts", status 0; directives and hints count as before | "Failed", status 1 |
| language server | error at the place of the parser | information at that place with "alone" | error |
| desktop application: file, map, overview | "could not be parsed", error | "Copybook which cannot be read alone", information, no error in the counts | error |
| parse, query, dialects, scan | refused, status 1 | not of this task | refused |

## Log
- 2026-12-30 12:26 grammar-engineer: started; the worktree of the brief was not there, made from main 2d1f92f42
- 2026-12-30 12:54 grammar-engineer: rows STR-270 to 279 red with the change switched off (all but 273 and 277, which hold what stays), green with it; controls by switches in one build
- 2026-12-30 12:54 grammar-engineer: study 6(b) no longer holds: check without --preprocess warns of CUST.cbl, status 0 (selfcheck/T1171-logs/guide-without-preprocess.log); its line in found.md can be closed
- 2026-12-30 12:54 grammar-engineer: commit 707dea593; suites 145 of 145 results ok, golden full 0 differ, precheck ok

## Time
- 2026-12-30 12:26 → 2026-12-30 12:54 grammar-engineer (28 min)
- 2026-12-30 12:55 → (open) grammar-engineer

## Result

Commit 707dea593 in t1171-copybook-alone (28 files, one of them new).

| Form | Before | Now |
| --- | --- | --- |
| check, lint: file, folder, -I, --cobcpy, [copybooks] paths, --project; MF, IBM, GC | two errors, status 1 | text: nothing; --json: one info `check.syntax.copybook-part`; status 0 |
| the same text in a .cbl outside of a folder of copybooks | two errors, status 1 | the same |
| a copybook in which a source unit begins, with an error | errors, status 1 | the same |
| analyze, copybook of the project | no unit | the same |
| analyze, a unit in a folder of cobcpy | error, incomplete | the info in `warnings`, no error |
| run, compile, java, check --for, layout, flow, uses | refused | the same |

A mistake in a copybook of entries or statements (`MVOE 2 TO A.`) was red alone and is now only the info with its line; it is red in the program which copies it, with --preprocess or --project (points P10, STR-279).
Not run: NIST, three_ways, Java and compiled suites beyond STR-277 (batch).

## Notes for others
- The editor (cobaltite-lsp) and the desktop application still show the errors of the parser in such a copybook (read, not tried).
- `format --check`, `detect`, `unknown` still end with 1 for such a folder (study 6a).
