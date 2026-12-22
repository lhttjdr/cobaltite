---
id: T0214
title: Pro*COBOL options follow-ups of T0202 (PLAN_RUN test, PREFETCH occurrences, COBSQL range, abbreviations)
owner: procobol-engineer
priority: 1
size: S
estimate_h: 0.5
actual_min: 29
progress: 100
state: merged
worktree: ../koopa-rs-t0214-procobol-options-fu
branch: t0214-procobol-options-fu
depends: [T0202]
claims: [crates/cobaltite-rules/src/oracle.rs, crates/cobaltite-rules/src/cobsql.rs, crates/cobaltite-rules/tests/cobsql.rs, crates/cobaltite-interp/tests/sql/cases.rs, crates/cobaltite-semantics/src/build.rs, crates/cobaltite-grammars/src/pro_cobol.rs, crates/cobaltite-parser/tests/dialects.rs, docs/{,zh/,ja/}input.md, docs/{,zh/,ja/}compatibility.md, docs/{,zh/,ja/}evidence.md]
evidence: [T0202 reviewer 2026-12-22 15:12]
commits: [34b7b2fe1]
updated: 2026-12-22
---

## Brief
After T0202 merges (reviewer line 15:12 in tasks/done/T0202-*.md):
1. Test that inline PLAN_RUN=YES is refused (cases.rs has none).
2. PREFETCH=X (of()) and MEMFORPREFETCH (for_release) are still checked on every occurrence: PREFETCH=X then PREFETCH=10 is refused. Only the effective (last) occurrence counts (26 14.3.1).
3. cobsql.rs:166 calls of() without for_release, so PREFETCH=10000-65535 now passes there. Apply the release range check.
4. Option abbreviations (26 14.3): resolve instead of refusing (from T0202 Open).
Tests name pages; docs en/zh/ja if behaviour changes.

## Time
- 2026-12-22 15:33 → 15:47 procobol-engineer (14 min)
- 2026-12-22 15:48 → 15:55 procobol-engineer (7 min)
- 2026-12-22 16:50 → 16:58 procobol-engineer (8 min)
- 2026-12-22 15:55 → 15:59 reviewer (4 min, pre-build review)

## Log
- 2026-12-22 15:35 procobol-engineer: claims extended: tests/cases.rs of the brief does not exist (inline tests are in cobaltite-interp/tests/sql/cases.rs); abbreviations need every reader of option names (build.rs and pro_cobol.rs oracle_option, pro_cobol::Options::of, cobsql named_twice); no running task claims them (checked board: T0205/T0213 only).
- 2026-12-22 15:40 procobol-engineer: 26 14.3 read in reference/oracle/pro-cobol-26-programmers-guide.pdf: "You can abbreviate the names of options unless the abbreviation is ambiguous. For example, you cannot use the abbreviation MAX ...". Design: oracle::option_name (exact or unique prefix among the 63 OPTIONS of all guides) and oracle::full_names(levels); applied in of, for_release, input_lines, define_symbols, pro_cobol::Options::of, cobsql::named_twice, and both oracle_option (inline, so ORACA and inline SQLCHECK follow abbreviations). Limitation: an abbreviation unique only in an older release (PIC = PICX before 11.1) is refused as ambiguous (documented, tested).
- 2026-12-22 15:43 procobol-engineer: (2) of() and for_release check PREFETCH/MEMFORPREFETCH values only at the last occurrence; MEMFORPREFETCH before 12.1 still refused at every occurrence (release gate). (3) cobsql::take uses of().for_release(u16::MAX): 10000-65535 refused as all releases refuse them; release gates pass (release unknown there, checked later by session). (1) inline PLAN_RUN=YES/NO/MAYBE/before 12.1 tests in inline_options_by_table_14_2.
- 2026-12-22 15:46 procobol-engineer: docs en/zh/ja input.md (abbreviation bullet, last-occurrence bullet, PREFETCH/MEMFORPREFETCH rows) and compatibility.md (note 17 bullet, COBSQL bullet); no version-table cell changes (no ✔/◐ change). Not built, not committed (box down, not approved). progress 70%: code+tests+docs written, EC2 test + commit left (~0.5 h incl. fixes).

- 2026-12-22 15:47 procobol-engineer: EC2 list (ec2.sh t0214-procobol-options-fu): cargo check --locked --workspace --tests; cargo test --locked --no-fail-fast -p cobaltite-rules --lib oracle; -p cobaltite-rules --test cobsql; -p cobaltite-rules --test manual_pages; -p cobaltite-interp --test sql (inline_options_by_table_14_2 oraca_of_pro_cobol prefetch memforprefetch); -p cobaltite-java --test sql (same names, KOOPA_JAVA); -p cobaltite-parser --test dialects options_of_pro_cobol_in_strict_mode; -p cobaltite-semantics -p cobaltite-project -p cobaltite-backend; -p cobaltite-cli --test cli cobsql (and any precompiler-option tests). No grammar change: no golden.

