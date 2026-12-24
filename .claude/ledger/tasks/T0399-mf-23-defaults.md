---
id: T0399
title: "MF 2.3: directive defaults by version (PRESERVECASE, FASTINIT, SOURCE-ENCODING)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 22
progress: 85
state: running
worktree: ../koopa-rs-t0399-mf-23-defaults
branch: t0399-mf-23-defaults
depends: T0398 (same file)
started: 2026-12-25 01:13
updated: 2026-12-25 01:36
claims: crates/cobaltite-rules/src/options.rs and its tests
---

## Brief

Area B: NOPRESERVECASE in 2.3 (C9); NOFASTINIT in 2.3-2.3U2, FASTINIT from 3.0 (GUID-4ADDAE29); SOURCE-ENCODING OEM up to 2.3U1, ANSI from 2.3U2 (GUID-8D8BB85B); and the other default rows of the tsv.
Source: T0395 Result (tasks/T0395-mf-directives-23-text.md, test names per area) and tools/mf-manuals/ja-23-directive-changes.tsv (branch t0395-mf-directives-23, merged in batch 240). Needs MF:2.3U1/2.3U2 from T0389. Tests name the page IDs; docs text in the new docs layout (en/zh/ja) and the compatibility rows.

## Time
- 2026-12-25 01:13 → 01:35 runtime-engineer (22 min)
- 2026-12-25 01:43 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0395's proposed areas.
- 2026-12-25 01:15 runtime-engineer: read T0395/T0398 Results, tsv; checked C9 of 2.1 (also NOPRESERVECASE, English), fetched GUID-4ADDAE29 of ED21/ED22/ED22U1/ED22U2 (all NOFASTINIT; copies in main reference/, README row + 4 SHA256SUMS lines); grep: no FASTINIT in any MF book before ED/VC (levels <16).
- 2026-12-25 01:25 runtime-engineer: options.rs: nopreservecase_by_default (16, 17, products < 2.3U1), nofastinit_by_default (levels <= 18; none before 16), oem_source_by_default (16, 17, products < 2.3U2), arithmetic_not_in_set (16, 17 but 2.1; refused in apply for a given ARITHMETIC in any $SET, not one set by DIALECT); CHECKREFMOD 2.2-2.3 = UDI008 (unspecified/directives.toml, no values, Effect::Unsettled); keeps_links/own_switches decoupled from fast_init; T0398 nits fixed. GUID-4ADDAE29 removed from manual_pages_exempt.tsv.
- 2026-12-25 01:26 runtime-engineer: EC2 run 1: check 0 warnings; rules lib 72/74 (2 own tests: DIALECT"OSVS" refused for NOANS85, DIALECT"ENTCOBOL" refused for COBFSTATCONV at every level), rules unspecified docs row missing (expected), java unspecified needed regeneration; interp micro_focus 167/167, micro_focus_dbcs, programs, objects, pcw, national, communication, unspecified_markup all ok; micro_focus_defaults 4/5 (ENTCOBOL again).
- 2026-12-25 01:32 runtime-engineer: DIALECT"ENTCOBOL" is always refused (COBFSTATCONV), so its PRESERVECASE path was dead code: removed, documented, tests assert the refusal instead; DIALECT"MF" used in the ARITHMETIC test. Docs en/zh/ja: unspecified-behaviour (UDI008 row+bullet, count 220/UDI 3), compatibility README (rows 2.1-2.3 "directive defaults", paragraph), options.md (NOPRESERVECASE, SOURCE-ENCODING default, ARITHMETIC $SET), execution.md (FASTINIT default, page now here), option-effects.md (UDI008), dialect-versions.md, evidence/micro-focus.md (defaults followed, T0399 fetch record, T0398 search record). Unspecified.java: 3 UDI008 rows written by hand in the generator's format (run 1's regeneration was not copied back).
- 2026-12-25 01:34 runtime-engineer: run 2 failed to connect: box stopped by the idle check at 01:31 (pm log). Not committed (tests of the fixes not run). Progress 85% by brief steps (code, tests, docs done; verification run and commit left). Remaining ~15 min of box time.

## Result

Blocked on the box (stopped 01:31); code and docs done in the worktree, uncommitted.
- Run when the box is up: `cargo check --locked --workspace --tests`; `cargo test --locked --no-fail-fast -p cobaltite-rules`; `-p cobaltite-interp --test micro_focus_defaults --test micro_focus --test micro_focus_dbcs`; `-p cobaltite-java --test unspecified --test micro_focus` (if Unspecified.java differs, regenerate with COBALTITE_WRITE_UNSPECIFIED=1 and copy back); `-p cobaltite-semantics --test options`. Then commit.
- New tests: options.rs micro_focus_defaults_by_product_hrcdrhcdirc9_guid_4addae29_guid_8d8bb85b, micro_focus_arithmetic_not_in_set_2_2_hrcdrhcdir1a, micro_focus_checkrefmod_reason_by_product_guid_874f9c72 (UDI008 at default, unguaranteed by code and default, measured by name); interp tests/micro_focus_defaults.rs (5 program tests incl. UDI008 at default and non-default levels); java micro_focus initialize_of_tables_without_fastinit_2_3_guid_4addae29.
- Open: levels 12-15 have XML GENERATE but no PRESERVECASE directive; preserves_case stays true there (no page read). DIALECT"MF" in $SET at 2.x still sets FASTINIT from the 11.0 list (T0401).

## Notes for others
- 2026-12-25 01:35 runtime-engineer: PM: blocked only on the box; ~15 min of tests, then commit (commands under Result).
- 2026-12-25 01:35 runtime-engineer: T0401: DIALECT"MF" at MF:2.1-2.3U2 sets FASTINIT from the 11.0 list (B7 of 2.x does not), which now differs from the 2.x default NOFASTINIT; DIALECT"ENTCOBOL" is refused at every level (COBFSTATCONV), so the C9 "PRESERVECASE with DIALECT ENTCOBOL" cannot arise until that changes.
- 2026-12-25 01:35 runtime-engineer: T0387 / merge: both touch crates/cobaltite-java/src/Unspecified.java (generated) and unspecified/directives.toml is mine (UDI008); on conflict regenerate with COBALTITE_WRITE_UNSPECIFIED=1.
- 2026-12-25 00:45 pm: from T0398: also ARITHMETIC "$SET: 不可" on the 2.2/2.2U1 pages (area A row left out of T0398).
- 2026-12-25 00:49 pm: from T0388: remove GUID-4ADDAE29 (FASTINIT) from manual_pages_exempt.tsv when its test is added; docs (evidence/micro-focus.md #mf-amc-ja-editions, dialect-versions.md) list these defaults as gaps: update them.
- 2026-12-25 00:55 pm: from T0398: register the 2.3 CHECKREFMOD reason (the 2.3 page does not say what a failed check does) as an unspecified point (policy), instead of the plain refusal.
- 2026-12-25 00:56 pm: from T0398 review nits: fix the "no page tells" comments at options.rs:1584 and in the doc comment of micro_focus_dbspace_set_anywhere_until_2_3_hrcdrhcdir2j; add the pages searched (three cyadir, HHBUCHCOMP08, HRCDRHCDIR0D 3.0-10.0) to docs/evidence/micro-focus.md.
