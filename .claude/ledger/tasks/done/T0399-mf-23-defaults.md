---
id: T0399
title: "MF 2.3: directive defaults by version (PRESERVECASE, FASTINIT, SOURCE-ENCODING)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 26
progress: 100
state: merged
commits: [f5d589349, c21f16f83]
worktree: ../koopa-rs-t0399-mf-23-defaults
branch: t0399-mf-23-defaults
depends: T0398 (same file)
started: 2026-12-25 01:13
updated: 2026-12-25 01:52
claims: crates/cobaltite-rules/src/options.rs and its tests
---

## Brief

Area B: NOPRESERVECASE in 2.3 (C9); NOFASTINIT in 2.3-2.3U2, FASTINIT from 3.0 (GUID-4ADDAE29); SOURCE-ENCODING OEM up to 2.3U1, ANSI from 2.3U2 (GUID-8D8BB85B); and the other default rows of the tsv.
Source: T0395 Result (tasks/T0395-mf-directives-23-text.md, test names per area) and tools/mf-manuals/ja-23-directive-changes.tsv (branch t0395-mf-directives-23, merged in batch 240). Needs MF:2.3U1/2.3U2 from T0389. Tests name the page IDs; docs text in the new docs layout (en/zh/ja) and the compatibility rows.

## Time
- 2026-12-25 01:13 → 01:35 runtime-engineer (22 min)
- 2026-12-25 01:43 → 01:45 runtime-engineer (2 min)
- 2026-12-25 01:50 → 01:52 runtime-engineer (2 min)
- 2026-12-25 01:45 → 01:49 reviewer (4 min)

## Log

- 2026-12-25 pm: created from T0395's proposed areas.
- 2026-12-25 01:15 runtime-engineer: read T0395/T0398 Results, tsv; checked C9 of 2.1 (also NOPRESERVECASE, English), fetched GUID-4ADDAE29 of ED21/ED22/ED22U1/ED22U2 (all NOFASTINIT; copies in main reference/, README row + 4 SHA256SUMS lines); grep: no FASTINIT in any MF book before ED/VC (levels <16).
- 2026-12-25 01:25 runtime-engineer: options.rs: nopreservecase_by_default (16, 17, products < 2.3U1), nofastinit_by_default (levels <= 18; none before 16), oem_source_by_default (16, 17, products < 2.3U2), arithmetic_not_in_set (16, 17 but 2.1; refused in apply for a given ARITHMETIC in any $SET, not one set by DIALECT); CHECKREFMOD 2.2-2.3 = UDI008 (unspecified/directives.toml, no values, Effect::Unsettled); keeps_links/own_switches decoupled from fast_init; T0398 nits fixed. GUID-4ADDAE29 removed from manual_pages_exempt.tsv.
- 2026-12-25 01:26 runtime-engineer: EC2 run 1: check 0 warnings; rules lib 72/74 (2 own tests: DIALECT"OSVS" refused for NOANS85, DIALECT"ENTCOBOL" refused for COBFSTATCONV at every level), rules unspecified docs row missing (expected), java unspecified needed regeneration; interp micro_focus 167/167, micro_focus_dbcs, programs, objects, pcw, national, communication, unspecified_markup all ok; micro_focus_defaults 4/5 (ENTCOBOL again).
- 2026-12-25 01:32 runtime-engineer: DIALECT"ENTCOBOL" is always refused (COBFSTATCONV), so its PRESERVECASE path was dead code: removed, documented, tests assert the refusal instead; DIALECT"MF" used in the ARITHMETIC test. Docs en/zh/ja: unspecified-behaviour (UDI008 row+bullet, count 220/UDI 3), compatibility README (rows 2.1-2.3 "directive defaults", paragraph), options.md (NOPRESERVECASE, SOURCE-ENCODING default, ARITHMETIC $SET), execution.md (FASTINIT default, page now here), option-effects.md (UDI008), dialect-versions.md, evidence/micro-focus.md (defaults followed, T0399 fetch record, T0398 search record). Unspecified.java: 3 UDI008 rows written by hand in the generator's format (run 1's regeneration was not copied back).
- 2026-12-25 01:34 runtime-engineer: run 2 failed to connect: box stopped by the idle check at 01:31 (pm log). Not committed (tests of the fixes not run). Progress 85% by brief steps (code, tests, docs done; verification run and commit left). Remaining ~15 min of box time.
- 2026-12-25 01:45 runtime-engineer: box up again (PM). Run 2: check 0 warnings; Unspecified.java regenerated = hand rows (identical); java unspecified 2/2; rules 15 binaries all ok (lib 74/74, unspecified 19/19, manual_pages 3/3, docs_contents 3/3); interp micro_focus 167/167, micro_focus_dbcs 43/43, micro_focus_defaults 5/5; java micro_focus initialize_of_tables 2/2; semantics options 10/10. Committed f5d589349. Progress 100%.

