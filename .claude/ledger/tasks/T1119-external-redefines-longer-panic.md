---
id: T1119
title: A record that redefines a shorter EXTERNAL record panics the interpreter
short: EXTERNAL 记录被更长的 REDEFINES 时崩溃
state: review
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1065-t1105-joined
branch: t1065-t1105-joined
depends: []
claims: []
progress: 95
batch: 295
commits: [65bfe80e8]
---

## Brief

Crash on main: 01 X PIC X(6) EXTERNAL. 01 Y REDEFINES X PIC X(12). crates/cobaltite-interp/src/lib.rs:1763, "range end index 16 out of range". Read the pages first (may a level 01 REDEFINES be longer, and with EXTERNAL), then run, compiled and Java, with rows.

## Log

- 2026-12-29 12:22 stopped by the coordinator before any code. Read so far: HRLHLHPDF40K lets a level 01 redefinition be longer, and room for the longer one is reserved. Lowerer::external (crates/cobaltite-ir/src/lower.rs) takes the size from the item alone, not from its redefinitions. Not read yet: the EXTERNAL page, and X3.23-1985 on the size of a redefinition of an EXTERNAL record.
- 2026-12-29 12:34 written in the joined tree. HRLHLHPDF409, general rule 2: a redefinition longer than the EXTERNAL record is allowed, and then every program needs it. So for MF the record is as long as its longest redefinition (`size_of_external`, cobaltite-ir lower.rs). X3.23-1985 VI-38 (syntax rule 6), Enterprise COBOL 6.4 p. 226 and cobc 3.2 (measured) forbid it: refused there. Rows CALLS-659 to 663; guide status.md. Not compiled yet.

## Time

- 2026-12-29 12:19 → 2026-12-29 12:22 runtime-engineer (reading only)
- 2026-12-29 12:30 → 2026-12-29 12:36 runtime-engineer

## Result

- 2026-12-29 14:05 Committed as 65bfe80e8 on t1065-t1105-joined (base f8c6d4dc7), with T0921, T1065, T1075, T1078, T1080, T1099, T1105, T1106, T1119. Pool runs: cargo check without warnings; every named test and changed table green (file_cases, table_cases, call_cases, arithmetic_cases, compile, interp, java and rules whole once and then what was red, lint, three_ways for the changed programs). size_of_external: for MF the longest redefinition; the others refuse it. CALLS-659 to 663.

## Notes for others
