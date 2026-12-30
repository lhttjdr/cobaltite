---
id: T1171
title: check of a folder is red for a copybook that is only a part of an entry
short: check：只有半条描述的 COPY 文件报错
state: ready-to-merge
priority: high
size: S
estimate_h: 1
owner: grammar-engineer
worktree: ../koopa-rs-t1171-copybook-alone
branch: t1171-copybook-alone
depends: []
claims: []
progress: 100
batch: 301
actual_min: 82
started: 2026-12-30 12:26
finished: 2026-12-30 13:54
commits: [707dea593, 3c5ccdae4, 76e13c12d]
updated: 2026-12-30 13:54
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
| parse, query, dialects, batch | refused, status 1 | not of this task | refused |

## Log
- 2026-12-30 12:26 grammar-engineer: started; the worktree of the brief was not there, made from main 2d1f92f42
- 2026-12-30 12:54 grammar-engineer: rows STR-270 to 279 red with the change switched off (all but 273 and 277, which hold what stays), green with it; controls by switches in one build
- 2026-12-30 12:54 grammar-engineer: study 6(b) no longer holds: check without --preprocess warns of CUST.cbl, status 0 (selfcheck/T1171-logs/guide-without-preprocess.log); its line in found.md can be closed
- 2026-12-30 12:54 grammar-engineer: commit 707dea593; suites 145 of 145 results ok, golden full 0 differ, precheck ok
- 2026-12-30 13:32 grammar-engineer: second commit 3c5ccdae4 with the points of the first review. Its first form dbf067fef (local) was red: wrong edition in STR-272; amended, precheck ok
- 2026-12-30 13:37 grammar-engineer: T1171-points-2.md: guide, message, design, STR-272 with a new test, graph-export README, self-check; written, not compiled and not committed: waits for the points of the code and unit reviews, for one run
- 2026-12-30 13:54 grammar-engineer: third commit 76e13c12d with points 1 to 10 of T1171-points-2.md; precheck against 3c5ccdae4 ok

## Time
- 2026-12-30 12:26 → 2026-12-30 12:54 grammar-engineer (28 min)
- 2026-12-30 12:55 → 2026-12-30 13:32 grammar-engineer (37 min)
- 2026-12-30 13:37 → 2026-12-30 13:54 grammar-engineer (17 min)

## Result

Reply to studies/T1171-points-2.md (commit 76e13c12d):

1. Guide (three languages), message, design; STR-272, test a_program_without_any_heading_is_a_copybook_in_its_folder.
2. graph-export/README.md in the three languages.
3. Self-check line P6 and this result.
4. `isProblem` in project.ts: an information is counted nowhere, the details show it; STR-272, test an_information_is_no_problem_in_the_overview.
5. "nothing tells which compiler" where there are only such copybooks; STR-272, other_readers_name_a_part_and_go_on.
6. COPYDIR: two lines in the_folders_of_copybooks_are_those_of_copy. A version before VC 11.0 has no line.
7. The same test compares text and JSON whole, for check and lint; IBM is in the row.
8. STR-270, detect_takes_the_hints_of_a_part: the hint, and no standard where nothing else was read.
9. parse, query, dialects and batch in design, guide and STR-277 with test; a failure is right for batch, as it has no numbers for such a file.
10. The self-check names the log which has TSC-OK.

### Second hand-over

Reply to studies/T1171-points-1.md (commit 3c5ccdae4):

1. STR-273: every division header begins a unit; check and lint with -I, --cobcpy, a project, a .cpy; analyze alone and with --base; behind TITLE, EJECT, CBL, PROCESS, *CONTROL. A program of Micro Focus of sections or sentences alone, without any heading, is still taken for a copybook in such a folder: said in the design.
2. STR-273: one list with the eleven names, compared with `sourceUnit` of the grammar by a test; UNITS of long_words.rs is not changed.
3. STR-279 and the test of the guide: statement = error, entry = uncertain with status 0, run refuses it in the copybook; guide (three languages), design and message corrected.
4. STR-272: the folders are those of Dialect::copy_later (COBOPT, COPYPATH, COPYDIR); an empty one is the current folder, as for COPY. So --cobcpy no longer makes a copybook with IBM, which does not read COBCPY. COPYDIR has no row: by reading.
5. STR-278: `incomplete` stays true.
6. Sentence in the design and in units.md; STR-278.
7. STR-273, 274: behind an EXEC without END-EXEC a division header and a name with its period count; free format read as fixed keeps its error.

Second commit, other readers: table under Cases; STR-270, 272, 273. Controls of the new conditions by reading, none by a build. Golden and interp ran on the first commit only.

### First commit

Commit 707dea593 in t1171-copybook-alone (28 files, one of them new).

| Form | Before | Now |
| --- | --- | --- |
| check, lint: file, folder, -I, --cobcpy, [copybooks] paths, --project; MF, IBM, GC | two errors, status 1 | text: nothing; --json: one info `check.syntax.copybook-part`; status 0 |
| the same text in a .cbl outside of a folder of copybooks | two errors, status 1 | the same |
| a copybook in which a source unit begins, with an error | errors, status 1 | the same |
| analyze, copybook of the project | no unit | the same |
| analyze, a unit in a folder of cobcpy | error, incomplete | the info in `warnings`, no error |
| run, compile, java, check --for, layout, flow, uses | refused | the same |

A mistake in a copybook was red alone and is now only the info with its line. In the program which copies it, with --preprocess or --project, one in a statement (`MVOE 2 TO A.`) is an error; one in an entry (`PIC X(20) VALU "A".`) is only uncertain, status 0, and `run` refuses it (STR-279).
Not run: NIST, three_ways, Java and compiled suites beyond STR-277 (batch).

## Notes for others
- `parse`, `query`, `dialects` and `batch` still refuse such a copybook (status 1): each is asked for the tree of the file.
- tools/dev/local-run.sh: all worktrees share ~/.cobaltite/local-target, and a test binary has the path of its worktree in it. `docs` passed here on a table with a fault which the pool found; the binary has the path of koopa-rs-t1196-false-findings.
