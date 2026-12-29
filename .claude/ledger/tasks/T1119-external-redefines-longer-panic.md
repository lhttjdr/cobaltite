---
id: T1119
title: A record that redefines a shorter EXTERNAL record panics the interpreter
short: EXTERNAL 记录被更长的 REDEFINES 时崩溃
state: running
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1065-t1105-joined
branch: t1065-t1105-joined
depends: []
claims: []
progress: 75
batch: 295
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

## Notes for others
