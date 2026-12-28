---
id: T0695
title: Micro Focus - indexed files of IDXFORMAT"21" in our own format, with a warning (split d)
short: IDXFORMAT"21"
state: review
worktree: ../koopa-rs-t0695-idxformat-21
branch: t0695-idxformat-21
priority: high
owner: runtime-engineer
size: M
estimate_h: 8
actual_min: 28
progress: 25
depends: [T0693]
---

## Brief

As IDXFORMAT 0 and 8 do now. The warning says that files of a real RM/COBOL or Visual COBOL cannot be read or written; such a file is told by its content and refused, never overwritten.

Evidence: tasks/T0687-rm-file-formats-research.md, Result. Tests name the page IDs; docs in three languages.

## Time

- 2026-12-29 06:49 → 07:18 runtime-engineer (part of it for T0794)
- 2026-12-29 07:18 → 07:21 runtime-engineer: evidence search

## Log

- 2026-12-26 17:26 pm: created from the split of T0598.
- 2026-12-29 07:18 runtime-engineer: case table and design page written, handed over for a review; no code since the draft.

## Added (pm, 2026-12-29 06:51)
KEYCHECK and NOKEYCHECK (MDR-353, 354; tasks/T0967 defects 4 and 25): READ or START by a key the file does not have gives 39, not 00. For this the file must know its keys. Decide it with the format: a header of its own, or a file beside it; existing files without it are read as now, and the guide says so.

## Cases (2026-12-29 07:18, for a review before the code)

- `design/indexed-file-format.md` and `design/cases/indexed-file-format.tsv` (IXF-001 to 114) in the worktree, not committed. No row has a test yet.
- The code in the worktree is the older draft for IDXFORMAT"21" only, not compiled. It accepts 21 in every release; the table refuses it before 2.2 Update 2.
- To decide: the record in the data file (chosen) or in a file beside it; no record added to existing files; NOKEYCHECK done instead of refused, in Java too.
- Tests on main which change: FILES-040 to 042, 284, 285; FBR-044 (one SELECT names fewer keys: 39 when the file has the record); every test that compares the bytes of an indexed file.
- Found beside it: in Server Express 4.0 the entry IDXFORMAT of extfh.cfg wins over the directive (mgdirs); `Handler::refused_open` lets the directive win in each release (IXF row, defect by reading).
- With KEYCHECK the work is larger than size S.

## Evidence (2026-12-29 07:21)

docs/evidence/micro-focus.md#mf-keys-of-an-indexed-file in the worktree, not committed. For the rows after the review:
- IXF-029: 00 by the pages (one kind of key without IXNUMKEY); none names the status.
- IXF-049: settled, 46.
- IXF-058: 39 with the default settings; Server Express 1.0 by taking its ON/OFF text as a misprint. NOKEYCHECK with the configuration at its default there: not settled.
- IXF-111 is T1015: row changed to `defect`, not yet, with its reason. No other row changed.
