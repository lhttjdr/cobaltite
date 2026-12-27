---
id: T0396
title: "MF directives: read text changes of the remaining cited pages (4.0->5.0, 5.0->6.0)"
owner: manual-researcher
priority: high
size: L
estimate_h: 5.0
actual_min: 18
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0396-mf-directive-texts
branch: t0396-mf-directive-texts
depends: T0395
claims: tools/mf-manuals
---

## Brief

The rest of the 299 cited pages of ja-editions-directives.tsv after T0395; split by letter range before dispatch.
Source: T0386 Result (tasks/T0386-mf-ja-editions-coverage.md, "Proposed split"), mf-ja-editions-differs.tsv, tools/mf-manuals/ja-editions-directives.tsv.

## Time

- 2026-12-27 04:05 → 04:20 manual-researcher (15 min, T0791 inside it)
- 2026-12-27 04:21 → 04:24 manual-researcher (3 min)

## Log

- 2026-12-26 16:57 pm: raised to high by the user (Micro Focus strict mode and differences between versions).

- 2026-12-24 pm: created from T0386's proposed split.

- 2026-12-27 04:05 pm: dispatched, code first (box off).

- 2026-12-27 04:20 manual-researcher: texts of 4.0, 5.0 and 6.0 compared by script, the pages which differ in meaning read; table written; CHECKREFMOD pages of 2.2 and 3.0 to 10.0 fetched. Research only, no code, no test run.
- 2026-12-27 04:32 manual-researcher: 97, 98, 99, C1, C5 to C8, 9I to 9K and BD read in 4.0, 5.0 and 6.0; table and patch refreshed.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Table: `tools/mf-manuals/ja-40-60-directive-changes.tsv` (worktree, not committed; `patches/T0396.patch`), with page, texts by release, what the code does and where. Most of 4.0 to 5.0 is a new translation of the same English text, most of 5.0 to 6.0 is "managed" becoming "JVM".

Differences which Cobaltite does not follow, for tasks:
1. HRCDRHCDIR53, PERFORM-TYPE of the mainframe types: from 5.0 the end of a section and of its last paragraph are different places, as the English of REUZE 6.0d says; Japanese 2.1 to 4.0 and older books say the same place. Refused at every level (cobaltite-runtime/src/performs.rs:49). Could run from level 20 on. Test: `perform_types` in cobaltite-interp/tests/micro_focus.rs at MF:5.0 and 4.0.
2. HRCDRHCDIR4N (from 5.0) and GUID-653C3E8B (2.1 to 11.0): with ODOSLIDE no boolean item after a table of variable length in the record, no item after such a table with boolean items; 4N also: no such table after a boolean item. No check found. Belongs to the work on USAGE BIT.
3. HRCDRHCDIR6Q, SSRANGE: "3" came with 3.0 (Cumulative Changes 12.0, What's New in 3.0); "2" is on the page from 5.0 only, no page tells when it came. Both are taken at every level (options.rs:4881, 4882). Test beside those of `value_missing_at_level`: "3" refused at MF:2.3.
4. HRCDRHCDIR21, COMP-6"3": on the page from 5.0; taken at every level (options.rs:4776). No effect, as COMP-6 items are refused. Same test.
5. HRCDRHCDIR3N, IDXFORMAT"16": documentary from 6.0; OPEN is refused (cobaltite-ir/src/files.rs:867). The page does not tell the format written, so the refusal may stay, with that reason.
6. HRCDRHCDIR2I, UDI007: the English REUZE rhcdir2i gives DBCS"3" (Dialect) as the default. To add to `searched`; may settle the point.
7. HRCDRHCDIR2L, DEFAULTBYTE"255": forbidden from 5.0 only; the message is that of 5.0 at every level (options.rs:4734).
8. HRCDRHCDIR5A, PROTECT-LINKAGE: not supported on UNIX (from 5.0); the refusal does not say so.

9. HRCDRHCDIRC1, PCOMP: from 6.0 the page says "Windows only"; refused at every level (options.rs:5366), only the reason could name it.

Read with no difference to follow: 97, 98, 99 (the code follows the dialects by product), 9I, 9J, 9K, BD, C5 to C8.

Left out: the other pages for .NET and JVM (script only), editions for Visual Studio (not compared).


## Notes for others
- 2026-12-25 00:45 pm: from T0398: CHECKREFMOD "JVM only" for 3.0-10.0 rests on the 11.0 page only; check those pages.
- 2026-12-27 04:20 manual-researcher: answered by the pages of GUID-874F9C72 themselves, now in reference/: no restriction in 2.2, managed only in 3.0 to 5.0, JVM only and NOZEROLENGTH from 6.0 to 10.0. The code is right.
