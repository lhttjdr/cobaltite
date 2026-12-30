---
id: T1176
title: EXEC SQL with the word COPY in it (LOB COPY) is taken for a COPY statement
short: Pro*COBOL：EXEC SQL LOB COPY 被误当成 COPY
state: running
priority: high
size: S
estimate_h: 1.5
owner: procobol-engineer
worktree: ../koopa-rs-t1176-lob-copy
branch: t1176-lob-copy
depends: [T1175]
claims: []
progress: 0
batch: 301
---

## Brief

EXEC SQL LOB COPY :P FROM ... TO ... gives 'Could not parse COPY :P TO :P END-EXEC.', as COPY in a block is taken for a COPY statement. Valid Pro*COBOL (Programmer's Guide, chapter LOBs). Question: which words between EXEC and END-EXEC does the preprocessor take for its own (COPY, REPLACE, INCLUDE, SKIP, EJECT, TITLE, ++INCLUDE, -INC), per kind of block (SQL, ORACLE, CICS, DLI) and dialect; T1175 refuses a block with a real COPY in it: both have to be told apart.

## Log
- 2026-12-30 11:49 words of a block told apart by the period before END-EXEC; a COPY which is not done in a block stops the run; -INC and ++INCLUDE refused with Pro*COBOL; rows PHC-100 to 106

## Time
- 2026-12-30 11:24 → (open) procobol-engineer (beside the last runs of T1175)

## Result

## Notes for others
