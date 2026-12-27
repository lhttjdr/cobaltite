---
id: T0491
title: "Server Express 4.0 SP1 GIF byte census (T0464-i)"
owner: manual-researcher
priority: high
size: M
estimate_h: 2.5
actual_min: 8
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0396-mf-directive-texts
branch: t0396-mf-directive-texts
depends: 
claims: tools/mf-manuals, reference/micro-focus SE 4.0 SP1
---

## Brief

Subtask T04910 of the split in tasks/T0464-mf-grammar-strict-gaps.md (Result, "Proposed split", 2026-12-25 11:49). Read that section for the gaps, files and tests of this subtask. Priority by the 2026-12-25 rule (.claude/rules/priorities.md).

## Time

- 2026-12-27 04:24 → 04:32 manual-researcher (8 min)

## Log

- 2026-12-26 16:57 pm: raised to high by the user (Micro Focus strict mode and differences between versions).

- 2026-12-25 pm: created from the T0464 split.

- 2026-12-27 04:32 manual-researcher: byte and ink census of the English (449) and Japanese (432) pictures, 94 + 19 read by eye; table and evidence paragraphs written. No code, no test run, not committed.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Files (worktree, not committed; `patches/T0491.patch`): `crates/cobaltite-parser/tests/diagrams/mf-sx40sp1-reading.tsv`, `docs/evidence/micro-focus.md` in three languages (outside the claims, but named in T0464 part i).

English book: 399 same, 12 differs, 38 no spec. The level 12 pictures are those of the specs of 2.1 to 4.0.

For tasks:
1. >>IF, >>ELSE, >>END-IF, >>EVALUATE, >>WHEN, >>END-EVALUATE are documented in the older books of levels 11 and 12 (list in the evidence note, anchor mf-conditional-compilation-before-5), not in Net Express 5.0 to Enterprise Developer 4.0, again from 5.0. Flagged at every level below 20 (Directives.kg:55 to 72). To decide: take them unflagged at MF:11 and MF:12. Level 12 is shared with Net Express 5.0 and Server Express 5.0, which lack them. Tests: dialects.rs:6618 (asserts the warning at MF:19 only, stays true), new cases at MF:11 and MF:12 naming lrcomp.htm of NE 3.0 and lhcomp04/lhcomp09 of SX 4.0 SP1. >>DEFINE is in none of these books and stays flagged.
2. >>REPOSITORY UPDATE (lhcomp0b, lhcomp21.gif): no spec and no mark of level (Directives.kg:198); in the same old books, in none later.
3. WITH PICTURE SYMBOL (lhpdf204) at level 12: accepted without a mark; the spec of 2.1 to 3.0 lacks it. Nothing valid is flagged.
4. Wiring level 12 into the specs belongs to T0441.

Object COBOL 4.1 (268 GIFs) not done: a later separate task by T0464 part i.

## Notes for others
