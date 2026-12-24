---
id: T0399
title: "MF 2.3: directive defaults by version (PRESERVECASE, FASTINIT, SOURCE-ENCODING)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0399-mf-23-defaults
branch: t0399-mf-23-defaults
depends: T0398 (same file)
claims: crates/cobaltite-rules/src/options.rs and its tests
---

## Brief

Area B: NOPRESERVECASE in 2.3 (C9); NOFASTINIT in 2.3-2.3U2, FASTINIT from 3.0 (GUID-4ADDAE29); SOURCE-ENCODING OEM up to 2.3U1, ANSI from 2.3U2 (GUID-8D8BB85B); and the other default rows of the tsv.
Source: T0395 Result (tasks/T0395-mf-directives-23-text.md, test names per area) and tools/mf-manuals/ja-23-directive-changes.tsv (branch t0395-mf-directives-23, merged in batch 240). Needs MF:2.3U1/2.3U2 from T0389. Tests name the page IDs; docs text in the new docs layout (en/zh/ja) and the compatibility rows.

## Time

## Log

- 2026-12-25 pm: created from T0395's proposed areas.

## Result

## Notes for others
- 2026-12-25 00:45 pm: from T0398: also ARITHMETIC "$SET: 不可" on the 2.2/2.2U1 pages (area A row left out of T0398).
- 2026-12-25 00:49 pm: from T0388: remove GUID-4ADDAE29 (FASTINIT) from manual_pages_exempt.tsv when its test is added; docs (evidence/micro-focus.md #mf-amc-ja-editions, dialect-versions.md) list these defaults as gaps: update them.
- 2026-12-25 00:55 pm: from T0398: register the 2.3 CHECKREFMOD reason (the 2.3 page does not say what a failed check does) as an unspecified point (policy), instead of the plain refusal.
- 2026-12-25 00:56 pm: from T0398 review nits: fix the "no page tells" comments at options.rs:1584 and in the doc comment of micro_focus_dbspace_set_anywhere_until_2_3_hrcdrhcdir2j; add the pages searched (three cyadir, HHBUCHCOMP08, HRCDRHCDIR0D 3.0-10.0) to docs/evidence/micro-focus.md.
