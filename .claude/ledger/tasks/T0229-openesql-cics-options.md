---
id: T0229
title: OpenESQL narrower refusals and GEN-SQLCA; CICS NOLENGTH/CICSECM per command
owner: procobol-engineer
priority: 2
size: S
estimate_h: 0.8
actual_min: 36
progress: 60
started: 2026-12-22 23:07
state: review
worktree: ../koopa-rs-t0229-openesql-cics-options
branch: t0229-openesql-cics-options
depends: [T0206]
claims: [crates/cobaltite-rules/src/options.rs (OpenESQL, CICS entries), docs/evidence.md records from T0200 Notes]
evidence: [tasks/done/T0200-*.md Result and Notes for others]
commits: []
updated: 2026-12-22 23:46
---

## Brief

Split from T0206. OpenESQL (MF) options refused more narrowly than now, GEN-SQLCA; CICS NOLENGTH and CICSECM per command; the evidence.md records listed in T0200's Notes. Each with tests naming pages, docs en/zh/ja, compatibility tables.

## Time
- 2026-12-22 23:07 → 23:31 procobol-engineer (24 min; session ended by a restart, end = last edit)
- 2026-12-22 23:42 → 23:46 procobol-engineer (4 min) [+8 min of edits at 23:31-23:39 not provable, not counted]

## Log

