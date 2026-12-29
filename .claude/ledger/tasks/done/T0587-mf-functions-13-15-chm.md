---
id: T0587
title: "MF intrinsic functions of levels 13-15: find a complete Studio EE 6.0 SP1 CHM or the VC 1.0 Eclipse help jar"
short: 13～15 级内部函数
owner: manual-researcher
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 0
state: dropped
worktree:
branch:
depends: 
claims: reference/micro-focus, docs/evidence/micro-focus.md
---

## Brief

T0038 found no complete list for levels 13-15 (docs/evidence/micro-focus.md#mf-functions-13-15). Look for a complete Studio EE 6.0 SP1 CHM or the Visual COBOL 1.0 Eclipse help jar (Wayback, amc, Rocket). Use the Playwright browser. Owner-published only.

## Time

## Log

- 2026-12-29 pm: dropped: joined to T0789, the same cause.

- 2026-12-25 pm: created from T0578's todo mapping (tasks/T0578-retire-todo-md.md, Result).

## Result

## Notes for others

- 2026-12-29 11:42, manual-researcher: researched. Commit 65213ccc4 in `t0997-mf-research` (worktree koopa-rs-t0997-mf-research), docs and tables only.
  - Evidence: `docs/evidence/micro-focus.md#mf-functions-13-15`; design: `design/rules-to-code.md`, rows STF-370 to 387.
  - Levels 14 and 15 have 58 functions: the 56 of level 12, BOOLEAN-OF-INTEGER and INTEGER-OF-BOOLEAN. No later one. No complete CHM and no VC 1.0 help jar was found; the directories of the cut CHMs answer the question. Level 13: only the two boolean functions stay unknown.
  - Defect: the code (`OF_MF` in `crates/cobaltite-ir/src/functions.rs`) gives the two from level 21 only, so at 16 to 20 (Visual COBOL 2.3 U2 included) the message says falsely that the product does not have them. A coder can do the levels (STF-370 to 376) alone, with `docs/dialects/compatibility/national-dbcs.md` (en, zh, ja), which still says that there is no list.
  - Values (STF-377 to 387) belong to T0789. New point there: argument-1 = 0 (STF-380).
