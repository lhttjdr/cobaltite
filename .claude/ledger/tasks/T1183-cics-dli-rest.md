---
id: T1183
title: "CICS and DL/I: the rest of the audit (slices 3, 5 to 9)"
short: "CICS、DL/I 审计的其余问题"
state: todo
priority: medium
size: L
estimate_h: 11
depends: [T1182]
claims: []
progress: 0
updated: 2026-12-30 13:02
parent: T0902
kind: code
phases: [study, design, code, unit]
---

## Brief

Slices 3 and 5 to 9 of studies/T0902.md. Decisions (PM): U1 to U3 are registered points, refused by default, before anything runs (DELETE GENERIC KEYLENGTH(0) would delete all records). V12, commands not yet there: BIF DEEDIT, SUSPEND, WRITE OPERATOR, browse of containers, only after the rest. Each slice becomes its own task when given out.
- 2026-12-30 13:12 pm: W3 (HERE) comes here from T1182, with a web search and the Database Utilities manual first.
- A forced ILLOGIC (`cics.conditions`) does not end the browse, against APR p. 463 (told as "not yet" by T1182). SH20-9026-4 (1976) into reference/ and S3 like the other IBM manuals.
- DLI-194 (L and F are disregarded at the root level) is finding W6 of slice 3 here.
- 2026-12-31 15:26 pm: belongs here too: CDL-017 (state defect since T1182): bytes 2 and later of EIBRCODE are X'00' without a word (notes 2 to 7 of EIBRCODE).
