---
id: T0229
title: OpenESQL narrower refusals and GEN-SQLCA; CICS NOLENGTH/CICSECM per command
owner: procobol-engineer
priority: 2
size: S
estimate_h: 0.8
actual_min: 50
progress: 100
started: 2026-12-22 23:07
state: merged
worktree: ../koopa-rs-t0229-openesql-cics-options
branch: t0229-openesql-cics-options
depends: [T0206]
claims: [crates/cobaltite-rules/src/options.rs (OpenESQL, CICS entries), docs/evidence.md records from T0200 Notes]
evidence: [tasks/done/T0200-*.md Result and Notes for others]
commits: [732203487]
updated: 2026-12-23 00:10
---

## Brief

Split from T0206. OpenESQL (MF) options refused more narrowly than now, GEN-SQLCA; CICS NOLENGTH and CICSECM per command; the evidence.md records listed in T0200's Notes. Each with tests naming pages, docs en/zh/ja, compatibility tables.

## Time
- 2026-12-22 23:07 → 23:31 procobol-engineer (24 min; session ended by a restart, end = last edit)
- 2026-12-22 23:42 → 23:46 procobol-engineer (4 min) [+8 min of edits at 23:31-23:39 not provable, not counted]
- 2026-12-22 23:46 → 23:53 reviewer (7 min, pre-review, read-only)
- 2026-12-23 00:01 → 00:04 reviewer (3 min, delta re-review)
- 2026-12-22 23:51 → 23:59 procobol-engineer (8 min, review fixes F1/F2)
- 2026-12-23 00:04 → 00:10 procobol-engineer (EC2 round) 6 min

## Log

