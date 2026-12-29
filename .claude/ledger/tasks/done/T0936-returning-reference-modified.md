---
id: T0936
title: CALL - a part of an item after RETURNING or GIVING is refused though no page forbids it
short: RETURNING 部分引用被拒绝
state: merged
priority: high
size: S
estimate_h: 1.5
owner: runtime-engineer
depends: [T0884]
claims: []
progress: 100
actual_min: 8
worktree: /home/demo/Workspaces/koopa-rs-t0884-given-back
---

## Brief

`CALL "S" RETURNING T(2:3)` is refused ("a part of T cannot be after RETURNING"). T0884 found no page that forbids it. Research first (Micro Focus CALL, identifier rules; IBM Language Reference; the ISO drafts), then execute it in run, compiled and Java for the dialects whose pages allow it, or keep the refusal with the page that says so.

## Time

- 2026-12-29 07:33 → 07:41 grammar-engineer (with a part of T0884, GIV-091)
- 2026-12-29 08:29 → 10:20 grammar-engineer (the joined tree of nine tasks, together; here a share of it)

## Log

- 2026-12-29 07:41: researched and written on top of T0884, **not compiled, not tested, not committed** (no machine). Patch ~/.cobaltite/patches/batch294/t0936-on-t0884.patch, applies after t0884-review1.patch.

- 2026-12-29 09:06 Joined (02). worktree koopa-rs-join-calls-294, patches in ~/.cobaltite/patches/batch294/join-calls/joined/; not compiled.
- 2026-12-29 12:48 PM: closed, in main with 30275bd2e.

## Result

- Evidence: docs/evidence/README.md#part-after-returning. MF allows it (HRLHLHCLANU045F005; HRLHLHPDF804 has no exception), RM/COBOL too (LRM 12 p. 283); IBM forbids it (LR 6.4 p. 323), cobc 3.2 refuses it (measured).
- MF: run, compiled, Java and the call convention 1024 (run, compiled). Only the part is set, its start counts before the CALL. Rows GIV-058, GIV-080 to 090.
- Refused, not yet: a length which is only known at run time (GIV-087).

Affected: none which ran before: every such program was refused. IBM and GC stay refused, with the page or the measurement in the message.

Open:
- INVOKE ... RETURNING of a part and a length known only at run time: written in T1025. The class library of Personal COBOL 1.1 uses it 8 times (base.cbl:299, chararry.cbl:1075, ...), so it is valid.
- RM/COBOL is refused before the run for run.pointers and run.program-names, also `giving-rm`; execution.md says giving-rm is tested in run and compiled. Only the refusal is compared.

To run when a machine is up: as T0884, and pcw library refusals (unchanged by reading).

In the joined tree (branch join-calls-294, commit 30275bd2e): Joined. A part of a number after RETURNING gets characters in Java. returning-part-rm runs now with a rules file, returning-part-1024-mf gives a number, as text needs a prototype there.

## Notes for others

## Review 1 (PASS)

By reading, together with T0884 (last review there, points 5 to 8 are minor). Not compiled yet: related tests and precheck before the merge.

Points 5 to 7 done with review 2 of T0884 (07:49): GIV-084 and 088 have a Java test, GIV-094 is new, "not yet" for INVOKE is in execution.md and design/giving.md.
