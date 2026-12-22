---
id: T0202
title: Pro*COBOL options batch B1 - accept listing/output/check options, default-only values, reasons+pages for every refusal
owner: procobol-engineer
priority: high (audit 2026-12-22)
size: M
estimate_h: 1.5
actual_min: 47
progress: 100
state: merged
worktree: ../koopa-rs-t0202-procobol-options-b1
branch: t0202-procobol-options-b1
depends: [T0201]
claims: [crates/cobaltite-rules/src/oracle.rs option handling (~470; NOT input_line_check, which T0194 edits uncommitted), build.rs (~1786 EXEC ORACLE OPTION), crates/cobaltite-description/src/sql.rs closes_cursors (~300), docs/input.md PREFETCH]
evidence: tasks/T0201-audit-procobol-cobsql-options.md (Result batch B1, rows and pages; 26ai 14.8.x)
commits: [fd9a474ed, 790869834]
updated: 2026-12-22
started: 2026-12-22 14:16
---
## Brief
Implement audit batch B1 (T0201 Result): replace the generic "not supported: the option X=Y" fallback (oracle.rs:470-471) with per-option decisions: accept options that only touch listing/output/precompile-time checks/speed (ASACC, LNAME, LRECLEN, PAGELEN, ONAME, INAME, FIPS, FILE_ID, STMT_CACHE, LITDELIM, USERID, OUTLINE, PLAN_* ...), accept only the default value for AUTO_CONNECT, CHARSET_PICX/PICN, DATE_FORMAT, DB2_ARRAY, MAX_ROW_INSERT, NLS_LOCAL, PICN_ENDIAN, HOST, check release availability per chosen Pro*COBOL version, every remaining refusal names reason and page; fix the EXEC ORACLE OPTION fallback reason (build.rs:1786); fix stale docs/input.md:1279. Tests per option/value naming pages. Docs en/zh/ja, compatibility table, evidence.md (searched-without-result list from T0201). Box down: write only, no build/commit; report "ready for EC2" with commands.
## Time
- 2026-12-22 15:02 → 15:09 procobol-engineer (7 min)
- 2026-12-22 14:45 → 14:56 procobol-engineer (11 min)
- 2026-12-22 14:16 → 14:45 procobol-engineer (29 min)
## Log
- 2026-12-22 14:16 procobol-engineer: started; read brief and T0201 Result (B1 rows 1-19, 27, 42); worktree on main bcd69d2bc; box down, write only
- 2026-12-22 14:25 procobol-engineer: read 26 G44201-03 14.3, 14.7 Table 14-2, 14.8.1-14.8.58 and gates in 10.1/10.2/11.1/11.2/12.1 (pdftotext); found 14.3 abbreviations of option names (10.2 14-3) - abbreviations to be refused with reason (resolving them touches cli/session/cobsql, out of claims); 11.2 What's New: CWH_SQL99=NO is the backward-compatible behaviour (for T0203); progress 25% (evidence read, design fixed)
- 2026-12-22 14:32 procobol-engineer: PM addition (T0203 Result) taken: CWH_SQL99 field (default YES, NO before 11.2 via for_release, gate 11.2, not inline), closes_cursors in description/src/sql.rs and Java CobolSql.closesCursors close held cursors at ROLLBACK when cwh_sql99; PREFETCH gate 8.1 (option_release 801) and range by release, citation fixed (5-13/5-16, no range on option page); CLI main.rs now applies for_release (release was always 26 without a project) - claims extended: description/src/sql.rs, CobolSql.java, cli main.rs, interp tests/sql/cases.rs, docs; progress 45% (oracle.rs/sql.rs/Java code done, build.rs, tests, docs left)
- 2026-12-22 14:38 procobol-engineer: build.rs inline handling rewritten (not_inline extended by 13 options + CWH_SQL99; release gates; other_option; OUTLINE family; SELECT_ERROR/DEFINE positional reason 26 14.6 / 10.2 14-7; unknown/abbreviation reason; USERID masked); tests written: oracle.rs 7 new (listing_and_output_options_do_nothing, options_which_only_check_or_speed, default_values_accepted_others_refused, outline_and_plan_options, options_by_release, prefetch_ranges_by_release, cwh_sql99_values, unknown_option_reason_names_its_page), cases.rs cwh_sql99_rollback_closes_held_cursor + inline_options_by_table_14_2, prefetch test updated; named_twice message cites qfm/vpw/26 14.3.1; progress 70% (code+tests written, docs left)
- 2026-12-22 14:45 procobol-engineer: docs en/zh/ja: input.md (options table: PREFETCH row fixed, CWH_SQL99 row, new per-option decision table, ROLLBACK row, stale cobsql bullet), compatibility.md notes 17/18, evidence.md entry procobol-cwh-prefetch-cobsql-twice (T0201+T0203 search records); rustfmt parse check of 6 edited .rs files clean (no build); progress 90% (all written; EC2 build/test and commit left); state blocked: ready for EC2, box down and not approved
- 2026-12-22 14:56 procobol-engineer: EC2: check --workspace --tests 0 warnings; rules (lib oracle 17/17, tests incl. cobsql 14/14 after fixing cobsql_options_reach_pro_cobol for the new unknown-option text, manual_pages 2/2), description, semantics, interp sql 119/119 + cobsql 17/17, java sql 120/120, cli input 40/40 + project 3/3 + scan 3/3 (oracle 0: needs COBALTITE_ORACLE), project, backend all green; target/tmp removed; commit fd9a474ed; progress 100%; state review
- 2026-12-22 15:00 reviewer: review fd9a474ed: no blocker; CWH_SQL99 Rust/Java equal (description/src/sql.rs:304, CobolSql.java:2138, shared case cwh_sql99_rollback_closes_held_cursor), gated 11.2 (oracle.rs:679), PREFETCH gates ok, USERID masked. Findings: (1) oracle.rs:707-709 other_option checked per occurrence, not last value: config AUTO_CONNECT=YES overridden by command line NO is refused (26 14.3.1); (2) build.rs:1803 inline refusal of ASSUME_SQLCODE/DBMS/DECLARE_SECTION/DYNAMIC/END_OF_FETCH/MODE/NESTED/PICX/THREADS/TYPE_CODE/UNSAFE_NULL/VARCHAR says only "is not taken inline here": no reason/page, untested; (3) main.rs:851-855 CLI for_release has no CLI test; (4) build.rs:1796 inline PLAN_RUN=YES refused though input.md table says PLAN_* any value; (5) compatibility.md CWH bullet in note 17 ("same in every version") though version-dependent (en/zh/ja); (6) PREFETCH=10000 on command line for 10.2 gets the 11.1 "disagree" text, of() uses u16::MAX (oracle.rs:695). Doubt: EXEC CICS SYNCPOINT ROLLBACK (ends_unit all=true) now closes held cursors too. Verdict: mergeable; (1)(2) as follow-up.
- 2026-12-22 15:09 procobol-engineer: review fixes (PM): (1) of() checks other_option only for the last occurrence (26 14.3.1), for_release checks only the last PREFETCH; (2) inline micro options pinned with their not_inline pages, last fallback names 26 14.6 / 10.2 14-7; (3) CLI test pro_cobol_release_of_the_command_line (11.1 keeps held cursor after ROLLBACK, 26 closes it, CWH_SQL99 refused at 11.1, STMT_CACHE refused at 10.2); (4) docs table: inline PLAN_RUN=YES refused (as the code does); (5) CWH_SQL99 bullet moved to note 18 en/zh/ja; (6) PREFETCH=10000 at 10.2 gets the 10.2 0-9999 text. CICS doubt: Session::ends_unit (SYNCPOINT) passes oracle=None, branch 'all || !holds' unchanged by T0202 (it closed held cursors before too), so no new guess; not changed. EC2: check 0 warnings, rules oracle 17/17, rules cobsql 14/14, interp sql 119/119, java sql 120/120, cli input 41/41, manual_pages 2/2; target/tmp removed; commit 790869834; state review
- 2026-12-22 15:12 reviewer: delta review 790869834: OK. (1)(3)(5)(6) fixed and tested (unit tests fail on old code; CLI test fails without main.rs for_release); (2) the 12 options already went via not_inline, now pinned, fallback unreachable today; (4) docs match code but inline PLAN_RUN=YES has no test (follow-up); CICS claim confirmed: ends_unit passes oracle=None, branch unchanged. Doubts: PREFETCH=X and MEMFORPREFETCH still checked per occurrence; cobsql.rs:166 of() without for_release accepts PREFETCH=10000-65535 at that check.
## Result
Committed fd9a474ed on t0202-procobol-options-b1 after EC2 green (see Log 2026-12-22 14:56); first written without the box. Worktree koopa-rs-t0202-procobol-options-b1, branch t0202-procobol-options-b1, 17 files changed (+792/-74), base main bcd69d2bc.