- 2026-12-22 pm: split from T0206.
- 2026-12-22 23:07 procobol-engineer: started; read T0200 Result (#29, #34, #35, #40, #47/#49/#59, #51) and Notes. Scope = 7 items; plan: first group = CICS (NOLENGTH, CICSECM FUNCTION/OPTION) + evidence.md; OpenESQL later.
- 2026-12-22 23:15 procobol-engineer: size is wrong (S 0.8 h). Each item needs IR/runtime work; remaining after group 1 ≈ 4-5 h (GEN-SQLCA needs a generated SQLCA in the data division: semantics/copybook injection, M; BEHAVIOR=UNOPTIMIZED M; AUTOCOMMIT family M).
- 2026-12-22 23:20 procobol-engineer: evidence: APG SC34-7401-00 pp. 89/91, APR SC34-7402-00 p. 10 ("translator defaults certain lengths ... In C, all LENGTH options must be specified"), p. 200 (ENQ RESOURCE without LENGTH = address); ED 11.0 HRCORHCPRE02/05, COBEC0016/17, HCOMCMDEVES009 (abend code FUNC for FUNCTION=ABEND); no abend code page for OPTION=ABEND; unsupported commands = 237 "command not supported" rows of cics-support.tsv.
- 2026-12-22 23:30 procobol-engineer: code + tests + docs for NOLENGTH, FUNCTION, OPTION written (uncompiled, box down).
- 2026-12-22 23:44 procobol-engineer: after restart: finished ja/zh wording for FUNCTION=ABEND, evidence.md records (en/zh/ja). Progress 45% = 4 of 7 brief items written (NOLENGTH, FUNCTION, OPTION, evidence), none tested.

- 2026-12-22 23:52 reviewer: pre-review of the uncommitted diff (13 files), read-only, nothing compiled. Verdict: changes needed (F1 bug, F2 decision); the rest passes.
  - F1 (bug, false refusal) crates/cobaltite-ir/src/cics.rs:810-819: the NOLENGTH check looks only at LENGTH/FLENGTH. WEB SEND has FROM with FROMLENGTH and also a LENGTH option (form ~line 301-305), so `EXEC CICS WEB SEND FROM(X) FROMLENGTH(N)` under XOPTS(NOLENGTH) is refused "without LENGTH" although its length is given. Fix: count the form's own length option of the area (FROMLENGTH for WEB SEND; check the other *LENGTH options) as given; add a test.
  - F2 (inconsistent with HRCORHCPRE05) cics.rs:752-769 and docs/{,zh/,ja/}cics.md "Without FUNCTION or OPTION ...": by default the preprocessor makes an unsupported option a compile error. The code treats the 6 unlisted options as ED-unsupported under OPTION=NOOP/IGNORE/ABEND (drops or refuses them) but executes them without OPTION. Either they are unsupported (then MF without OPTION must refuse them) or not (then NOOP must not drop them). Needs a PM decision; the docs line states the contradiction.
  - Checked OK: ED_UNSUPPORTED equals the 237 "command not supported" rows of cics-support.tsv (diff: only the SPI header row); no overlap with an executed COMMANDS form; HRCORHCPRE02/05 and HCOMCMDEVES009 quotes match the pages; the ABEND lowering reuses the ABEND form (function [0x0e,0x0c], ABCODE Named(4)) via End::Cics, so Java and LLVM get the same IR (NOOP emits nothing); runtime text "the task ends with the abend FUNC" exists (cobaltite-description/src/cics/exec/control.rs:178); manual_pages: compatibility.md cites HRCORHCPRE02/05/07 and HCOMCMDEVES009, all named by tests; Settings derives Clone/Debug/PartialEq and CicsUnsupported has them; struct CicsEcm vs Effect::CicsEcm no clash (only `use Effect::Refused`); `\` string continuations match the expected texts; zh/ja in sync, CJK spacing and anchors OK; no todo item to remove; no version-table change needed.
  - Compile risks read, none found: `is_it(&c)` (&&&str), `matches!(w, Count | OptCount)` on &Want, destructuring assignment in the NOCICSECM arm, `continue` in the option loop.
  - Doubts: cics-support.tsv has option rows "構文許容" (620) and "構文チェック" (371); OPTION= may govern those rather than options absent from a page. Untested: OPTION for EXECUTABLE and NOSUSPEND; NOLENGTH with INTO/TEXT/BINARY/VALUE; SEND MAP without FROM under NOLENGTH (implicit FROM added after the check; no page on its length). Parsing of `ROUTE`, `DELETE COUNTER('C1') NOHANDLE`, `INQUIRE FILE('F1')` only provable on EC2.

- 2026-12-22 23:59 procobol-engineer: F1 fixed: NOLENGTH checks each given data area (only options the form takes as Bytes/OptBytes, so TEXT of SEND TEXT is no area) against its own length options: LENGTH/FLENGTH; WEB: FROM→FROMLENGTH, STATUSTEXT→STATUSLEN/LENGTH, VALUE→VALUELENGTH, HTTPHEADER/FORMFIELD/QUERYPARM→NAMELENGTH; DOCUMENT CREATE SYMBOLLIST→LISTLENGTH. SEND MAP without FROM/MAPONLY/LENGTH refused (APR SEND MAP: FROM defaults to mapO; no page on its length). Test nolength_apg_page_91_apr_page_10 extended (WEB SEND FROMLENGTH ok / without refused, WEB WRITE HTTPHEADER, READQ INTO, SEND TEXT, SEND MAP MAPONLY ok / without FROM refused).
- 2026-12-22 23:59 procobol-engineer: F2 (PM: follow the page): ED messages split options into ignored (COBEC0019I/1214I, comment always), not supported (COBEC0020W/1213E, governed by OPTION) and not valid (COBEC0021E/1210E, error). cics-support.tsv marks no option of a supported command as not supported (構文許容 only on unsupported commands; checked: 0 overlap). So no page defines the set OPTION governs among executed options; the 6 options absent from ED pages are unclear (not valid vs not supported) and are now refused for Micro Focus with or without OPTION (IBM keeps them). OPTION=ABEND|NOOP|IGNORE accepted without effect; Settings::cics_ecm_option and CicsUnsupported::Ignore removed. Test unlisted_options_cobec1210_cobec1213_hrcorhcpre05 (6 options x 4 settings refused for MF, lowered for IBM). Docs cics/compatibility/evidence (en/zh/ja) updated.
- 2026-12-23 00:03 reviewer: delta re-review (read only, nothing compiled): pass. F1: ir/cics.rs NOLENGTH loop maps each given Bytes/OptBytes area to its own length options (WEB FROM->FROMLENGTH, STATUSTEXT->STATUSLEN/LENGTH, VALUE->VALUELENGTH, HTTPHEADER/FORMFIELD/QUERYPARM->NAMELENGTH, DOCUMENT CREATE SYMBOLLIST->LISTLENGTH, else LENGTH/FLENGTH), filtered by what the form takes; SEND MAP without FROM/MAPONLY/LENGTH refused. F2: unlisted_by_enterprise_developer refuses the 6 options when is_micro_focus(), independent of CICSECM; OPTION=ABEND|NOOP|IGNORE accepted without effect; test covers 6 options x 4 settings for MF and lowered for IBM. No references to cics_ecm_option or CicsUnsupported::Ignore left (rs/md/toml/java). Nothing new found.
- 2026-12-23 00:10 procobol-engineer: EC2: check --workspace --tests 0 warnings; rules cics_translator 9/9, --lib options 38/38, manual_pages 2/2; interp cics 61/61, cics_options 21/21 (2 failed first: test lines past column 72, commands split). Committed 732203487 in t0229-openesql-cics-options (13 files). Progress 100% of the narrowed scope (NOLENGTH, CICSECM FUNCTION/OPTION, evidence). State review.
## Result

Committed 732203487 in branch t0229-openesql-cics-options (13 files), green on EC2: check --workspace --tests 0 warnings; rules cics_translator 9/9, options 38/38, manual_pages 2/2; interp cics 61/61, cics_options 21/21. OpenESQL remainder is T0234.

Done (group 1):
- CICS `NOLENGTH` (XOPTS / CICS(...)) accepted: `Settings::cics_default_length`; under it a command whose given data area lacks its own length option (per form, see Log 23:59) is refused in ir/cics.rs (APG p. 91, APR p. 10); FLENGTH-only forms and SEND MAP without FROM are refused as unclear. ENQ/DEQ RESOURCE is not affected (APR p. 200). `LENGTH` sets it back.
- `CICSECM(FUNCTION=NOOP)`: the 237 ED-unsupported commands (const ED_UNSUPPORTED, from cics-support.tsv) lower to nothing; `FUNCTION=ABEND`: lowered as EXEC CICS ABEND ABCODE('FUNC') (HCOMCMDEVES009). Other unknown commands stay refused.
- (superseded 23:59, F2) The 6 options ED does not list (UOW of DEQ, BYTEOFFSET, EXECUTABLE, NOSUSPEND of READNEXT/READPREV/REWRITE) are refused for Micro Focus with or without OPTION (unclear: COBEC1210E not valid vs COBEC1213E not supported); OPTION=ABEND|NOOP|IGNORE accepted without effect. `Settings::cics_ecm_function`, enum `CicsUnsupported` (Abend, Noop); NOCICSECM resets; later CICSECM keeps FUNCTION.
- Files: crates/cobaltite-rules/src/options.rs (Settings fields, Effect::CicsTranslator, CicsEcm struct, cics_translator, cics_ecm), crates/cobaltite-ir/src/cics.rs, tests crates/cobaltite-rules/tests/cics_translator.rs (length_and_nolength_cics_ts_apg_pages_89_91_96, cicsecm_function_and_option_hrcorhcpre02_05, refused_options_cics_ts_apg_pages_87_88_94, cicsecm_refused_hrcorhcpre01_02_07), crates/cobaltite-interp/tests/cics_options.rs (nolength_apg_page_91_apr_page_10, cicsecm_function_hrcorhcpre02_hcomcmdeves009, unlisted_options_cobec1210_cobec1213_hrcorhcpre05).
- Docs: docs/{,zh/,ja/}cics.md (table rows, sections "NOLENGTH" and "FUNCTION and OPTION of CICSECM", ED options note), docs/{,zh/,ja/}compatibility.md (CICS translator bullets), docs/{,zh/,ja/}evidence.md (T0200 searched-without-result records; T0229 CICS search record). No Pro*COBOL version table change (CICS/MF only).

Outside claims (touched; no running task claims them): crates/cobaltite-ir/src/cics.rs, the two test files, docs cics/compatibility.

EC2 commands (worktree t0229-openesql-cics-options):
1. `ec2.sh t0229-openesql-cics-options 'F="test result|FAILED|panicked|error:|overflow|signal"; cargo test --locked --no-fail-fast -p cobaltite-rules --test cics_translator 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-rules --lib options 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-interp --test cics_options --test cics 2>&1 | grep -E "$F"; cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'`
Risks to look at (also after F1/F2): lowering for IBM of READNEXT/READPREV/REWRITE/GETMAIN SET(P) in unlisted_options_cobec1210_cobec1213_hrcorhcpre05; WEB WRITE HTTPHEADER and SEND MAP MAPONLY lowering under NOLENGTH; grammar parsing of `EXEC CICS DELETE COUNTER('C1') NOHANDLE` / `INQUIRE FILE('F1')`; match ergonomics in `takes`; exact abend message text "the task ends with the abend FUNC"; manual_pages needing HCOMCMDEVES009 / HRRHCAPI* pages cited in docs to be named by tests (they are in test names/comments).

Open (not done, for a follow-up task): GEN-SQLCA (#51: needs a generated OpenESQL SQLCA in the data division when the program declares none of SQLCODE/SQLSTATE/SQLCA, semantics change, M); BEHAVIOR=UNOPTIMIZED (#40, M: close_on_commit/rollback=false, ambiguous cursors updatable+scrolling, refuse scroll FETCH on explicit FOR READ ONLY); AUTOCOMMIT, ESQLVERSION=2.0, TRANSACTION=AUTO (#47/#49/#59, M: refuse at cursor OPEN while autocommit). Estimate ≈ 4-5 h.

## Notes for others
- 2026-12-22 23:07 pm: dispatched (box down). Shares options.rs with the other task only by separate entries.
- 2026-12-22 23:46 procobol-engineer → pm: blocked on EC2 (commands in Result). Group 1 of 7 items written; OpenESQL items (GEN-SQLCA, UNOPTIMIZED, AUTOCOMMIT family) left for a follow-up. Touched outside claims: crates/cobaltite-ir/src/cics.rs, crates/cobaltite-rules/tests/cics_translator.rs, crates/cobaltite-interp/tests/cics_options.rs, docs/{,zh/,ja/}{cics,compatibility}.md.

- 2026-12-22 pm: scope narrowed to the CICS items written (NOLENGTH, CICSECM FUNCTION/OPTION) plus the T0200 evidence; the OpenESQL remainder (GEN-SQLCA #51, BEHAVIOR=UNOPTIMIZED #40, AUTOCOMMIT/ESQLVERSION=2.0/TRANSACTION=AUTO #47/#49/#59) moved to T0234. Pre-review dispatched.

- 2026-12-22 pm: note for merge: T0228 edits options.rs (DBSPACE parts) and mf_directives.rs counts; T0228 merges first. (src: tasks/T0228-mf-dbspace-mixed.md)
- 2026-12-23 pm: commit 732203487 verified (13 files, trailer ok, tree clean); post-review change only splits test lines past column 72. ready-to-merge; merge after T0228.
- 2026-12-23 00:15 merge-204: merged in batch 204 (no conflicts), full merge test green (check 0 warnings; 212 binaries 2663 passed 0 failed; golden full ok; NIST Java 380/383/382, compiled 392/403/403); main ba9b42ad1 pushed.
- 2026-12-23 pm: merged in batch 204 (main ba9b42ad1, pushed); 2663 passed, golden full, NIST unchanged.
