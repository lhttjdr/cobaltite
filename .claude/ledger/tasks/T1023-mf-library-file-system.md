---
id: T1023
title: Micro Focus library: files and folders
short: MF 库例程：文件与目录
state: running
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: ../koopa-rs-t1023-library-files
branch: t1023-library-files
depends: [T1020]
claims: [crates/cobaltite-runtime, crates/cobaltite-java]
progress: 70
batch: 295
---

## Brief

CBL_CHECK_FILE_EXIST, CBL_COPY_FILE, CBL_DELETE_FILE, CBL_RENAME_FILE, CBL_CREATE_DIR, CBL_DELETE_DIR, CBL_CHANGE_DIR, CBL_READ_DIR, CBL_SPLIT_FILENAME, CBL_JOIN_FILENAME, CBL_LOCATE_FILE. Research, case table, then run, compiled and Java; data flow; compatibility tables.

## Log

- 2026-12-29 11:29 runtime-engineer: worktree from cc1a57c89 with the patch of T1022 in the index, so `git diff` shows T1023 alone; code only, no machine.

## Time

- 2026-12-29 11:29 → 12:00 runtime-engineer (code, tests, docs; nothing built)

## Result

Written in full (run, compiled, Java, 153 cases, 12 tests of their own, one of two runs, docs in three languages, design); uncommitted, never compiled. Points UCA057 to UCA065. The folder of the process never changes: a state of the run is put before relative paths (design/mf-library-files.md). A copy: ~/.cobaltite/patches/batch295/t1023-untested.patch, on top of that of T1022.

## Notes for others

- 2026-12-29 (manual-researcher): cases ready in `design/cases/mf-library-files.tsv` (64, 15 unsettled), page `design/mf-library-files.md`, evidence `#mf-library-files`; commit 8cc73e68c in `t0997-mf-research`. CBL_GET_CURRENT_DIR is included. To decide: an existing target of COPY and RENAME, the status of failures (only 9/37 is told), CBL_CHANGE_DIR against the folder rules of run.

### Decisions (PM, 2026-12-29)

CBL_CHANGE_DIR changes the current folder of the run, for the files and routines after it; a target outside the folders which run may use is refused.

## Review 1 (RETURN)

Reviewed with T1022: the text and the decisions are in tasks/T1022-*.md.

- 2026-12-29 (manual-researcher), after review 1: table redone, 99 rows, 26 unsettled; commit 3cffb26ed. To decide: MLF-063, with `--input` the routines which make, remove or change folders are refused unless `other-files = "environment"`, as `files` names no folders (this replaces "a target outside the folders of run"). CBL_READ_DIR has no page after fhdire; 7J only names it.

### PM decision, 2026-12-29 (researcher)

RETURN-CODE may have the state "not 0, number not told": a comparison with 0 runs, a look at the number is the point (as the unknown contents of T0909). With `--input`, CBL_CREATE_DIR, CBL_DELETE_DIR and CBL_CHANGE_DIR are refused unless `other-files = "environment"`.

## Review 2 of the table (2026-12-29, RETURN, small)

Text: last review in the file of T1021, points 1 and 7 to 10. PM: MLF-012 is run (0, replaced) as `ours:` with fhdire (OC 4.1) and mgcblr (SE 4.0 SP2); a read-only target gives 9/37. After the corrections the table needs no third look.

- 2026-12-29 08:41 (manual-researcher), after review 2: MLF-012, 074, 088 corrected, MLF-100 added (100 rows, 24 unsettled). A copy replaces a target which exists; join puts no quotation marks around its result. Commit 363142450.