- 2026-12-22 pm: split from T0206.
- 2026-12-22 23:07 procobol-engineer: started; read T0200 Result (#29, #34, #35, #40, #47/#49/#59, #51) and Notes. Scope = 7 items; plan: first group = CICS (NOLENGTH, CICSECM FUNCTION/OPTION) + evidence.md; OpenESQL later.
- 2026-12-22 23:15 procobol-engineer: size is wrong (S 0.8 h). Each item needs IR/runtime work; remaining after group 1 ≈ 4-5 h (GEN-SQLCA needs a generated SQLCA in the data division: semantics/copybook injection, M; BEHAVIOR=UNOPTIMIZED M; AUTOCOMMIT family M).
- 2026-12-22 23:20 procobol-engineer: evidence: APG SC34-7401-00 pp. 89/91, APR SC34-7402-00 p. 10 ("translator defaults certain lengths ... In C, all LENGTH options must be specified"), p. 200 (ENQ RESOURCE without LENGTH = address); ED 11.0 HRCORHCPRE02/05, COBEC0016/17, HCOMCMDEVES009 (abend code FUNC for FUNCTION=ABEND); no abend code page for OPTION=ABEND; unsupported commands = 237 "command not supported" rows of cics-support.tsv.
- 2026-12-22 23:30 procobol-engineer: code + tests + docs for NOLENGTH, FUNCTION, OPTION written (uncompiled, box down).
- 2026-12-22 23:44 procobol-engineer: after restart: finished ja/zh wording for FUNCTION=ABEND, evidence.md records (en/zh/ja). Progress 45% = 4 of 7 brief items written (NOLENGTH, FUNCTION, OPTION, evidence), none tested.

## Result

Written, not compiled or tested (box down), nothing committed. Worktree koopa-rs-t0229-openesql-cics-options, 13 files.

Done (group 1):
- CICS `NOLENGTH` (XOPTS / CICS('...')) accepted: `Settings::cics_default_length`; a command whose form takes LENGTH (or only FLENGTH) and has FROM/INTO/COMMAREA/TEXT/BINARY/VALUE but neither LENGTH nor FLENGTH is refused in ir/cics.rs (APG p. 91, APR p. 10). ENQ/DEQ RESOURCE not affected (APR p. 200). `LENGTH` now sets it back (removed from CICS_WITHOUT_EFFECT).
- `CICSECM(FUNCTION=NOOP)`: the 237 ED-unsupported commands (const ED_UNSUPPORTED, from cics-support.tsv) lower to nothing; `FUNCTION=ABEND`: lowered as EXEC CICS ABEND ABCODE('FUNC') (HCOMCMDEVES009). Other unknown commands stay refused.
- `CICSECM(OPTION=NOOP|IGNORE)`: the 6 options ED does not list (UOW of DEQ, BYTEOFFSET of GET CONTAINER, EXECUTABLE of GETMAIN, NOSUSPEND of READNEXT/READPREV/REWRITE) are dropped; `OPTION=ABEND`: such a command is refused (no abend code page). `Settings::cics_ecm_function/option`, enum `CicsUnsupported`; NOCICSECM resets; later CICSECM keeps unset ones.
- Files: crates/cobaltite-rules/src/options.rs (Settings fields, Effect::CicsTranslator, CicsEcm struct, cics_translator, cics_ecm), crates/cobaltite-ir/src/cics.rs, tests crates/cobaltite-rules/tests/cics_translator.rs (length_and_nolength_cics_ts_apg_pages_89_91_96, cicsecm_function_and_option_hrcorhcpre02_05, refused_options_cics_ts_apg_pages_87_88_94, cicsecm_refused_hrcorhcpre01_02_07), crates/cobaltite-interp/tests/cics_options.rs (nolength_apg_page_91_apr_page_10, cicsecm_function_hrcorhcpre02_hcomcmdeves009, cicsecm_option_hrcorhcpre05).
- Docs: docs/{,zh/,ja/}cics.md (table rows, sections "NOLENGTH" and "FUNCTION and OPTION of CICSECM", ED options note), docs/{,zh/,ja/}compatibility.md (CICS translator bullets), docs/{,zh/,ja/}evidence.md (T0200 searched-without-result records; T0229 CICS search record). No Pro*COBOL version table change (CICS/MF only).

Outside claims (touched; no running task claims them): crates/cobaltite-ir/src/cics.rs, the two test files, docs cics/compatibility.

EC2 commands (worktree t0229-openesql-cics-options):
1. `ec2.sh t0229-openesql-cics-options 'F="test result|FAILED|panicked|error:|overflow|signal"; cargo test --locked --no-fail-fast -p cobaltite-rules --test cics_translator 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-rules --lib options 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages 2>&1 | grep -E "$F"; cargo test --locked --no-fail-fast -p cobaltite-interp --test cics_options --test cics 2>&1 | grep -E "$F"; cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'`
Risks to look at: grammar parsing of `EXEC CICS DELETE COUNTER('C1') NOHANDLE` / `INQUIRE FILE('F1')`; match ergonomics in `takes`; exact abend message text "the task ends with the abend FUNC"; manual_pages needing HCOMCMDEVES009 / HRRHCAPI* pages cited in docs to be named by tests (they are in test names/comments).

Open (not done, for a follow-up task): GEN-SQLCA (#51: needs a generated OpenESQL SQLCA in the data division when the program declares none of SQLCODE/SQLSTATE/SQLCA, semantics change, M); BEHAVIOR=UNOPTIMIZED (#40, M: close_on_commit/rollback=false, ambiguous cursors updatable+scrolling, refuse scroll FETCH on explicit FOR READ ONLY); AUTOCOMMIT, ESQLVERSION=2.0, TRANSACTION=AUTO (#47/#49/#59, M: refuse at cursor OPEN while autocommit). Estimate ≈ 4-5 h.

## Notes for others
- 2026-12-22 23:07 pm: dispatched (box down). Shares options.rs with the other task only by separate entries.
- 2026-12-22 23:46 procobol-engineer → pm: blocked on EC2 (commands in Result). Group 1 of 7 items written; OpenESQL items (GEN-SQLCA, UNOPTIMIZED, AUTOCOMMIT family) left for a follow-up. Touched outside claims: crates/cobaltite-ir/src/cics.rs, crates/cobaltite-rules/tests/cics_translator.rs, crates/cobaltite-interp/tests/cics_options.rs, docs/{,zh/,ja/}{cics,compatibility}.md.

- 2026-12-22 pm: scope narrowed to the CICS items written (NOLENGTH, CICSECM FUNCTION/OPTION) plus the T0200 evidence; the OpenESQL remainder (GEN-SQLCA #51, BEHAVIOR=UNOPTIMIZED #40, AUTOCOMMIT/ESQLVERSION=2.0/TRANSACTION=AUTO #47/#49/#59) moved to T0234. Pre-review dispatched.
