---
id: T1176
title: EXEC SQL with the word COPY in it (LOB COPY) is taken for a COPY statement
short: Pro*COBOL：EXEC SQL LOB COPY 被误当成 COPY
state: ready-to-merge
priority: high
size: S
estimate_h: 1.5
owner: procobol-engineer
worktree: ../koopa-rs-t1176-lob-copy
branch: t1176-lob-copy
depends: [T1175]
claims: []
commits: [3475e6458, faf8f12ec, f396e52d0, 49e2dd848, 0c4d163fb]
actual_min: 103
updated: 2026-12-30 13:18
progress: 100
batch: 301
---

## Brief

EXEC SQL LOB COPY :P FROM ... TO ... gives 'Could not parse COPY :P TO :P END-EXEC.', as COPY in a block is taken for a COPY statement. Valid Pro*COBOL (Programmer's Guide, chapter LOBs). Question: which words between EXEC and END-EXEC does the preprocessor take for its own (COPY, REPLACE, INCLUDE, SKIP, EJECT, TITLE, ++INCLUDE, -INC), per kind of block (SQL, ORACLE, CICS, DLI) and dialect; T1175 refuses a block with a real COPY in it: both have to be told apart.

## Log
- 2026-12-30 11:49 words of a block told apart by the period before END-EXEC; a COPY which is not done in a block stops the run; -INC and ++INCLUDE refused with Pro*COBOL; rows PHC-100 to 106

- 2026-12-30 12:43 return: table of cells before and after (selfcheck/T1176-logs/cells-*.log), one cause; rows 100d to 108

- 2026-12-30 13:18 returns of design, code and unit (U1 to U4): Db2 refuses COPY in a block; the way out by precompiler; rows 104r, s, 106f, g, 107c, 109; one build of controls

## Time
- 2026-12-30 12:46 → 13:18 procobol-engineer (32 min)
- 2026-12-30 12:14 → 12:43 procobol-engineer (30 min)
- 2026-12-30 11:24 → 12:04 procobol-engineer (41 min, beside the last runs of T1175)

## Result
- 0c4d163fb (after the second return): precheck against 49e2dd848 ok with tests; LOB COPY with Oracle by run and in Java with --preprocess ok; cells.log measured on this commit. Golden is that of 49e2dd848: the change after it only refuses.
- Hand-over: 0c4d163fb to design, code and unit review.
- 49e2dd848 (after the return of the design): comments of SQL, comment-entries, column 72 and free format count in each scan; a COPY left in a block stops the run, also without --preprocess. precheck against f396e52d0 ok; suites.log 3171 passed, 0 failed, golden 971 files, 0 differ. LOB COPY with Oracle ran on 683d0c44a, the same code (unit.log).
- 3475e6458 (code, tests, docs) and faf8f12ec (empty, tells three results of run) in t1176-lob-copy, on 1863081aa of T1175.
- A COPY in a block is a statement only if its period comes before END-EXEC; else a word of the block. One which is not done stops the run. -INC and ++INCLUDE in a block of Pro*COBOL are refused.
- Tests: 3769 passed, 0 failed (171 binaries); golden full, 971 files, 0 differ; LOB COPY with Oracle and --preprocess ok (unit.log); precheck ok; controls A, B.

## Notes for others
- tools/dev/local-run.sh has one target folder for all worktrees: `docs` linked the cobaltite-core of another worktree and failed with "no `copy_left_in_block` in `trees`". Touching the sources of the crate helped; a folder for each worktree would settle it.
- EJECT and SKIP1 alone on a line of a block are lines of the compiler with OpenESQL and Db2: SKIP1 is lost from the SQL without a word, EJECT as a column is refused with "not understood: :P". Which is right was not searched.

## Web search for OpenESQL (PM, 2026-12-30 13:20)
Standard engine, English and Japanese: no page tells whether a COPY statement may stand between EXEC SQL and END-EXEC. Near: Server Express, "exec sql include filename end-exec are permitted and are processed in exactly the same way as the statement: copy filename" (sx10/books/dbedb2.htm: the DB2 module, not OpenESQL); COBOL-IT CitOESQL guide (citoesql.pdf): the preprocessor expands copybooks, or the COBOL compiler with -preprocess does. So `ours`, on HRLHLHCOMP02; no registered point: nothing contradicts it.
