---
id: T1301
title: ISO 1985: debugging lines of COPY and REPLACE are comments only after the text manipulation
short: ISO 1985：COPY/REPLACE 上的调试行的处理时机
state: todo
priority: medium
size: S
estimate_h: 2.5
owner: -
worktree:
branch:
depends: [T1213]
claims: []
progress: 0
---

## Brief

Cut from T1213. X3.23-1985 VI-141 and XVII-59, 60 (PDF page 768): a debugging line is a comment after all COPY and REPLACE statements have been processed; for COPY XYZ / D REPLACING 1 BY 2 without the clause the REPLACING phrase is executed. norep.cbl and xyz.cbl in /home/demo/.cobaltite/scratch-moved/T1213/review4. IBM: find out what its page leaves open. P38 of selfcheck/T1213-points.md.

## Log

## Time

## Result

## Notes for others
- 2026-12-31 pm: from T1213 round 5: IBM says the same as ISO 1985 (Enterprise COBOL 6.5 Language Reference, PDF pages 735, 745): the task covers both.
- 2026-12-31 pm: from T1213: a REPLACING phrase alone on a debugging line (`COPY SHOW` / `D REPLACING …`) is inside the carried-out statement: with the clause taken away MF runs it and tells nothing; no page of MF tells the rule.