Code:
- crates/cobaltite-rules/src/oracle.rs: OPTIONS (63 names of all Table 14-2), unknown_option (unknown name / abbreviation / ambiguous, 26 14.3, 14.7), option_release (gates: PREFETCH 8.1, CHARSET_* 10.2, DB2_ARRAY FILE_ID IMPLICIT_SVPT MAX_ROW_INSERT OUTLINE OUTLNPREFIX PICN_ENDIAN RUNOUTLINE STMT_CACHE 11.1, CWH_SQL99 11.2, PLAN_* 12.1), other_option (accept/default-only/refuse with page per option, 26 14.8.x), outline_options (OUTLINE family vs SQLCHECK; RUNOUTLINE=YES and PLAN_RUN=YES with baseline+FULL refused), shown (USERID masked), not_inline +14 names, cwh_sql99 field (default YES, NO before 11.2), prefetch(value, release) with corrected citations (10.2 5-13; 11.1 5-13/5-16; 26 5.5.9/5.6.3; option page no range). input_line_check untouched.
- crates/cobaltite-semantics/src/build.rs oracle_options: inline decisions (not_inline, release gate, other_option, OUTLINE family, SELECT_ERROR/DEFINE positional reason 26 14.6 / 10.2 14-7, unknown/abbreviation, ORACA bad value); fallback "as it changes what the program does" gone.
- crates/cobaltite-description/src/sql.rs closes_cursors + crates/cobaltite-java/src/CobolSql.java closesCursors: ROLLBACK closes WITH HOLD cursors when cwh_sql99 (T0203 item 1).
- apps/cobaltite-cli/src/main.rs: CLI without project now applies for_release (release was always 26 there; needed so --sql oracle:11.1 keeps held cursors open).
- crates/cobaltite-rules/src/cobsql.rs named_twice message cites qfm1742952511753, vpw1742952351254, 26 14.3.1 (T0203 item 3).