- 2026-12-25 01:49 reviewer: REVIEW f5d589349 (main...HEAD): PASS, no must-fix. Checked: defaults by level/product (16/17; 18 = 2.3U2; 2.2U2/2.3 via product_before) agree with HRCDRHCDIRC9, GUID-4ADDAE29 (the 4 new pages are on disk, hashes match the SHA256SUMS rows), GUID-8D8BB85B; ARITHMETIC refusal reached by programs in $SET (BeforeAll/Between/InProgram), taken from outside; UDI008 reached by a program at default and 3 non-default levels; keeps_links/own_switches decoupling keeps old behaviour; docs en/zh/ja, compat rows, exempt row removed. Nits: (1) basis of plain INITIALIZE before level 16 stated too strongly in options.rs nofastinit_by_default doc and docs/evidence/micro-focus.md (en/zh/ja) "grep: no book names FASTINIT (SX 1.0-6.0, NE 3.0-6.0 ...)": reference/ has no directive book of levels 13-15 (missing_at_level says so) and 13 old-book PDFs are not greppable; the real basis is levels <=12 cyadir (no FASTINIT) + LR "elementary FILLER data items are not affected" (OC4.1 lrpdf9.htm) and level 16 NOFASTINIT, with 13-15 by the existing 12-and-16 convention: reword and cite the LR page. (2) execution.md (en/zh/ja) "no such directive before level 16": same (13-15 unknown, refused as such). (3) checkrefmod_refused unreachable! on Accept is a latent panic if UDI008 ever gets a value; acceptable as an internal invariant with its comment.
- 2026-12-25 01:52 runtime-engineer: review nits 1-2 fixed (options.rs doc comment; evidence/micro-focus.md, execution.md, dialect-versions.md en/zh/ja: basis = cyadir up to 12 + OC 4.1 lrpdf9.htm "elementary FILLER data items are not affected", 13-15 by the 12-and-16 rule; grep claim dropped). EC2: check -p cobaltite-rules --tests clean; manual_pages 3/3, docs_contents 3/3. Commit c21f16f83. Nit 3 left as asked.

## Result

Commit f5d589349 on t0399-mf-23-defaults; all related tests green (see Log 01:45).
- Commands run: `cargo check --locked --workspace --tests`; `cargo test --locked --no-fail-fast -p cobaltite-rules`; `-p cobaltite-interp --test micro_focus_defaults --test micro_focus --test micro_focus_dbcs`; `-p cobaltite-java --test unspecified --test micro_focus` (if Unspecified.java differs, regenerate with COBALTITE_WRITE_UNSPECIFIED=1 and copy back); `-p cobaltite-semantics --test options`. Then commit.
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
- 2026-12-25 01:45 pm: verified f5d589349 (trailer, clean tree, 29 files). Review dispatched. Note for batch 242: Unspecified.java conflicts with T0387 -> regenerate with COBALTITE_WRITE_UNSPECIFIED=1.
- 2026-12-25 01:52 pm: verified c21f16f83 (nits 1-2, docs/comment only); ready-to-merge for batch 242.
- 2026-12-25 02:02 pm: merged in batch 242 (main 6fc7a3406, pushed): 3234 passed, golden 3/3, NIST Java 384/387/386, compiled 392/403/403, oracle 84, mq 21.