- 2026-12-22 15:50 procobol-engineer: PM added the Boolean follow-up. The sentence "Some options take Boolean values ... YES or NO, TRUE or FALSE, or ... 1 or 0" is in every guide (pdftotext 8.0.5 to 26, 17 guides) and in Precompilers 1.8 ch06.htm, so all releases. oracle::BOOLEAN (25 options of {YES | NO}, Table 14-2; not OUTLINE/PLAN_BASELINE which take a name, not COMP5), boolean_value, inline_option; full_names maps TRUE/1 -> YES, FALSE/0 -> NO; both inline oracle_option use inline_option. Old tests FIPS=1, AUTO_CONNECT=1, PLAN_FIXED=1 (which pinned the refusal) changed to FIPS=2, AUTO_CONNECT=ON, PLAN_FIXED=Y.
- 2026-12-22 15:55 procobol-engineer: tests boolean_values_by_14_3 (oracle.rs unit), cases inline_options_by_table_14_2 + oraca_of_pro_cobol (ORACA=TRUE/1), parser options_of_pro_cobol_in_strict_mode (COMMON_PARSER=TRUE/1/0/false), cobsql_prefetch_range_and_abbreviations (SELECT_ERROR=TRUE, =2). Docs en/zh/ja input.md bullet, compatibility.md note 17, evidence.md search record. Still not built, uncommitted. progress 70%.

- 2026-12-22 15:59 reviewer: pre-build review of the uncommitted diff: OK to build. Abbreviations are resolved in every reader (of, for_release, input_lines, define_symbols, pro_cobol Options::of/format_is_variable, both inline oracle_option, named_twice). Ambiguous ones are refused, and a later-release abbreviation is refused by option_release. TRUE/FALSE/1/0 apply only to BOOLEAN. PREFETCH/MEMFORPREFETCH values are checked at the last occurrence. cobsql for_release(u16::MAX) refuses 10000-65535. The FIPS/AUTO_CONNECT/PLAN_FIXED refusals are still pinned (=2/ON/Y). Nits: the unknown_option [one] arm is unreachable now and its text sounds like acceptance; messages show the full name and YES/NO, not what was written; zh evidence/input has a space before a full-width quote (“Precompiler Options”). No compile errors found by reading.

- 2026-12-22 16:00 procobol-engineer: review nits: unknown_option [one] arm is now unreachable!() with its reason (doc says it is only for names which option_name does not resolve); zh input.md space before the full-width quote removed (ja had none). Uncommitted.

- 2026-12-22 16:58 procobol-engineer: EC2 green: check --workspace --tests 0 warnings; rules all (lib 52, cobsql 15, manual_pages 2, others) ok; interp sql 121/121, java sql 122/122, interp cobsql 17/17; parser dialects options_of_pro_cobol 1/1; semantics, project, backend all ok; cli input 45/45. target/tmp deleted. Committed 34b7b2fe1 on t0214-procobol-options-fu. progress 100.

## Result
Committed 34b7b2fe1 on t0214-procobol-options-fu (16 files, base ec9018a86), EC2 green (see Log 16:58).
- oracle.rs: option_name, full_names; unknown_option no longer refuses unique abbreviations; of/for_release check PREFETCH and MEMFORPREFETCH at the last occurrence; for_release(u16::MAX) = release not known.
- cobsql.rs: precompiler options checked with for_release(u16::MAX); named_twice compares full names.
- build.rs, pro_cobol.rs: inline names resolved; pro_cobol::Options::of resolves names.
- Tests (new/changed): oracle.rs unit option_abbreviations_by_14_3, prefetch_checked_at_the_last_one_by_14_3_1, unknown_option_reason_names_its_page; rules/tests/cobsql.rs cobsql_prefetch_range_and_abbreviations; interp sql cases inline_options_by_table_14_2 (PLAN_RUN, abbreviations), oraca_of_pro_cobol (ORA=YES); parser dialects options_of_pro_cobol_in_strict_mode (SQLC, COMMON).
- Booleans (PM follow-up): oracle::BOOLEAN, boolean_value, inline_option; TRUE/1 = YES, FALSE/0 = NO for the 25 options of {YES | NO}, every release (1.8 to 26), command line, configuration, PREPROCESS(cobsql), inline.
- EC2 run list: cargo check --locked --workspace --tests; cargo test --locked --no-fail-fast: -p cobaltite-rules --lib oracle (option_abbreviations_by_14_3, prefetch_checked_at_the_last_one_by_14_3_1, boolean_values_by_14_3, plus the changed options_and_others tests); -p cobaltite-rules --test cobsql; -p cobaltite-rules --test manual_pages; -p cobaltite-interp --test sql and -p cobaltite-java --test sql (inline_options_by_table_14_2, oraca_of_pro_cobol, prefetch, memforprefetch); -p cobaltite-parser --test dialects options_of_pro_cobol_in_strict_mode; -p cobaltite-semantics -p cobaltite-project -p cobaltite-backend; cobaltite-cli cobsql and precompiler-option tests. No golden.

## Notes for others

- 2026-12-22 15:40 pm: dispatched (code only, box down; tests in the next approved round).

- 2026-12-22 15:48 pm: wider claims accepted (build.rs, pro_cobol.rs, parser tests/dialects.rs, interp tests/sql/cases.rs, docs). Added item 5: TRUE/FALSE and 1/0 for yes/no options (26 14.3). Then blocked on EC2.

- 2026-12-22 15:55 pm: item 5 written. blocked: EC2. Pre-build review dispatched.

- 2026-12-22 16:50 pm: box up (approved); EC2 tests + commit, target 17:40.

- 2026-12-22 16:58 pm: 34b7b2fe1 verified, tests green; pre-review covered -> ready-to-merge.

- 2026-12-22 17:50 pm: merged in batch 200 (main 6b0d4db83, pushed).
