---
id: T0179
title: CHARSET"EBCDIC": described programs (calls description, given::give) copy ASCII bytes — refuse or convert
owner: runtime-engineer
priority: high
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0179-calls-ebcdic
branch: t0179-calls-ebcdic
depends: [T0120]
claims: [crates/cobaltite-interp described-program (calls) handling, given::give, docs/{,zh/,ja/}{cics,compatibility}.md calls notes]
evidence: [tasks/T0120-cics-dli-ebcdic.md Result/Open: under MF CHARSET"EBCDIC" a CALL to a program known only from the description copies ASCII text unchanged]
commits: []
updated: 2026-12-22
---

## Brief

Found by T0120: under Micro Focus CHARSET"EBCDIC" the generic `calls` description (CALL to a described program) copies its ASCII values (given::give) into EBCDIC data unchanged: a silent wrong result. Convert exactly where the description's text fields are known (alphanumeric/national given values; numeric display digits; packed/binary unchanged), or refuse with a message before the program starts. Check native/Java paths behave the same (refuse if not converted). Edge inputs: alphanumeric, numeric display (signed overpunch differs in EBCDIC), packed, binary, group, non-ASCII text, CICS LINK to described program (T0120 refuses it — keep consistent).

## Time

## Log

## Result

## Notes for others
