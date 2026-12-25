---
id: T0389
title: "MF versions 2.3U1 and 2.3U2 (MF:2.3U1, MF:2.3U2) with what differs: DBSPACE\"MIXED\" only from 2.3 U1; NODBCS default in 2.3"
owner: runtime-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 47
progress: 100
state: merged
started: 2026-12-24 23:16
finished: 2026-12-25 00:14
updated: 2026-12-25 00:26
commits: [3ab52f2ea, a9898beee]
worktree: ../koopa-rs-t0389-mf-23-updates
branch: t0389-mf-23-updates
depends: []
claims: crates/cobaltite-rules/src/lib.rs (MICRO_FOCUS_PRODUCTS), crates/cobaltite-rules/src/options.rs (DBSPACE/DBCS by version), their tests; no docs/** until T0343 merges; extended (unclaimed by running/review tasks, checked 23:30): crates/cobaltite-grammars/src/dialects.rs (MF versions, MF_VERSIONS, MF_LEVELS), crates/cobaltite-parser/src/detect.rs (Set u64->u128), crates/cobaltite-parser/tests/dialects.rs, crates/cobaltite-interp/tests/micro_focus_dbcs.rs, crates/cobaltite-rules/tests/mf_directives.rs
---

## Brief

The `--dialect MF:<version>` / `dialect = "MF:<version>"` setting knows 2.1, 2.2, 2.2U1, 2.2U2 and 2.3 (crates/cobaltite-rules/src/lib.rs MICRO_FOCUS_PRODUCTS), but not the Updates of 2.3. T0385 found (tasks/T0385-mf-23j-manuals-nchar.md, Result):
- DBSPACE"MIXED" first appears in 2.3 Update 1. ED 2.3 has no MIXED, and its $SET is 「任意」 (HRCDRHCDIR2J in manuals/ED23/html against ED23U1/html). Local copies are in reference/micro-focus/visual-cobol-2.3-ja/.
- The DBCS default in VC 2.3 Update 2 is NODBCS (HRCDRHCDIR2I). 11.0 says DBCS"3" on Windows and NODBCS on UNIX.
Do:
1. Add MF:2.3U1 and MF:2.3U2. Check the MFLEVEL of each against the manuals, the way 2.2U1/2.2U2 were done (see their tests in options.rs:4461 and 5012). Make MF:2.3 mean the base release.
2. Refuse DBSPACE"MIXED" under MF:2.3 and earlier, with a message naming HRCDRHCDIR2J of ED 2.3. Accept it from 2.3U1. Test it at the place, through a program.
3. The DBCS default for 2.3 and 2.3Ux: check how the default is chosen today (LANGLEVEL/DBCS"3" on Windows, compatibility notes on HRCDRHCDIR4E) and make the 2.3 versions follow HRCDRHCDIR2I. Test it.
4. Look for other directives whose pages differ between ED23, ED23U1 and VC23U2. T0386 is auditing all editions; for this task, a hash or size diff of the HRCDRH* pages in those three books is enough. List the differences in the Result. Implement only clear ones; the PM splits the rest.
5. Docs: docs/** is held by T0343 until it merges. Write the text for compatibility.md (the version table: 2.3U1 and 2.3U2 rows) and dialect-versions under "Docs to apply" in the task file.
Done:
- related tests green on EC2 (cobaltite-rules, and the interp/parser tests with MF:2.x);
- 0 new warnings;
- committed.
The PM starts the box. Write the code first.

## Time
- 2026-12-25 00:15 → 00:35 rules-reviewer (review, 20 min, not counted in actual_min of the author)

## Log

- 2026-12-24 pm: created after the user asked to select 2.3 with its Update number; dispatched.
- 2026-12-24 23:20 runtime-engineer: fetched HRCDRHCDIR2I/2P/B7/4E/0W of ED23, ED23U1, VC23U2 (and 2I of ED21..VC110, B7/2P of ED21..VC40, HHBUCHCOMP09 of the three): MFLEVEL max 18 in all three; DBCS default NODBCS with no platform in 2.1-4.0, "DBCS\"3\"(Windows) or NODBCS(UNIX)" from 5.0; DIALECT"MF" default and sets DBCS"3" in all 2.1-4.0.
- 2026-12-24 23:25 runtime-engineer: reserved words: HRLHLHARES01U005 MF column of ED23U1 = VC23U2 = words/mf/3.0.txt minus ALLOCATE/FREE/JSON/END-JSON (19); HRLHLHARES04 identical in all three (55 words). So 2.3U1/2.3U2 take table 3.0 (at 18). Needed grammar change: products must be in the grammar version list, else MF:2.3U1 is not a dialect.
- 2026-12-24 23:28 runtime-engineer: HHBUCHCOMP09 of ED23U1/VC23U2: a rejected cobol.dir directive stops compilation (as 3.0+), ED23 says it goes on. passes_over_rejected_in_cobol_dir now false for 2.3U1, 2.3U2 and plain 18.
- 2026-12-24 23:30 runtime-engineer: detector bitset u64 had exactly 62 versions (assert < 64); 2 more = 64 -> widened to u128.
- 2026-12-24 23:35 runtime-engineer: fetched all 349 pages linked from HRCDRHCDIR0W in the three books (scratch); field diff (syntax tokens, default, $SET) in Result. Code done, not committed (PM: no commit until tests pass). progress 75 (steps 1-4 coded + docs text; tests on EC2 left).
- 2026-12-24 23:47 runtime-engineer: box up (PM, 23:41). Run 1 (before UDI007): check 0 warnings; rules+grammars+parser and interp/semantics subsets: 45 result lines, 1 failure (mf_directives rejected_directive: bare NATIONAL at 2.3U2 is refused as at the last level, my test expected empty) -> test fixed to compare with MF.
- 2026-12-24 23:55 runtime-engineer: user decision via PM: DBCS default of 2.1-4.0 -> registry point. Added UDI007 unspecified.directives.dbcs-default-2x (unknown, MF, values 3/0, unguaranteed 3). Settings::dbcs_level_noticed decides it with rules.unspecified; IR Lowerer.dbcs_notice records the notice when a DBCS item needs the level (into program.unspecified_notices). Unspecified.java regenerated on EC2 (+3 rows) and copied back. Tests: rules options (default refusal text with UDI007; unguaranteed by code/default/prefix -> 3 + notice; measured refused; given level unaffected), interp micro_focus_dbcs (default refused with UDI007; unguaranteed runs and warns; measured refused; program without DBCS items gets no notice). Run 2: interp micro_focus_dbcs 42/42, java unspecified green after regeneration, rules green except docs_list_the_points_of_the_registry (needs the docs row; waiting for T0343 per PM).
- 2026-12-24 23:56 runtime-engineer: mf-assumed preset does not exist yet (T0377 planned); UDI007 has the unguaranteed choice, so T0377 can list it in the preset.
- 2026-12-25 00:14 runtime-engineer: merged main 6fed997bb (ff), Unspecified.java conflict taken from main and regenerated (+3 UDI007 rows); split.mjs --check 0 broken; docs applied en/zh/ja (unspecified-behaviour registry row + UDI007 bullet; compatibility rows 2.3 U1/U2 with ◐ source; national-dbcs; dialect-versions tables and directive differences). EC2: check 0 warnings; -p rules (incl. unspecified, manual_pages), grammars, parser, ir; interp micro_focus_dbcs, micro_focus, programs, national; semantics options; java unspecified: all green. Commit 3ab52f2ea.
- 2026-12-25 00:35 rules-reviewer: review of 3ab52f2ea: MUST-FIX (docs only). Code correct: boundaries (2.2U2/2.3 refuse MIXED+NATIONAL, 2.3U1 MIXED ok/NATIONAL refused, 2.3U2 and MF:18 all ok; cobol.dir pass-over only 16..18 before 2.3U1, 17 and 16 still pass), UDI007 tested at its place (interp micro_focus_dbcs) at default, unguaranteed and measured; u128 safe (literals infer Set, assert <= BITS); reserved ranges consistent with words/mf/3.0 capped at 18; local page copies confirm 2J (ED23 no MIXED, ED23U1 MIXED), 0W (NATIONAL in VC23U2/ED23U2 only), 2I (NODBCS no platform ED23/ED40, platform split VC50). Must fix: docs/using/input/README.md:528 (+zh/ja) still says cobol.dir pass-over at "levels 16 to 18" (MF:18 now ends compilation). Should fix: national-dbcs.md:79 and options.md:71/210/250 say DBSPACE"MIXED" accepted with no "from 2.3 Update 1"; HHBUCHCOMP09 of ED23U1/VC23U2 only in scratch, not in reference/ (T0388 to add with SHA256SUMS).

- 2026-12-25 00:26 runtime-engineer: review fixes a9898beee: PRT002 docs (input README, semantic-rules, lint; en/zh/ja) say passed over before 2.3 Update 1 and stop at 2.3U1/2.3U2/MF:18; DBSPACE"MIXED" "from 2.3 Update 1" in national-dbcs and options (3 places); 19 pages of ED23/ED23U1/VC23U2 stored in reference/micro-focus/visual-cobol-2.3-ja (README row, SHA256SUMS, sources.tsv). split --check 0 broken; EC2 -p cobaltite-rules 15/15 binaries green (manual_pages incl.), lint 8/8.

## Result
Committed 3ab52f2ea on t0389-mf-23-updates (main 6fed997bb + 1). Not done: the search record for docs/evidence/micro-focus.md (left for T0388, the docs follow-up of T0385).

Not committed (worktree koopa-rs-t0389-mf-23-updates, 11 files). Tests green on EC2 but docs_list_the_points_of_the_registry, which needs the docs row (Docs to apply); per PM, commit after T0343 has merged: merge main, add the row in en/zh/ja, rerun -p cobaltite-rules --test unspecified and --test manual_pages, commit.

Code:
- rules/lib.rs: MICRO_FOCUS_PRODUCTS += ("2.3U1",18), ("2.3U2",18) (HRCDRHCDIR4E of ED23U1, VC23U2 end at 18); new pub fn micro_focus_product_before(version, first) (same level, earlier in the table; a plain level is never before).
- rules/options.rs:
  - DBSPACE"MIXED" refused at levels < 18 and products before 2.3U1 (MF:2.1..MF:2.3), message names HRCDRHCDIR2J of Enterprise Developer 2.3; accepted at MF:2.3U1, 2.3U2, 18, 19+.
  - MF_CAME_WITH gets a first product: NATIONAL, COMMAND-LINE-LINKAGE, EBC-COL-SEQ refused at MF:2.2U2, 2.3, 2.3U1 (HRCDRHCDIR0W of VC23U2 has them, ED23/ED23U1 not); accepted at 2.3U2 and plain 18. (Before, MF:2.2U2 and MF:2.3 accepted them.)
  - dbcs_level: products 2.1..4.0 and plain 16..19 (stand for 2.2, 2.2U1, 2.3U2, 4.0): no DBCS/NODBCS given -> refused on every platform (page NODBCS, DIALECT"MF" sets DBCS"3"; HRCDRHCDIR2I/2P/B7). Since 23:55 this is the registry point UDI007 (refuse by default; unguaranteed -> DBCS"3" with a warning; measured refused). Windows DBCS"3" stays from 5.0 (level 20) on and for levels <=12.
  - passes_over_rejected_in_cobol_dir: false for 2.3U1, 2.3U2, plain 18 (HHBUCHCOMP09 of ED23U1, VC23U2).
- grammars/dialects.rs: MF versions += 2.3U1, 2.3U2 (table "3.0"); MF_LEVELS 18 -> 2.3U2 (latest of level 18; so --dialect MF:18 = MF:2.3U2: JOINING 13+, ATTRIBUTE 18, no TRANSACTION).
- parser/detect.rs: type Set = u128 (64 versions now).
Tests written (not yet run):
- rules options.rs: micro_focus_dbspace_mixed_from_2_3_update_1_hrcdrhcdir2j (new); levels test (2.3U1/U2 = 18, product_before); NATIONAL came-with by product; micro_focus_dbcs_levels (2.1..4.0, plain 16/18/19 refused on Windows/UNIX/None; 5.0, 20, 12 Windows Ok(3)).
- rules tests/mf_directives.rs rejected_directive_of_cobol_dir_hhbuchcomp09: MF:18 moved to "ends", MF:17 added to "passes", 2.3U1/2.3U2 end; NATIONAL passed over at 2.2U1/2.2U2/2.3, taken at 2.3U2.
- interp tests/micro_focus_dbcs.rs: dbspace_mixed_from_2_3_update_1_hrcdrhcdir2j (program refused at MF:2.3/2.2U2/2.1, runs "S" at 2.3U1/2.3U2), dbcs_default_of_2_3_hrcdrhcdir2i (PIC N refused on Windows at 2.3/2.3U1/2.3U2/4.0 without DBCS, runs with DBCS"3"; 5.0 lowers).
- parser tests/dialects.rs: version list; JOINING and BIT/BOOLEAN/GROUP-USAGE spans from 2.3U1; reserved_at for 2.3U1/2.3U2/18 (JOINING 13-18, ATTRIBUTE 18, no TRANSACTION, no JSON); TRANSACTION 7-18 at 2.3.
EC2 commands needed (worktree t0389-mf-23-updates):
- cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c
- cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-grammars -p cobaltite-parser 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"
- cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus_dbcs --test micro_focus --test programs --test national -p cobaltite-semantics --test options 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"
- cargo test --locked -p cobaltite-rules --test manual_pages
- the diagrams test (cobaltite-parser --test diagrams) is in -p cobaltite-parser; VERSIONS there was not extended (no spec claims 2.3U1/U2), so no overview regeneration.

Directive pages that differ between ED23, ED23U1 and VC23U2 (349 pages linked from HRCDRHCDIR0W; fields: syntax tokens, default, $SET; wording and IL/managed-only changes left out):
- Implemented: DBSPACE MIXED (2J, U1); NATIONAL, COMMAND-LINE-LINKAGE, EBC-COL-SEQ (U2 only); cobol.dir rejection (HHBUCHCOMP09, U1).
- Not implemented, for the PM to split:
  - DBSPACE $SET: 任意 (ED23) -> 初期 (U1/U2). ED23 allows $SET DBSPACE anywhere; we refuse it after the first program at all levels (safe, but message wrong for 2.3 and earlier). Check 2.1-2.2U2 too.
  - PRESERVECASE (C9) default: NOPRESERVECASE (or ENTCOBOL) in ED23 -> PRESERVECASE in U1/U2.
  - SOURCETABSTOP (CE) default "8" in ED23 -> "4" (IDE) or ... in U1; NOSOURCETABSTOP form appears in U1.
  - SIGN (61) default SIGN"ASCII" -> "SIGN"ASCII" and SIGN"TRAILING"" in U1.
  - DATACOMPRESS (2E), KEYCOMPRESS (40) default NODATACOMPRESS/NOKEYCOMPRESS -> DATACOMPRESS"0"/KEYCOMPRESS"0" (U1; probably same meaning).
  - PRINT-EXT (58): NOPRINT-EXT form and default NOPRINT-EXT in U1 (ED23: "no extension added").
  - ASSIGN-PRINTER (1E): empty "" value in syntax from U1.
  - COMP (1Z) U2: COMP"opt" syntax, default "NOCOMP and COMP"BINARY"".
  - INDD (3O) U2: "fname rsize rtype" parameters.
  - USE (74) U2: "$env-var" form.
  - SOURCE-ENCODING (GUID-8D8BB85B) default OEM (ED23/U1) -> ANSI (U2).
  - SOURCEFORMAT (63) default U2: VARIABLE for managed code.
  - RECURSECHECK (9I) default U2: "see description".
  - HRCDRHCDIRCU is LITLINK in ED23/U1 and PPLITLINK in U2 (page ID reused); XDB (80) and CICSECM (9K) not in the VC23U2 list (VC vs ED product, page of 9K still there).
  - $SET wording only: 8A "Yes"->"可能"; 56 PREPROCESS "最初".

## Docs to apply
- docs/unspecified-behaviour.md (en/zh/ja), the registry table, after UDI006 (the test docs_list_the_points_of_the_registry needs exactly this row):
  `| \`UDI007\` | \`unspecified.directives.dbcs-default-2x\` | unknown | MF | refuse, unguaranteed |`
  and in the section of the area directives: "UDI007: with 2.1 to 4.0 the DBCS page gives NODBCS on every platform but DIALECT\"MF\" sets DBCS\"3\" (HRCDRHCDIR2I, HRCDRHCDIR2P, HRCDRHCDIRB7); refused by default; unguaranteed takes DBCS\"3\" with a warning; no measured source for MF."
docs/compatibility.md (en; zh/ja the same), Micro Focus version table, rows after 2.3:
| 2.3 Update 1 | MF:2.3U1 | level 18; reserved words as 3.0 up to 18 (HRLHLHARES01U005 of ED23U1); DBSPACE"MIXED" from here (HRCDRHCDIR2J); NATIONAL, COMMAND-LINE-LINKAGE, EBC-COL-SEQ refused (came with 2.3 Update 2); a rejected directive in cobol.dir stops compilation (HHBUCHCOMP09); DBCS default refused, give DBCS or NODBCS (HRCDRHCDIR2I) | ◐ |
| 2.3 Update 2 | MF:2.3U2, MF:18 | as 2.3 Update 1, with NATIONAL, COMMAND-LINE-LINKAGE, EBC-COL-SEQ (HRCDRHCDIR0W of VC23U2) | ◐ |
and in the 2.3 row: "MF:2.3 is the base release: DBSPACE"MIXED" refused (HRCDRHCDIR2J of ED 2.3); MF:18 now means 2.3 Update 2". Rows 2.1-4.0: "DBCS default: the page gives NODBCS on every platform but DIALECT"MF" sets DBCS"3": refused without DBCS/NODBCS (HRCDRHCDIR2I, 2P, B7)".
docs/dialect-versions.md (en/zh/ja), Micro Focus list:
- "MF:2.3U1 and MF:2.3U2 are Visual COBOL / Enterprise Developer 2.3 Update 1 and 2, level 18 like 2.3 (HRCDRHCDIR4E of ED23U1, VC23U2). Their reserved-word table is that of 3.0 without the level-19 words (ALLOCATE, FREE, JSON, END-JSON), so they take words/mf/3.0 up to 18; their context-sensitive table (HRLHLHARES04) is that of 2.3. Level 18 alone stands for 2.3 Update 2."
- "What differs: DBSPACE"MIXED" first in 2.3 Update 1 (HRCDRHCDIR2J of ED23 vs ED23U1); NATIONAL, COMMAND-LINE-LINKAGE, EBC-COL-SEQ first in 2.3 Update 2 (HRCDRHCDIR0W of VC23U2); from 2.3 Update 1 a rejected cobol.dir directive stops compilation (HHBUCHCOMP09). The DBCS default is NODBCS with no platform in 2.1 to 4.0 and DBCS"3" (Windows)/NODBCS (UNIX) from 5.0 (HRCDRHCDIR2I)."
- Sources: amc.rocketsoftware.co.jp/manuals/ED23/html, ED23U1/html, VC23U2/Eclipse (ED23U2/html is 404).
docs/evidence.md: the search record above (pages fetched 2026-12-24; ED23U2 404; the 349-page field diff method).

## Notes for others
- 2026-12-24 23:43 pm: user decided: DBCS default 2.1–4.0 -> unspecified point (refuse; unguaranteed/mf-assumed DBCS"3" WARN); MF:18 = 2.3U2. Box up 23:41; run tests.
- 2026-12-24 23:56 pm: code green except docs row for UDI007; waits for T0343 in main (batch 239). mf-assumed preset is T0377: note UDI007 there.
- 2026-12-25 00:15 pm: 3ab52f2ea verified; to rules-reviewer. Evidence record -> T0388.
- 2026-12-25 00:21 pm: review must-fix (docs: cobol.dir levels, DBSPACE MIXED boundary, HHBUCHCOMP09 into reference) sent back.
- 2026-12-25 00:25 pm: a9898beee (docs fixes, sources held) verified; ready-to-merge (batch 240).
- 2026-12-25 00:25 pm: batch 240 dispatched (without T0387, to unblock T0398-T0401).
- 2026-12-25 00:33 pm: merged in batch 240 (main 42477dc69, pushed).
