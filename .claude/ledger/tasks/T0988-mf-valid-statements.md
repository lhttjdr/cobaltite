---
id: T0988
title: Micro Focus - valid statements of vendor examples which are refused
short: MF 有效语句被拒绝
state: review
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0988-mf-statements
branch: t0988-mf-statements
depends: [T0965]
claims: [crates/cobaltite-ir statements, Cobol.kg]
progress: 20
batch: 294
---

## Brief

EXIT PROGRAM RETURNING a pointer (HRLHLHEXAM04), EXHIBIT NAMED, also qualified (HRLHLHPDF906), ASSIGN TO DISK FROM data-name, CURRENCY SIGN with PICTURE SYMBOL Q and the euro sign, JSON WITH DETAIL. Evidence and expected result: ~/.cobaltite/patches/examples/micro-focus.tsv (column 7) and tasks/T0965. Try it on the newest build first. Pages cited by a test are mirrored to reference/ first.

## Cases

`design/mf-statements.md` and `design/cases/mf-statements.tsv` (MFS-001 to 076) in the worktree, not committed, no code.

## Log

- 2026-12-29 07:10 Case table and design page written; waits for the review of the table.
- 2026-12-29 07:10 Today was tried by hand with target/debug/cobaltite of 00:53, before batch 292; EXIT PROGRAM RETURNING a pointer runs on main since then (GIV-010), read only.
- 2026-12-29 07:10 The rows cite pages which are mirrored in the worktree of T0989 (editions.tsv, SHA256SUMS): this branch goes on top of that one.
- 2026-12-29 07:10 MFD-28 (test exhibit_and_trace_with_outdd...) asserts that EXHIBIT is refused also with NOOUTDD: it changes with the code.
- 2026-12-29 07:10 DISK FROM a qualified name needs Cobol.kg (diskClause): golden full.
- 2026-12-29 07:11 PM: table in review; MFS-033 (HRLHLHEXAM03) should run, decided after the review; CBL_ALLOC_MEM is T1009; the open EXHIBIT points go to the researcher.

## Time

- 2026-12-29 06:56 → 2026-12-29 07:10 runtime-engineer

## Result

Design only so far. Blocked on the review of the table.

## Notes for others
