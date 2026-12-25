---
id: T0550
title: "MF: accept TYPEDEF at level 77 (elementary), as level 01"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.7
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0550-typedef-77
branch: t0550-typedef-77
depends: T0505
claims: crates/cobaltite-semantics build.rs (TYPES_TYPEDEF_LEVEL), semantics typedef tests, docs typedef.md (en/zh/ja), compatibility README
---

## Brief

PM ruling, which the user may override. It rests on T0549 (tasks/done/T0549-typedef-level-77.md, Result) and on the evidence section mf-typedef-level-77, already committed on this branch.
- Accept TYPEDEF at level 77 for elementary items in every Micro Focus version, the same as level 01.
- Levels 02–49 stay refused with TYPES_TYPEDEF_LEVEL.
- Basis: the call-prototype example says level 77 on purpose ("Level 77's that map all the basic C data types to COBOL typedefs": HRLHLHEXAM02, HRLHLHEXAM01, lhexam02.htm, COBOL 3.2 Additional Topics p. 51). Micro Focus's own h2cpy writes level-77 typedefs (prh2cp.htm; COBOL 3.2 User Guide p. 60). No COBCH message ties TYPEDEF to a level. The 01-only syntax rule (HRLHLHPDF40P, lrpdf4.htm) is the only voice against.

The branch is based on t0536-mf-grammar-followups (b66ed7f79, ready to merge), so it already has T0505's call-prototype build.

Done means:
- micro_focus_typedef_at_level_77_hrlhlhexam02: the manual's sample.cpy with its level-77 TYPEDEFs, as written, checks with 0 issues. The test names HRLHLHEXAM02, HRLHLHEXAM01 and prh2cp.htm.
- A level-05 TYPEDEF is still refused (HRLHLHPDF40P).
- Run and Java also handle a level-77 typedef used in a program: run, or refuse before running.
- typedef.md and the compatibility row in en/zh/ja.
- 0 warnings; semantics and parser dialect tests pass on EC2; commit only green.

## Time
- 2026-12-25 17:45 → (open) runtime-engineer

## Log

## Result

## Notes for others
- 2026-12-25 17:45 pm: created from T0549 ruling; dispatched (code first; box next round).
