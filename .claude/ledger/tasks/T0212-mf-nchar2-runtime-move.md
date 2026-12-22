---
id: T0212
title: MF NCHAR"2" phase 2 - run-time converting MOVE (spaces, DBCS pairs), remaining NCHAR cases
owner: runtime-engineer
priority: high (downstream production)
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0212-mf-nchar2-runtime
branch: t0212-mf-nchar2-runtime
depends: [T0210]
claims: [ir move kinds, runtime moves, native, java for NCHAR]
evidence: tasks/T0207-mf-nchar2-research.md; tasks/T0210-mf-nchar2-accept.md (Open list, todo.md entry)
commits: []
updated: 2026-12-22
---
## Brief
Replace T0210's compile-time refusal of MOVE alphanumeric/alphabetic/group -> PIC N with the run-time rule (HRLHLHEDBC0Y): x"20" -> DBCS space, DBCS pairs copied, any other SBCS byte refuses at run time (literal: compile time); interp, native, Java alike. Then the remaining cases from T0210 Open: NCHAR with explicit DBCS directive, UTF-8 locale refusal, USAGE NCHAR, NCHAR-EDITED / (refused, Shift-JIS value invalid) and 0, QUOTE under APOST, ACCEPT formats 4/5, IS JAPANESE — each executed per page or refused. Tests per T0207 list; docs en/zh/ja; remove the todo.md entry.
## Time
## Log
## Result
## Notes for others

## Notes for others (pm 15:16)
- From T0210 delta review: cite HRCDRHCDIR4E (LANGLEVEL default 24 sets DBCS"3") in the dbcs_given comment (options.rs:68) and the compatibility line, as the reason dialect-implied DBCS does not conflict with NCHAR. Remaining open items: tasks/T0210-mf-nchar2-accept.md Result + docs/todo.md.
- From batch 199 merge (merge-tester 15:27): under NCHAR"2" a quoted VALUE on an NCHAR item now gets the T0193 message saying NCHAR literals need the NCHAR directive, wrong when NCHAR is set. Needs its own message citing HRLHLHEDBC0P.

- 2026-12-22 15:40 pm: dispatched (code only, box down; tests in the next approved round).