Tests (new/changed): oracle.rs listing_and_output_options_do_nothing, options_which_only_check_or_speed, default_values_accepted_others_refused, outline_and_plan_options, options_by_release, prefetch_ranges_by_release, cwh_sql99_values, unknown_option_reason_names_its_page; sql/cases.rs cwh_sql99_rollback_closes_held_cursor, inline_options_by_table_14_2, prefetch (messages updated); rules tests/cobsql.rs cobsql_options_named_twice.

Docs: docs/{,zh/,ja/}input.md, compatibility.md (notes 17, 18; version cells unchanged ◐), evidence.md (#procobol-cwh-prefetch-cobsql-twice).

Ready for EC2 (worktree t0202-procobol-options-b1):
  ec2.sh t0202-procobol-options-b1 'cargo check --locked --workspace --tests 2>&1 | grep -E "^(warning|error)" | sort | uniq -c'
  ec2.sh t0202-procobol-options-b1 'cargo test --locked --no-fail-fast -p cobaltite-rules -p cobaltite-description -p cobaltite-semantics 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
  ec2.sh t0202-procobol-options-b1 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql -p cobaltite-java --test sql -p cobaltite-interp --test cobsql 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
  ec2.sh t0202-procobol-options-b1 'cargo test --locked --no-fail-fast -p cobaltite-cli --test input -p cobaltite-project -p cobaltite-backend 2>&1 | grep -E "test result|FAILED|panicked|error:|overflow|signal"'
  ec2.sh t0202-procobol-options-b1 'cargo test --locked -p cobaltite-rules --test manual_pages 2>&1 | grep -E "test result|FAILED|panicked"'
Risks to watch: CLI tests that ran --sql oracle:<old> and expected messages of 26 (release now applied in CLI); a project/CLI test that passed an option now refused with a new text; Java test name of the sql cross-check binary (adjust -p cobaltite-java --test name if different).

Open: abbreviations of option names are refused, not resolved (needs normalisation in cli/session/cobsql, out of claims); INCLUDE=path is B2; T0201 rows 28, 28a, 40 are other batches.
## Notes for others
- PM: T0202 also took T0203 items 1-3 (PM message 2026-12-22); paths beyond the original claims: crates/cobaltite-description/src/sql.rs, crates/cobaltite-java/src/CobolSql.java, apps/cobaltite-cli/src/main.rs, crates/cobaltite-rules/src/cobsql.rs, crates/cobaltite-rules/tests/cobsql.rs, crates/cobaltite-interp/tests/sql/cases.rs, docs (input, compatibility, evidence; en/zh/ja). docs/compatibility.md is also claimed by T0144/T0192/T0197 (different sections: notes 17/18 only).

- PM 14:55: extra paths acknowledged; testing on box. Follow-up later: resolve option abbreviations (26 14.3) instead of refusing; INCLUDE=path is B2.

- 2026-12-22 15:12 pm: delta review OK -> ready-to-merge (tip 790869834). Follow-ups to T0214.

- 2026-12-22 15:32 pm: merged in batch 199 (main 16a7154cb, pushed).
