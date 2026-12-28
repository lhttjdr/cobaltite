---
id: T0985
title: Micro Focus: P64 is the default on 64-bit UNIX, docs and run take NOP64
short: MF：64 位 UNIX 上默认 P64
state: ready-to-merge
priority: high
size: S
estimate_h: 3
owner: manual-researcher
worktree: ../koopa-rs-t0985-p64
branch: t0985-p64
started: 2026-12-29 06:22
updated: 2026-12-29 06:35
depends: []
claims: [docs/evidence/micro-focus.md, later crates/cobaltite-rules]
progress: 100
batch: 294
---

## Brief

docs/ has NOP64 as the default, but HRCDRHCDIR92 makes P64 the default on UNIX with cob64 or COBMODE=64. RETURN-CODE and pointers then have 8 bytes (layouts, CALL parameters, ADDRESS OF, INDEX items, status of a run). First research: every version from 2.1 on (manual, release notes, sizes of USAGE POINTER, RETURN-CODE, PROCEDURE-POINTER, sample makefiles); what cob, cob32, cob64 and COBMODE say; then what a run of Cobaltite has to choose by default and how the user says it. Report the conclusion with page ids and the programs whose result would change; implementation is a task of its own.

## Log

## Time
- 2026-12-29 06:22 → 06:35 manual-researcher

## Result
Evidence: docs/evidence/micro-focus.md#mf-p64-default, commit 9bb6cfde1 in t0985-p64 (versions, sizes, programs, search).

- UNIX, 2.1 and later: P64 is the default unless cob32 / COBMODE=32. For 2.1 to 6.0 the 64-bit default mode is an inference from "R4 and earlier 32-bit" (hex1742951384637_1), read directly from 7.0 on.
- Windows and Server Express: NOP64 stays the default.
- Proposal for the implementation (own task): with platform = "unix" and level 16 or above, or MF without a level, P64 counts before all given directives, so XOPEN, RTNCODE-SIZE and NOP64 win. platform = "windows": NOP64. Without a platform: as for DBCS at level 11, refuse only where the size of addresses matters (pointers, LENGTH OF RETURN-CODE, RETURN-CODE beyond 4 bytes, BY VALUE over 4 bytes, $IF P64) and name platform / P64 / NOP64. This last point is a decision of the PM. Up to level 15 unchanged.
- To correct then (en, zh, ja): option-effects.md ("NOP64, the default"), README.md note 20, semantic-rules.md, using/status.md; comments of rules/MF.toml and options/mf.rs. Today platform = "unix" alone runs with 4 bytes.
- Tests to pin: options.rs (default by platform and level, HRCDRHCDIR92, sfv1742952353399; XOPEN and RTNCODE-SIZE after it, HRCDRHCDIR5S); a run of the example of HHCLCHCALL12 in run, compiled and Java; LENGTH OF a group with a pointer (wxl1742952461947); RETURN-CODE 5000000000 (HRCDRHCDIR5S); BY VALUE S9(18) COMP-5 (HRLHLHPDF804); $IF P64 SET (fnw1742952544182).
- New pages for reference/: /home/demo/.cobaltite/patches/batch294/reference/visual-cobol-12.0-eclux-en (14 files).

## Notes for others
