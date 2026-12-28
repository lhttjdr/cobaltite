---
id: T0933
title: Pro*COBOL statements - silent wrong results found by the audit
short: Pro*COBOL 语句静默错误
state: running
priority: high
size: M
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-t0933-procobol-wrong-results
branch: t0933-procobol-wrong-results
depends: [T0897]
claims: []
progress: 0
---

## Brief

FETCH of a NULL into an ANSI descriptor gives -1405 (PST103, PST109); PREPARE of a wrong text gives 0 (PST088); OPEN of a cursor AT :hv that is open at another connection gives 0 (PST122). The Java parameter which only SQL changes (PST150, 160, 161) belongs to T0883. Also try what the audit did not: that defect with FETCH, blocks, CALL ... INTO, GET DESCRIPTOR and CICS INTO (tell T0883 the result).

Details, programs and pages: "Defects" in tasks/T0897-audit-procobol-statements.md, rows of design/cases/procobol-statements.tsv (branch t0897-audit-procobol). Each row turns from `defect` to `ok` with its test in run, compiled and Java at Oracle Free; docs in three languages where users see it.

## Time

## Log

## Result

## Notes for others

## Also here, from the review of T0897

PST088 and PST090 are one question: DDL is executed once the PREPARE is completed (G 9-4).
