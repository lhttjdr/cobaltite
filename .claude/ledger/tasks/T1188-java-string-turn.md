---
id: T1188
title: "Java: STRING and UNSTRING use an operand when the statement comes to it"
short: "Java：STRING/UNSTRING 过早取用操作数而误停"
state: running
priority: high
size: M
estimate_h: 4.5
depends: [T1127]
claims: []
batch: 304
branch: t1188-java
worktree: koopa-rs-t1188-java
progress: 25
updated: 2026-12-30 19:30
---

## Brief

studies/found-2026-12-30.md section 2, No. 2, with the assumption of G4 (section 4).

## Time

- 2026-12-30 18:12 → 18:39 task-investigator (T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 18:40 → 2026-12-30 19:26 feasibility-checker (from the first trial; check and design of T1257, T1258, T1227, T1188 in one session)
- 2026-12-30 19:30 → (open) java-engineer

## Log

- 2026-12-30 18:39: study: 174 of 501 cells stop in Java, MF, IBM, GC; one question too narrow (missing.rs:309, 316), five users in strings.rs; T1125 does not cure it. 3 slices, 4.5 h. Decisions D1, D2. studies/T1188.md, selfcheck/T1188-points.md, T1188-matrix.tsv.
- 2026-12-30 19:24: study passed (section 9). Design: design/string-subscripts.md "An operand which is not there", CALLS-1720 to 1732; programs selfcheck/T1188-programs.txt, results of today selfcheck/T1188-logs. One slice, 3 h; TALLYING IN and functions with a wrong argument are beyond the study. For the code: the lines `told` and `control` of selfcheck/T1188-design.tsv.

## Binding for the code (design review, round 1, 2026-12-30: pass)

- **ISO 1985 has the same fault** (STRING behind an overflow and UNSTRING without a piece: run goes on, Java stops; ~/.cobaltite/scratch-moved/T1188/review) and is in no row: CALLS-1720 and 1723 run with it too, and the guide names it. RM/COBOL is refused in Java for its signs: nothing to do.
- **CHK-067 stays red-proof:** a subscript whose bytes are not known stops at the beginning (MF, IBM), also where the operand is not come to. The look before the statement stays when the operand itself waits.
- **Five cells of the matrix** (`uns-nodel` partlen in MF, IBM, GC and odo in GC, `uns-delin` odo in GC) say "none: right today", but Java refuses there what run executes. They are refusals with a message which stay: correct the cells.
- The list of functions which cannot fail has a test for each name, and one for a function which is not in it.
- A program whose STRING now takes one step for each sender: compare text, POINTER and the phrases with run for a target which is a part with a variable start, a group and a national item.
